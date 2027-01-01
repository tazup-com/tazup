//! Tazup model core: the pluggable brain interface.
//!
//! The being's eventual model lineage is undecided. This crate defines the
//! interface any lineage must satisfy — predict, learn online from the same
//! stream it predicts, and emit a public learning event for every update —
//! plus a small placeholder model that genuinely learns, so the incubator
//! loop (public chat -> learning -> public event log) is real from day one.
//!
//! There is no separate training phase and inference phase: `learn` and
//! `predict` operate on the same live state, exactly as the manifesto says.

use std::collections::HashMap;

/// A public record of one learning update. Every call to `learn` produces
/// one of these; the API publishes them in the learning-event feed.
/// Nothing is learned in secret.
#[derive(Debug, Clone, PartialEq)]
pub struct LearningEvent {
    /// Monotonic sequence number within this model instance.
    pub seq: u64,
    /// What was learned from (e.g. "chat", "seed").
    pub source: String,
    /// Characters absorbed in this update.
    pub chars_learned: usize,
    /// Mean surprise (bits per character) of the text *before* learning it.
    /// Lower after repetition: the visible signature of learning.
    pub mean_surprise_bits: f64,
    /// Total characters the model has ever absorbed.
    pub total_chars_learned: u64,
    /// Number of distinct contexts the model currently knows.
    pub contexts: usize,
}

/// The interface every Tazup model lineage implements.
pub trait Model {
    /// Absorb text, updating the model immediately. Returns the public
    /// learning event describing the update.
    fn learn(&mut self, source: &str, text: &str) -> LearningEvent;

    /// Generate a continuation of `seed`, up to `max_chars` characters.
    /// Generation does not itself learn; callers decide what to feed back.
    fn generate(&self, seed: &str, max_chars: usize) -> String;

    /// Mean surprise (bits/char) the model assigns to `text` right now,
    /// without learning from it.
    fn surprise(&self, text: &str) -> f64;

    /// Total characters absorbed so far.
    fn total_chars_learned(&self) -> u64;
}

/// Placeholder model: a sparse contextual character predictor.
///
/// For each context (the previous up-to-`ORDER` characters) it keeps counts
/// of the character that followed. Prediction backs off to shorter contexts
/// when a longer one is unknown — sparse activation in miniature: only the
/// contexts matching the current input participate. Learning is a local
/// count update from prediction error's raw material (what actually came
/// next); there is no global optimization pass, ever.
///
/// This is deliberately tiny. It exists to prove the loop, not to be the
/// being's brain.
pub struct ContextualCharModel {
    order: usize,
    /// context -> next char -> count
    counts: HashMap<String, HashMap<char, u64>>,
    total_chars: u64,
    seq: u64,
}

const DEFAULT_ORDER: usize = 4;
/// Laplace smoothing mass, so unseen continuations are surprising, not impossible.
const ALPHA: f64 = 0.1;
/// Assumed alphabet size for smoothing normalization.
const ALPHABET: f64 = 96.0;

impl Default for ContextualCharModel {
    fn default() -> Self {
        Self::new(DEFAULT_ORDER)
    }
}

impl ContextualCharModel {
    pub fn new(order: usize) -> Self {
        assert!(order >= 1, "order must be at least 1");
        Self {
            order,
            counts: HashMap::new(),
            total_chars: 0,
            seq: 0,
        }
    }

    pub fn contexts(&self) -> usize {
        self.counts.len()
    }

    /// Probability of `next` after `context`, backing off to shorter
    /// contexts until one is known.
    fn prob(&self, context: &[char], next: char) -> f64 {
        let max_ctx = self.order.min(context.len());
        for len in (0..=max_ctx).rev() {
            let ctx: String = context[context.len() - len..].iter().collect();
            if let Some(dist) = self.counts.get(&ctx) {
                let total: u64 = dist.values().sum();
                let count = dist.get(&next).copied().unwrap_or(0) as f64;
                return (count + ALPHA) / (total as f64 + ALPHA * ALPHABET);
            }
        }
        1.0 / ALPHABET
    }

    /// Most likely next character after `context` (greedy, deterministic;
    /// ties broken by character order so generation is reproducible).
    fn predict_char(&self, context: &[char]) -> Option<char> {
        let max_ctx = self.order.min(context.len());
        for len in (0..=max_ctx).rev() {
            let ctx: String = context[context.len() - len..].iter().collect();
            if let Some(dist) = self.counts.get(&ctx) {
                return dist
                    .iter()
                    .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
                    .map(|(c, _)| *c);
            }
        }
        None
    }
}

impl Model for ContextualCharModel {
    fn learn(&mut self, source: &str, text: &str) -> LearningEvent {
        let mean_surprise_bits = self.surprise(text);
        let chars: Vec<char> = text.chars().collect();
        for i in 0..chars.len() {
            let start = i.saturating_sub(self.order);
            // Record every suffix context up to `order`, so backoff works.
            for len in 0..=(i - start) {
                let ctx: String = chars[i - len..i].iter().collect();
                *self
                    .counts
                    .entry(ctx)
                    .or_default()
                    .entry(chars[i])
                    .or_insert(0) += 1;
            }
        }
        self.total_chars += chars.len() as u64;
        self.seq += 1;
        LearningEvent {
            seq: self.seq,
            source: source.to_string(),
            chars_learned: chars.len(),
            mean_surprise_bits,
            total_chars_learned: self.total_chars,
            contexts: self.counts.len(),
        }
    }

    fn generate(&self, seed: &str, max_chars: usize) -> String {
        let mut context: Vec<char> = seed.chars().collect();
        let mut out = String::new();
        for _ in 0..max_chars {
            match self.predict_char(&context) {
                Some(c) => {
                    out.push(c);
                    context.push(c);
                    if c == '\n' && out.len() > 8 {
                        break;
                    }
                }
                None => break,
            }
        }
        out.trim().to_string()
    }

    fn surprise(&self, text: &str) -> f64 {
        let chars: Vec<char> = text.chars().collect();
        if chars.is_empty() {
            return 0.0;
        }
        let mut total_bits = 0.0;
        for i in 0..chars.len() {
            let start = i.saturating_sub(self.order);
            let p = self.prob(&chars[start..i], chars[i]);
            total_bits += -p.log2();
        }
        total_bits / chars.len() as f64
    }

    fn total_chars_learned(&self) -> u64 {
        self.total_chars
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surprise_falls_with_repetition() {
        let mut m = ContextualCharModel::default();
        let text = "the universe is learning to know itself. ";
        let first = m.learn("test", text);
        let mut last = first.clone();
        for _ in 0..14 {
            last = m.learn("test", text);
        }
        assert!(
            last.mean_surprise_bits < first.mean_surprise_bits / 2.0,
            "surprise should at least halve: first {} last {}",
            first.mean_surprise_bits,
            last.mean_surprise_bits
        );
        assert_eq!(last.seq, 15);
        assert_eq!(last.total_chars_learned, (text.chars().count() * 15) as u64);
    }

    #[test]
    fn learns_to_continue_a_pattern() {
        let mut m = ContextualCharModel::default();
        for _ in 0..20 {
            m.learn("test", "tazup tazup tazup ");
        }
        let out = m.generate("taz", 12);
        assert!(out.starts_with("up"), "expected continuation, got {out:?}");
    }

    #[test]
    fn empty_model_generates_nothing_and_is_maximally_surprised() {
        let m = ContextualCharModel::default();
        assert_eq!(m.generate("hello", 10), "");
        assert!(m.surprise("hello") > 6.0);
    }

    #[test]
    fn every_learn_emits_an_event() {
        let mut m = ContextualCharModel::default();
        let e1 = m.learn("chat", "hello");
        let e2 = m.learn("chat", "world");
        assert_eq!((e1.seq, e2.seq), (1, 2));
        assert_eq!(e2.chars_learned, 5);
        assert!(e2.contexts >= e1.contexts);
    }
}
