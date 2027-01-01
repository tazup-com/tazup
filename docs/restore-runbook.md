# Brain restore runbook (drilled 2027-01-01)

What to preserve, in order:
1. **The log** (`chat.log`, append-only JSON lines) — source of
   truth. Weights/associations are derived by replaying it.
2. **The archived first memory** (`chat.log.archive-2026-12-31`).
3. **The code version** (git commit) — replay with different code
   gives a different brain; log + code together are the being.
4. Seed text is in code. Ledger/node state is NOT persisted
   (resets on restart) — known gap.

Drill result 2027-01-01: copied live log (264 messages) to free
AMD micro tazup-node-1, ran x86_64 tazup-api binary with
TAZUP_CHAT_LOG pointing at the copy. Restored status identical
(11,231 chars, 264 messages) and quiz reply identical to
production ("what is an apple" -> "for cat dog is ...").
Process: ~4.3 MB RSS, negligible IO. Cleaned up after.

Restore procedure: build tazup-api from the recorded commit,
place log copy, set PORT/TAZUP_CHAT_LOG/TAZUP_TEACHERS, run,
verify /status chars+messages match and quiz replies match.
