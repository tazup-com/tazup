//! Tazup credits ledger: double-entry from transaction one.
//!
//! Every movement of credits is a transaction whose entries sum to zero:
//! credits are never created or destroyed inside a transaction, only moved
//! between accounts. Issuance is explicit — the `system:issuance` account
//! goes negative by exactly the amount issued, so the total issued is
//! always auditable from the ledger itself.
//!
//! Amounts are integer microcredits (1 credit = 1,000,000 microcredits).
//! No floating point ever touches money.
//!
//! Founder credits: tracked founder spending converts at 1 credit per $1,
//! no premium (decided 2026-12-30). Founder credits are a claim to eventual
//! repayment from real revenue — never ownership, governance, or control.
//!
//! v0 is in-memory with an append-only transaction log. TODO: persist to
//! Postgres (see docs/incubation-plan.md) before any real value moves.

use std::collections::HashMap;

/// Microcredits per credit.
pub const MICRO_PER_CREDIT: i64 = 1_000_000;

/// Account that goes negative by exactly the total credits issued.
pub const ISSUANCE_ACCOUNT: &str = "system:issuance";
/// Account collecting usage payments.
pub const USAGE_ACCOUNT: &str = "system:usage";
/// The founder's account.
pub const FOUNDER_ACCOUNT: &str = "founder";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub account: String,
    /// Signed microcredits: positive = credit received, negative = paid.
    pub amount_micro: i64,
}

impl Entry {
    pub fn new(account: &str, amount_micro: i64) -> Self {
        Self {
            account: account.to_string(),
            amount_micro,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub id: u64,
    pub memo: String,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LedgerError {
    /// Entries do not sum to zero — credits would be created/destroyed.
    Unbalanced { sum_micro: i64 },
    /// A transaction needs at least two entries.
    TooFewEntries,
    /// Zero-amount entries are noise; reject them.
    ZeroEntry { account: String },
    /// Empty account name.
    EmptyAccount,
    /// Amount must be positive for issuance-style operations.
    NonPositiveAmount,
}

impl std::fmt::Display for LedgerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LedgerError::Unbalanced { sum_micro } => {
                write!(f, "unbalanced transaction: entries sum to {sum_micro} microcredits, not zero")
            }
            LedgerError::TooFewEntries => write!(f, "transaction needs at least two entries"),
            LedgerError::ZeroEntry { account } => write!(f, "zero-amount entry for {account}"),
            LedgerError::EmptyAccount => write!(f, "empty account name"),
            LedgerError::NonPositiveAmount => write!(f, "amount must be positive"),
        }
    }
}

impl std::error::Error for LedgerError {}

#[derive(Debug, Default)]
pub struct Ledger {
    balances: HashMap<String, i64>,
    transactions: Vec<Transaction>,
    next_id: u64,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            balances: HashMap::new(),
            transactions: Vec::new(),
            next_id: 1,
        }
    }

    /// Post a balanced transaction. On success returns its id.
    /// Balances may go negative (test credits, issuance); whether an
    /// account is *allowed* to go negative is a policy decision for the
    /// caller, checked via `balance` — the ledger's job is that the books
    /// always balance.
    pub fn post(&mut self, memo: &str, entries: Vec<Entry>) -> Result<u64, LedgerError> {
        if entries.len() < 2 {
            return Err(LedgerError::TooFewEntries);
        }
        let mut sum: i64 = 0;
        for e in &entries {
            if e.account.is_empty() {
                return Err(LedgerError::EmptyAccount);
            }
            if e.amount_micro == 0 {
                return Err(LedgerError::ZeroEntry {
                    account: e.account.clone(),
                });
            }
            sum = sum.checked_add(e.amount_micro).ok_or(LedgerError::Unbalanced {
                sum_micro: i64::MAX,
            })?;
        }
        if sum != 0 {
            return Err(LedgerError::Unbalanced { sum_micro: sum });
        }
        for e in &entries {
            *self.balances.entry(e.account.clone()).or_insert(0) += e.amount_micro;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.transactions.push(Transaction {
            id,
            memo: memo.to_string(),
            entries,
        });
        Ok(id)
    }

    /// Issue founder credits for tracked spending: 1 credit per $1.
    /// `tracked_cents` is the invoiced amount in US cents.
    pub fn issue_founder_credits(
        &mut self,
        tracked_cents: i64,
        memo: &str,
    ) -> Result<u64, LedgerError> {
        if tracked_cents <= 0 {
            return Err(LedgerError::NonPositiveAmount);
        }
        // 1 credit per $1 = 10,000 microcredits per cent.
        let micro = tracked_cents * (MICRO_PER_CREDIT / 100);
        self.post(
            memo,
            vec![
                Entry::new(FOUNDER_ACCOUNT, micro),
                Entry::new(ISSUANCE_ACCOUNT, -micro),
            ],
        )
    }

    /// Award test credits (e.g. for a node heartbeat in the incubator).
    pub fn award_test_credits(
        &mut self,
        account: &str,
        micro: i64,
        memo: &str,
    ) -> Result<u64, LedgerError> {
        if micro <= 0 {
            return Err(LedgerError::NonPositiveAmount);
        }
        self.post(
            memo,
            vec![
                Entry::new(account, micro),
                Entry::new(ISSUANCE_ACCOUNT, -micro),
            ],
        )
    }

    /// Charge an account for AI usage; proceeds collect in `system:usage`,
    /// from which providers are eventually paid.
    pub fn charge_usage(
        &mut self,
        account: &str,
        micro: i64,
        memo: &str,
    ) -> Result<u64, LedgerError> {
        if micro <= 0 {
            return Err(LedgerError::NonPositiveAmount);
        }
        self.post(
            memo,
            vec![
                Entry::new(account, -micro),
                Entry::new(USAGE_ACCOUNT, micro),
            ],
        )
    }

    pub fn balance(&self, account: &str) -> i64 {
        self.balances.get(account).copied().unwrap_or(0)
    }

    /// All accounts and balances, sorted by account name.
    pub fn balances(&self) -> Vec<(String, i64)> {
        let mut v: Vec<(String, i64)> =
            self.balances.iter().map(|(k, &v)| (k.clone(), v)).collect();
        v.sort();
        v
    }

    pub fn transactions(&self) -> &[Transaction] {
        &self.transactions
    }

    /// Total credits ever issued, in microcredits (the mirror of the
    /// issuance account's negative balance).
    pub fn total_issued_micro(&self) -> i64 {
        -self.balance(ISSUANCE_ACCOUNT)
    }

    /// Invariant check: every balance summed is zero, always.
    pub fn books_balance(&self) -> bool {
        self.balances.values().sum::<i64>() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn founder_credits_one_per_dollar() {
        let mut l = Ledger::new();
        // $37.50 of tracked cloud spend -> 37.5 credits.
        l.issue_founder_credits(3750, "OCI Ampere, tracked invoice")
            .unwrap();
        assert_eq!(l.balance(FOUNDER_ACCOUNT), 37_500_000);
        assert_eq!(l.total_issued_micro(), 37_500_000);
        assert!(l.books_balance());
    }

    #[test]
    fn unbalanced_transaction_rejected_and_books_unchanged() {
        let mut l = Ledger::new();
        let err = l.post(
            "mint from thin air",
            vec![Entry::new("alice", 100), Entry::new("bob", -99)],
        );
        assert_eq!(err, Err(LedgerError::Unbalanced { sum_micro: 1 }));
        assert_eq!(l.balance("alice"), 0);
        assert!(l.transactions().is_empty());
    }

    #[test]
    fn usage_and_awards_keep_books_balanced() {
        let mut l = Ledger::new();
        l.award_test_credits("node:pc-1", 10_000, "heartbeat").unwrap();
        l.charge_usage("user:alice", 1_000, "chat").unwrap();
        assert_eq!(l.balance("node:pc-1"), 10_000);
        assert_eq!(l.balance("user:alice"), -1_000);
        assert_eq!(l.balance(USAGE_ACCOUNT), 1_000);
        assert!(l.books_balance());
        assert_eq!(l.transactions().len(), 2);
        assert_eq!(l.transactions()[0].id, 1);
        assert_eq!(l.transactions()[1].id, 2);
    }

    #[test]
    fn invalid_transactions_rejected() {
        let mut l = Ledger::new();
        assert_eq!(
            l.post("solo", vec![Entry::new("alice", 0)]),
            Err(LedgerError::TooFewEntries)
        );
        assert_eq!(
            l.post("zero", vec![Entry::new("alice", 0), Entry::new("bob", 0)]),
            Err(LedgerError::ZeroEntry {
                account: "alice".into()
            })
        );
        assert_eq!(
            l.issue_founder_credits(0, "nothing"),
            Err(LedgerError::NonPositiveAmount)
        );
        assert_eq!(
            l.award_test_credits("node:x", -5, "negative"),
            Err(LedgerError::NonPositiveAmount)
        );
    }
}
