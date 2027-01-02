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

// ---------------------------------------------------------------------------
// HybridModel: the confirmed brain (2026-12-31).
//
// Overlapping character predictive layer (compositional sparse codes,
// local delta rule, no train/inference split) + symmetric Hebbian
// episodic word binding, combined by a gated mixture:
//   P_hybrid = (1-g) P_char + g P_bind,  g = 0.9 tanh(maxAssoc/3).
// Evidence: hello-world/paraphrase/reverse 20/20 on two fresh fact sets;
// Frankenstein 2.9002 and Emma 2.6251 bits/char frozen held-out
// (counter placeholder 2.7510 / 2.4781). Port of the C# experiment
// (HybridLlm/HybridConfirm) including .NET's seeded Random, so unit
// picks match the tested model exactly. Alphabet: space + a-z.
// ---------------------------------------------------------------------------

// Alphabet 63 -> 70 (2027-01-02): appended % \ ` ^ ~ @ $ (remainder, escapes, operators), at the
// end so every existing symbol keeps its index. Capitals are a separate proposal.
// Capitals (2027-01-02, option C, docs/capitals-design.md): one shift symbol. An uppercase letter is
// read as SHIFT + the lowercase letter, so words keep their (lowercase) identity for binding while
// the symbol stream, and episodic replay, keep the case.
const SYMBOLS: &str = " abcdefghijklmnopqrstuvwxyz.,;:(){}[]\"'!?=+-*/<>&|_#0123456789\n%\\`^~@$⇧";
const VOCAB: usize = 71;
const SHIFT: char = '⇧';
fn char_idx(c: char) -> Option<usize> { SYMBOLS.chars().position(|x| x == c) }
fn idx_char(i: usize) -> char { SYMBOLS.chars().nth(i).unwrap_or(' ') }
const HIDDEN: usize = 2048;
/// Episodic context lengths (symbols). Longest seen wins.
const EPI_ORDERS: [usize; 6] = [4, 6, 8, 12, 16, 24];
const EPI_MAX: usize = 24;
/// Basis of the episode-anchor hash (distinct from the window hashes).
const EPI_ANCHOR_BASIS: u64 = 0x84222325cbf29ce4;
/// First-sighting filter size: 2^25 bits = 4 MiB, fixed.
const EPI_FILTER_BITS: usize = 1 << 25;
const LR: f64 = 0.15;
const DECAY: f64 = 0.5;
const DIR_W: f64 = 1.0;
const RECENCY_W: f64 = 1.0;
const RECENT_BONUS: f64 = 0.0; // swept 0.5/1/2: no preschool gain, kept off

/// Every word binds. No hardcoded vocabulary: function-word-ness is
/// learned from distribution (IDF cue weighting + candidate
/// genericness penalty), per user principle 2026-12-31 — behavior
/// emerges from learning/interaction, not hand-coded word lists.
/// (len>=2 is orthographic: single letters carry no word identity.)
/// Append one decoded symbol to the output text: SHIFT + a letter becomes the uppercase letter.
/// A SHIFT before a non-letter, a repeated SHIFT, or a trailing SHIFT leaves no trace.
fn push_symbol(out: &mut String, shift_pending: &mut bool, ch: char) {
    if ch == SHIFT { *shift_pending = true; return; }
    if *shift_pending && ch.is_ascii_lowercase() { out.push(ch.to_ascii_uppercase()); } else { out.push(ch); }
    *shift_pending = false;
}

/// Orthographic word character (same rule absorb_char uses).
fn is_word_char(c: char) -> bool { c.is_ascii_alphanumeric() || c == '_' }

/// Byte spans of maximal word-char runs.
fn word_spans(s: &str) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut start = None;
    for (i, c) in s.char_indices() {
        match (is_word_char(c), start) {
            (true, None) => start = Some(i),
            (false, Some(st)) => { v.push((st, i)); start = None; }
            _ => {}
        }
    }
    if let Some(st) = start { v.push((st, s.len())); }
    v
}

fn is_content(w: &str) -> bool {
    w.len() >= 2
}

/// .NET seeded Random (Knuth subtractive), so code-unit picks match
/// the C# model that produced the confirmation evidence.
struct DotNetRandom {
    seed_array: [i32; 56],
    inext: usize,
    inextp: usize,
}

impl DotNetRandom {
    fn new(seed: i32) -> Self {
        const MBIG: i32 = 2_147_483_647;
        const MSEED: i32 = 161_803_398;
        let subtraction = if seed == i32::MIN { MBIG } else { seed.abs() };
        let mut mj = MSEED.wrapping_sub(subtraction);
        let mut seed_array = [0i32; 56];
        seed_array[55] = mj;
        let mut mk = 1i32;
        for i in 1..55 {
            let ii = (21 * i) % 55;
            seed_array[ii] = mk;
            mk = mj.wrapping_sub(mk);
            if mk < 0 { mk += MBIG; }
            mj = seed_array[ii];
        }
        for _ in 0..4 {
            for i in 1..56 {
                seed_array[i] = seed_array[i].wrapping_sub(seed_array[1 + (i + 30) % 55]);
                if seed_array[i] < 0 { seed_array[i] += MBIG; }
            }
        }
        Self { seed_array, inext: 0, inextp: 21 }
    }

    fn internal_sample(&mut self) -> i32 {
        const MBIG: i32 = 2_147_483_647;
        self.inext += 1;
        if self.inext >= 56 { self.inext = 1; }
        self.inextp += 1;
        if self.inextp >= 56 { self.inextp = 1; }
        let mut ret = self.seed_array[self.inext].wrapping_sub(self.seed_array[self.inextp]);
        if ret == MBIG { ret -= 1; }
        if ret < 0 { ret += MBIG; }
        self.seed_array[self.inext] = ret;
        ret
    }

    fn next_below(&mut self, max: i32) -> i32 {
        (self.internal_sample() as f64 * (1.0 / 2_147_483_647.0) * max as f64) as i32
    }
}

fn pick_unit(seed: i32, used: &mut std::collections::HashSet<usize>) -> usize {
    // Memoized: distinct seeds are few thousand (char/trace/feedforward
    // combinations), and DotNetRandom init is the hot cost otherwise.
    thread_local! {
        static CACHE: std::cell::RefCell<HashMap<i32, usize>> =
            std::cell::RefCell::new(HashMap::new());
    }
    for attempt in 0..100i32 {
        let s = seed.wrapping_add(attempt.wrapping_mul(104729));
        let u = CACHE.with(|c| {
            *c.borrow_mut().entry(s).or_insert_with(|| {
                DotNetRandom::new(s).next_below(HIDDEN as i32) as usize
            })
        });
        if used.insert(u) { return u; }
    }
    panic!("could not place a distinct unit");
}

fn build_units(seed_base: i32) -> [usize; 8] {
    let mut used = std::collections::HashSet::new();
    let mut units = [0usize; 8];
    for i in 0..8 {
        units[i] = pick_unit(seed_base + i as i32 * 7919, &mut used);
    }
    units
}

fn add_feedforward(ch: char, used: &mut std::collections::HashSet<usize>, units: &mut Vec<usize>) {
    for i in 0..2i32 {
        units.push(pick_unit(ch as i32 * 7919 + 400009 + i * 137, used));
    }
}

fn code_for(prev: Option<&[usize; 8]>, ch: char) -> [usize; 8] {
    let mut used = std::collections::HashSet::new();
    let mut units: Vec<usize> = Vec::with_capacity(8);
    let mut trace = [0usize; 2];
    match prev {
        None => {
            for i in 0..2i32 {
                trace[i as usize] = pick_unit(ch as i32 * 100003 + 500001 + i * 131, &mut used);
                units.push(trace[i as usize]);
            }
        }
        Some(p) => {
            trace = [p[0], p[1]];
            for u in trace { used.insert(u); units.push(u); }
        }
    }
    for i in 0..2i32 {
        units.push(pick_unit(
            (trace[i as usize] as i32).wrapping_mul(1_000_003)
                .wrapping_add(ch as i32 * 7919 + 200017 + i * 131),
            &mut used,
        ));
    }
    let prev_ff: [usize; 2] = match prev {
        None => {
            let mut tmp_used = std::collections::HashSet::new();
            let mut tmp = Vec::new();
            add_feedforward(' ', &mut tmp_used, &mut tmp);
            [tmp[0], tmp[1]]
        }
        Some(p) => [p[6], p[7]],
    };
    for i in 0..2i32 {
        units.push(pick_unit(
            (prev_ff[i as usize] as i32).wrapping_mul(999_983)
                .wrapping_add(ch as i32 * 7919 + 300011 + i * 131),
            &mut used,
        ));
    }
    add_feedforward(ch, &mut used, &mut units);
    units.try_into().unwrap()
}

#[derive(Clone)]
pub struct HybridModel {
    weights: Vec<f64>, // VOCAB x HIDDEN
    state: Vec<f64>,
    touched: Vec<usize>, // units with nonzero state (sparse predict/learn)
    in_state: Vec<bool>,
    space_units: [usize; 8],
    prev_units: Option<[usize; 8]>,
    /// Episodic sequence memory: hashed exact context (several lengths)
    /// -> next-symbol counts. Consulted only where the current context
    /// was seen before; silent on novel text.
    epi: std::sync::Arc<HashMap<u64, Vec<(u8, u32)>>>,
    /// First-sighting filter: one bit per hashed (context, next symbol).
    /// A pair gets a real entry only when seen a second time (starting at
    /// count 2), since a once-seen context carries zero trust anyway.
    /// Fixed size, allocated on first episodic learn. Shared copy-on-write
    /// so generate()'s clone does not copy it.
    epi_seen: std::sync::Arc<Vec<u64>>,
    hist: Vec<u8>,
    /// Episode anchor: rolling hash of every symbol since the episode began
    /// (start of a lesson or prompt, or after a blank line), and its length.
    epi_anchor: u64,
    epi_anchor_len: usize,
    /// Sources whose text may become recitable (deliberate lessons).
    /// Chatter, quizzes and URLs still teach the char and binding layers.
    episodic_sources: Vec<String>,
    epi_learning: bool,
    /// Decoding a reply to a finished turn (generate) vs continuing a
    /// prefix (complete). Pattern completion applies only when answering.
    answering: bool,
    prediction: [f64; VOCAB],
    step_count: u64,
    assoc: HashMap<String, HashMap<String, f64>>,
    assoc_dir: HashMap<String, HashMap<String, f64>>,
    content_vocab: std::collections::HashSet<String>,
    word_counts: HashMap<String, u64>,
    /// Episode frequencies at the two natural grains: sentences, and learn()
    /// calls (messages / lessons / documents). Classic document frequency.
    word_df: HashMap<String, u64>,
    df_seen: std::collections::HashSet<String>,
    word_mf: HashMap<String, u64>,
    mf_seen: std::collections::HashSet<String>,
    word_last_seen: HashMap<String, i64>,
    binding_weight: f64,
    total_words: u64,
    recent: Vec<(String, i64)>,
    partial: String,
    token_pos: i64,
    total_chars: u64,
    seq: u64,
    cue_version: u64,
    candidate_cache: std::cell::RefCell<Option<(u64, Vec<Vec<(String, f64)>> )>>,
}

impl Default for HybridModel {
    fn default() -> Self { Self::new() }
}

impl HybridModel {
    pub fn new() -> Self {
        Self {
            weights: vec![0.0; VOCAB * HIDDEN],
            state: vec![0.0; HIDDEN],
            touched: Vec::new(),
            in_state: vec![false; HIDDEN],
            space_units: build_units(4242),
            prev_units: None,
            epi: std::sync::Arc::new(HashMap::new()),
            epi_seen: std::sync::Arc::new(Vec::new()),
            hist: Vec::new(),
            epi_anchor: EPI_ANCHOR_BASIS,
            epi_anchor_len: 0,
            episodic_sources: vec!["teacher".to_string()],
            epi_learning: false,
            answering: false,
            prediction: [1.0 / VOCAB as f64; VOCAB],
            step_count: 0,
            assoc: HashMap::new(),
            assoc_dir: HashMap::new(),
            content_vocab: std::collections::HashSet::new(),
            word_counts: HashMap::new(),
            word_df: HashMap::new(),
            df_seen: std::collections::HashSet::new(),
            word_mf: HashMap::new(),
            mf_seen: std::collections::HashSet::new(),
            word_last_seen: HashMap::new(),
            binding_weight: 1.0,
            total_words: 0,
            recent: Vec::new(),
            partial: String::new(),
            token_pos: 0,
            total_chars: 0,
            seq: 0,
            cue_version: 0,
            candidate_cache: std::cell::RefCell::new(None),
        }
    }

    /// Error-driven unlearning: a teacher correction weakens the
    /// association between the question's cues and the wrong answer
    /// word, so re-reading the source can flip the answer. This is
    /// the human student loop: told wrong -> weaken -> re-read.
    pub fn weaken(&mut self, cues: &[&str], word: &str, factor: f64) {
        for cue in cues {
            if let Some(outs) = self.assoc.get_mut(*cue) {
                if let Some(v) = outs.get_mut(word) { *v *= factor; }
            }
            if let Some(outs) = self.assoc.get_mut(word) {
                if let Some(v) = outs.get_mut(*cue) { *v *= factor; }
            }
            if let Some(outs) = self.assoc_dir.get_mut(*cue) {
                if let Some(v) = outs.get_mut(word) { *v *= factor; }
            }
        }
        self.cue_version += 1;
    }

    /// Learn text without word binding: quiz questions must not
    /// teach content associations (question words polluting cues
    /// caused preschool regression). Char layer still learns.
    pub fn learn_without_binding(&mut self, source: &str, text: &str) -> LearningEvent {
        // Quiz text binds at low weight: question words must exist
        // as cues, but must not outvote teaching statements.
        self.binding_weight = 0.0; // counts/vocab still learn; associations do not
        let ev = self.learn(source, text);
        self.binding_weight = 1.0;
        ev
    }

    pub fn debug_candidates(&self, seed: &str) -> Vec<(String, f64)> {
        let mut m = self.clone();
        m.begin_context();
        for c in seed.chars() { m.absorb_raw(c, false); }
        m.complete_word(false);
        let _ = m.distribution();
        let cache = m.candidate_cache.borrow();
        let mut all: Vec<(String, f64)> = cache.as_ref().map(|(_, list)| {
            list.iter().flatten().cloned().collect()
        }).unwrap_or_default();
        all.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        all.truncate(12);
        all
    }

    /// Diagnostics: top-4 char-layer and hybrid predictions after `seed`
    /// (prefix semantics), plus the partial word in progress.
    pub fn debug_char(&self, seed: &str) -> (Vec<(char, f64)>, Vec<(char, f64)>, String) {
        let mut m = self.clone();
        m.begin_context();
        for c in seed.chars() { m.absorb_raw(c, false); }
        let top = |d: [f64; VOCAB]| {
            let mut v: Vec<(char, f64)> = (0..VOCAB).map(|i| (idx_char(i), d[i])).collect();
            v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
            v.truncate(4);
            v
        };
        (top(m.prediction), top(m.distribution()), m.partial.clone())
    }

    /// Episodic memory size (distinct contexts), for status/cost reporting.
    pub fn episodic_contexts(&self) -> usize { self.epi.len() }

    pub fn knows_word(&self, w: &str) -> bool {
        self.content_vocab.contains(w)
    }

    /// Association pairs known (reported as "contexts" in status).
    pub fn contexts(&self) -> usize {
        self.assoc.values().map(|d| d.len()).sum()
    }

    fn char_step(&mut self, input: char, learn: bool) {
        let actual = char_idx(input).unwrap_or(0);
        if learn && self.epi_learning {
            for &l in EPI_ORDERS.iter() {
                if let Some(k) = self.epi_key(l) { self.epi_observe(k, actual as u8); }
            }
            if self.epi_anchor_len > 0 { self.epi_observe(self.epi_anchor, actual as u8); }
        }
        self.hist.push(actual as u8);
        // Advance the episode anchor; a blank line starts a new episode.
        let n = self.hist.len();
        if n >= 2 && idx_char(self.hist[n - 1] as usize) == '\n' && idx_char(self.hist[n - 2] as usize) == '\n' {
            self.epi_anchor = EPI_ANCHOR_BASIS;
            self.epi_anchor_len = 0;
        } else {
            self.epi_anchor = (self.epi_anchor ^ actual as u64).wrapping_mul(0x100000001b3);
            self.epi_anchor_len += 1;
        }
        if self.hist.len() > 2 * EPI_MAX { self.hist.drain(..self.hist.len() - EPI_MAX); }
        if learn && self.step_count > 0 {
            for c in 0..VOCAB {
                let error = (if c == actual { 1.0 } else { 0.0 }) - self.prediction[c];
                if error == 0.0 { continue; }
                for &j in &self.touched {
                    let pre = self.state[j];
                    if pre != 0.0 {
                        self.weights[c * HIDDEN + j] += LR * error * pre;
                    }
                }
            }
        }
        // Decay, pruning units whose trace has faded below 1e-3
        // (10+ steps old; contribution to scores < 1e-3 * weight).
        // Keeps predict/learn sparse; verified no hello-world change.
        let mut kept = Vec::with_capacity(self.touched.len());
        for &j in &self.touched {
            self.state[j] *= DECAY;
            if self.state[j].abs() >= 1e-3 {
                kept.push(j);
            } else {
                self.state[j] = 0.0;
                self.in_state[j] = false;
            }
        }
        self.touched = kept;
        let active = if input == ' ' {
            self.prev_units = None;
            self.space_units
        } else {
            let u = code_for(self.prev_units.as_ref(), input);
            self.prev_units = Some(u);
            u
        };
        for j in active {
            if !self.in_state[j] {
                self.in_state[j] = true;
                self.touched.push(j);
            }
            self.state[j] += 1.0;
        }
        self.step_count += 1;
        self.prediction = self.predict_from_state();
    }

    /// Count one (context, next) observation, via the first-sighting filter.
    fn epi_observe(&mut self, k: u64, next: u8) {
        let epi = std::sync::Arc::make_mut(&mut self.epi);
        if let Some(e) = epi.get_mut(&k) {
            match e.iter_mut().find(|(c, _)| *c == next) {
                Some(x) => x.1 += 1,
                None => if Self::seen_before(&mut self.epi_seen, k, next) { e.push((next, 2)); },
            }
        } else if Self::seen_before(&mut self.epi_seen, k, next) {
            epi.insert(k, vec![(next, 2)]);
        }
    }

    /// Test-and-set the pair's bit; true if it was already set.
    fn seen_before(bits: &mut std::sync::Arc<Vec<u64>>, k: u64, next: u8) -> bool {
        let bits = std::sync::Arc::make_mut(bits);
        if bits.is_empty() { bits.resize(EPI_FILTER_BITS / 64, 0); }
        let h = (k ^ (next as u64).wrapping_mul(0x9e3779b97f4a7c15)).wrapping_mul(0xff51afd7ed558ccd);
        let i = (h >> 7) as usize % EPI_FILTER_BITS;
        let (w, b) = (i / 64, 1u64 << (i % 64));
        let was = bits[w] & b != 0;
        bits[w] |= b;
        was
    }

    /// Which learn sources may become recitable (default: "teacher").
    pub fn set_episodic_sources(&mut self, sources: &[&str]) {
        self.episodic_sources = sources.iter().map(|s| s.to_string()).collect();
    }

    /// Hash of the last `l` symbols (with `l` folded in), if that many exist.
    fn epi_key(&self, l: usize) -> Option<u64> {
        if self.hist.len() < l { return None; }
        let mut h: u64 = 0xcbf29ce484222325 ^ l as u64;
        for &c in &self.hist[self.hist.len() - l..] {
            h ^= c as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        Some(h)
    }

    /// Longest previously seen context's next-symbol distribution and its
    /// confidence (n_top-1)/(n_total+1): only *repeated*, deterministic
    /// sequences are trusted; a once-seen context carries zero weight.
    /// Whether the current episodic match is the episode-anchored one (whole episode so far).
    fn anchored_match(&self) -> bool {
        self.epi_anchor_len > 0 && self.epi.contains_key(&self.epi_anchor)
    }

    fn episodic(&self) -> Option<([f64; VOCAB], f64, usize)> {
        // Episode-anchored match first: the whole episode so far equals a
        // taught episode's beginning. It identifies the episode however
        // short the prompt is, so no length discount; ambiguity between
        // episodes shows up as disagreeing counts, i.e. low trust.
        if self.epi_anchor_len > 0 {
            if let Some(e) = self.epi.get(&self.epi_anchor) {
                let total: u32 = e.iter().map(|x| x.1).sum();
                let top = e.iter().map(|x| x.1).max().unwrap_or(0);
                let mut d = [0.0f64; VOCAB];
                for &(c, n) in e { d[c as usize] = n as f64 / total as f64; }
                return Some((d, (top as f64 - 1.0).max(0.0) / (total as f64 + 1.0), EPI_MAX));
            }
        }
        for &l in EPI_ORDERS.iter().rev() {
            let Some(k) = self.epi_key(l) else { continue };
            if let Some(e) = self.epi.get(&k) {
                let total: u32 = e.iter().map(|x| x.1).sum();
                let top = e.iter().map(|x| x.1).max().unwrap_or(0);
                let mut d = [0.0f64; VOCAB];
                for &(c, n) in e { d[c as usize] = n as f64 / total as f64; }
                return Some((d, (top as f64 - 1.0).max(0.0) / (total as f64 + 1.0), l));
            }
        }
        None
    }

    fn predict_from_state(&self) -> [f64; VOCAB] {
        let mut scores = [0.0f64; VOCAB];
        for &j in &self.touched {
            let pre = self.state[j];
            if pre != 0.0 {
                for c in 0..VOCAB {
                    scores[c] += self.weights[c * HIDDEN + j] * pre;
                }
            }
        }
        let max = scores.iter().cloned().fold(f64::MIN, f64::max);
        let mut sum = 0.0;
        for s in scores.iter_mut() { *s = (*s - max).exp(); sum += *s; }
        for s in scores.iter_mut() { *s /= sum; }
        scores
    }

    fn complete_word(&mut self, learn: bool) {
        if self.partial.is_empty() { return; }
        let w = std::mem::take(&mut self.partial);
        if is_content(&w) {
            if learn {
                *self.word_counts.entry(w.clone()).or_insert(0) += 1;
                if self.df_seen.insert(w.clone()) { *self.word_df.entry(w.clone()).or_insert(0) += 1; }
                if self.mf_seen.insert(w.clone()) { *self.word_mf.entry(w.clone()).or_insert(0) += 1; }
                self.word_last_seen.insert(w.clone(), self.token_pos);
                self.total_words += 1;
                self.content_vocab.insert(w.clone());
                // last occurrence per distinct recent word
                let mut seen = std::collections::HashSet::new();
                let mut others: Vec<(String, i64)> = Vec::new();
                for (other, pos) in self.recent.iter().rev() {
                    if seen.insert(other.clone()) {
                        others.push((other.clone(), *pos));
                    }
                }
                for (other, pos) in others {
                    let d = self.token_pos - pos;
                    if d <= 0 || d > 12 { continue; } // self-binding: author cue supports own name
                    let add = 0.85f64.powi(d as i32) * self.binding_weight;
                    *self.assoc.entry(other.clone()).or_default().entry(w.clone()).or_insert(0.0) += add;
                    *self.assoc.entry(w.clone()).or_default().entry(other.clone()).or_insert(0.0) += add;
                    if d == 1 {
                        *self.assoc_dir.entry(other).or_default().entry(w.clone()).or_insert(0.0) += add;
                    }
                }
            }
            self.recent.push((w, self.token_pos));
            self.cue_version += 1;
        }
        self.token_pos += 1;
        // Cues only matter within 12 tokens; keep recent bounded even
        // in punctuation-free text.
        let cutoff = self.token_pos - 13;
        self.recent.retain(|(_, pos)| *pos > cutoff);
    }

    fn absorb_char(&mut self, raw: char, learn: bool) {
        let c = raw.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() || c == '_' {
            self.partial.push(c);
            self.char_step(c, learn);
        } else if c == '.' {
            self.complete_word(learn);
            if learn { self.df_seen.clear(); } // a sentence is an episode for document frequency
            self.recent.clear();
            self.cue_version += 1;
            self.token_pos += 1;
            self.char_step('.', learn);
        } else if char_idx(c).is_some() {
            self.complete_word(learn);
            self.char_step(c, learn);
        } else {
            self.complete_word(learn);
            self.char_step(' ', learn);
        }
    }

    /// Read one raw input character: an uppercase ASCII letter is SHIFT then the letter. SHIFT goes
    /// straight to the char layer (it neither ends nor starts a word), so binding sees "vec".
    fn absorb_raw(&mut self, raw: char, learn: bool) {
        if raw.is_ascii_uppercase() { self.char_step(SHIFT, learn); }
        self.absorb_char(raw, learn);
    }

    /// Surprise (bits) of one raw character, then absorb it. A capital costs bits(SHIFT) +
    /// bits(letter): surprise stays per original character.
    fn raw_bits(&mut self, raw: char, learn: bool) -> f64 {
        let mut bits = 0.0;
        if raw.is_ascii_uppercase() {
            bits += -self.distribution()[char_idx(SHIFT).unwrap()].max(1e-12).log2();
            self.char_step(SHIFT, learn);
        }
        let idx = char_idx(raw.to_ascii_lowercase()).unwrap_or(0);
        bits += -self.distribution()[idx].max(1e-12).log2();
        self.absorb_char(raw, learn);
        bits
    }

    /// Hybrid next-char distribution at the current position.
    fn distribution(&self) -> [f64; VOCAB] {
        // Sequence side = char layer + episodic memory (exact repeated
        // sequences). Binding is applied on top of it, so at word starts
        // binding still chooses *which* word.
        let epi = self.episodic();
        // One trust value t = repeat-trust x matched length / EPI_MAX,
        // used both to mix replay into the sequence side and to make
        // binding defer: a long, repeated, exact episode (memorized code)
        // dominates; short common fragments (" my name " in a question)
        // barely move anything.
        let defer = epi.as_ref().map_or(0.0, |e| e.1 * e.2 as f64 / EPI_MAX as f64);
        // Compatibility filter: while an ANCHORED episode (the whole episode so far matches a taught
        // one) is trusted, binding may only propose continuations that episode allows. Replay
        // constrains; binding still chooses which allowed word.
        let compat: Option<[f64; VOCAB]> = match (&epi, self.anchored_match()) {
            (Some((d, t, _)), true) if *t > 0.0 => Some(*d),
            _ => None,
        };
        let p_char = match epi {
            Some((d, _, _)) => {
                let w = defer;
                let mut out = [0.0f64; VOCAB];
                for i in 0..VOCAB { out[i] = (1.0 - w) * self.prediction[i] + w * d[i]; }
                out
            }
            None => self.prediction,
        };
        let mut cache = self.candidate_cache.borrow_mut();
        let cached = {
            let stale = cache.as_ref().map(|(v, _)| *v != self.cue_version).unwrap_or(true);
            if stale {
                let mut raw_assoc: HashMap<&str, (f64, usize)> = HashMap::new();
                // Attend to the 3 most informative cues (learned IDF):
                // sparse attention, emergent — generic prompt words
                // are ignored because they are frequent, not because
                // a list says so.
                let mut cues: Vec<(&String, i64)> = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for (cue, pos) in self.recent.iter().rev() {
                    if !seen.insert(cue.as_str()) { continue; }
                    if self.token_pos - pos > 12 { continue; }
                    if self.assoc.contains_key(cue) { cues.push((cue, *pos)); }
                }
                cues.sort_by(|a, b| {
                    let ka = (*self.word_df.get(a.0).unwrap_or(&0), *self.word_mf.get(a.0).unwrap_or(&0));
                    let kb = (*self.word_df.get(b.0).unwrap_or(&0), *self.word_mf.get(b.0).unwrap_or(&0));
                    ka.cmp(&kb)
                });
                cues.truncate(4);
                // Slot cue: the content word right before the gap selects the
                // role ("live in _" -> place, "like _" -> thing). Position, not
                // vocabulary: always consulted, however frequent it is.
                let slot: Option<&String> = self.recent.iter().rev()
                    .find(|(_, pos)| *pos == self.token_pos - 1)
                    .map(|(w, _)| w)
                    .filter(|w| self.assoc_dir.contains_key(*w));
                if let Some(sw) = slot {
                    if !cues.iter().any(|(c, _)| *c == sw) { cues.push((sw, self.token_pos - 1)); }
                    // Pattern completion: if the slot word has a learned
                    // successor that is not in the prompt ("live" -> "in"),
                    // the strongest one also acts as the slot cue — the
                    // brain imagines "where do i live in _". Answering a
                    // chat turn only: when continuing a prefix (code), the
                    // predictable successor is the next thing to write.
                    // Only a predictable successor completes the pattern: it
                    // must carry the majority of the slot word's successor
                    // weight ("live" -> "in"; "like" -> 20 different things
                    // has no majority, so nothing is imagined).
                    let completed = self.assoc_dir.get(sw).and_then(|d| {
                        let total: f64 = d.values().sum();
                        d.iter()
                            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap().then_with(|| b.0.cmp(a.0)))
                            .filter(|(_, v)| **v * 2.0 > total)
                            .filter(|(w, _)| self.assoc_dir.contains_key(*w))
                            .filter(|(w, _)| !self.recent.iter().any(|(r, _)| r == *w))
                            .map(|(w, _)| w)
                    });
                    if let Some(cw) = completed.filter(|_| self.answering) {
                        if !cues.iter().any(|(c, _)| *c == cw) { cues.push((cw, self.token_pos - 1)); }
                    }
                }
                let rarest = cues.first().map(|c| c.0.as_str());
                for (cue, cue_pos) in cues {
                    if let Some(outs) = self.assoc.get(cue) {
                        // IDF cue weighting: a cue bound to everything
                        // ("name", taught with every fact) says little;
                        // a rare cue ("bananas") says a lot. Without
                        // this, "name" as a content word (needed for
                        // "what is my name") drowns the thing cue.
                        // PMI-style association: co-occurrence beyond
                        // what each word's own frequency predicts.
                        // Generic words co-occur with everything at
                        // base rate -> PMI near 0, emergently.
                        let cue_count = *self.word_counts.get(cue).unwrap_or(&0) as f64;
                        for (cand, strength) in outs {
                            let cand_count = *self.word_counts.get(cand).unwrap_or(&0) as f64;
                            let pmi = (1.0 + strength * self.total_words as f64
                                / ((cue_count + 1.0) * (cand_count + 1.0))).ln();
                            let e = raw_assoc.entry(cand.as_str()).or_insert((0.0, 0));
                            let idf = ((self.total_words as f64 + 1.0) / (cue_count + 1.0)).ln() + 1.0;
                            // Recency: later prompt words carry the
                            // question's focus ("...live in" -> place).
                            let recency = RECENCY_W.powi((self.token_pos - 1 - cue_pos).max(0) as i32);
                            e.0 += pmi * idf / 4.0 * recency;
                            if Some(cue.as_str()) == rarest { e.1 += 1; }
                            if let Some(ds) = self.assoc_dir.get(cue).and_then(|d| d.get(cand)) {
                                let pmi_dir = (1.0 + ds * self.total_words as f64
                                    / ((cue_count + 1.0) * (cand_count + 1.0))).ln();
                                e.0 += DIR_W * pmi_dir * idf / 4.0 * recency;
                            }
                        }
                    }
                }
                let mut list: Vec<Vec<(String, f64)>> = vec![Vec::new(); VOCAB];
                for (w, (v, rarest_support)) in raw_assoc.into_iter().filter(|(_, (v, rs))| *v > 0.0 && *rs > 0) {
                    let freq = *self.word_counts.get(w).unwrap_or(&0) as f64;
                    // Echo penalty: a candidate already in the prompt
                    // (not in author position) is usually the model
                    // repeating the question, not answering it.
                    let echo = if self.recent.iter().any(|(rw, pos)| rw == w && *pos > 0) {
                        3.0
                    } else { 0.0 };
                    // Recency bonus: recently taught words win over
                    // stale dirty-history associations (preschool
                    // lessons vs months of chatter).
                    let age = (self.token_pos - *self.word_last_seen.get(w).unwrap_or(&0)).max(0) as f64;
                    let recent_bonus = RECENT_BONUS * (-age / 2000.0).exp();
                    let score = v - 1.0 * (1.0 + freq).ln() - echo + recent_bonus;
                    let idx = char_idx(w.chars().next().unwrap()).unwrap_or(0);
                    list[idx].push((w.to_string(), score));
                }
                *cache = Some((self.cue_version, list));
            }
            &cache.as_ref().unwrap().1
        };
        let groups: &[Vec<(String, f64)>] = if self.partial.is_empty() {
            cached
        } else {
            let idx = char_idx(self.partial.chars().next().unwrap()).unwrap_or(0);
            &cached[idx..idx + 1]
        };
        let candidates: Vec<(&str, f64)> = groups
            .iter()
            .flatten()
            .filter(|(w, _)| w.starts_with(&self.partial))
            .filter(|(w, _)| match &compat {
                None => true,
                Some(d) => if w.len() == self.partial.len() {
                    (0..VOCAB).any(|i| !is_word_char(idx_char(i)) && d[i] > 0.0)
                } else {
                    d[char_idx(w.as_bytes()[self.partial.len()] as char).unwrap_or(0)] > 0.0
                },
            })
            .map(|(w, a)| (w.as_str(), *a))
            .collect();
        if candidates.is_empty() { return p_char; }
        let max_assoc = candidates.iter().map(|c| c.1).fold(f64::MIN, f64::max);
        let g = 0.9 * (1.0 - (-max_assoc.exp()).exp()) * (1.0 - defer); // gate from penalized score, always in [0,0.9)
        let z: f64 = candidates.iter().map(|c| c.1.exp()).sum();
        let mut p_bind = [0.0f64; VOCAB];
        // Boundary delegation: the binding layer knows *that* a word
        // ends, not *how*. A fully typed candidate votes "word ends";
        // that mass is split over word-ending symbols (anything that is
        // not a word char — the same orthographic rule absorb_char uses)
        // in proportion to the char layer's belief. English gets ' ',
        // code gets '!' '(' ';' — learned, not listed.
        let mut end_mass = 0.0;
        for (word, assoc) in &candidates {
            if word.len() == self.partial.len() {
                end_mass += assoc.exp() / z;
                continue;
            }
            let next = word.as_bytes()[self.partial.len()] as char;
            let idx = char_idx(next).unwrap_or(0);
            p_bind[idx] += assoc.exp() / z;
        }
        if end_mass > 0.0 {
            let bsum: f64 = (0..VOCAB).filter(|&i| !is_word_char(idx_char(i))).map(|i| p_char[i]).sum();
            for i in (0..VOCAB).filter(|&i| !is_word_char(idx_char(i))) {
                p_bind[i] += end_mass * if bsum > 0.0 { p_char[i] / bsum } else { 0.0 };
            }
        }
        let mut hybrid = [0.0f64; VOCAB];
        // Word-start gating: at a word start the binding layer knows
        // *which* word, the char layer knows *whether* a word comes now
        // (after `println!` it is sure of '(', after "is " of a word).
        // Binding mass is scaled by the char layer's word-start belief;
        // non-word symbols keep their char-layer probability. Sums to 1.
        let w_start = if self.partial.is_empty() {
            (0..VOCAB).filter(|&i| is_word_char(idx_char(i))).map(|i| p_char[i]).sum::<f64>()
        } else { 1.0 };
        for i in 0..VOCAB {
            hybrid[i] = if self.partial.is_empty() && !is_word_char(idx_char(i)) {
                p_char[i]
            } else {
                (1.0 - g) * p_char[i] + g * w_start * p_bind[i]
            };
        }
        hybrid
    }

    fn begin_context(&mut self) {
        for &j in &self.touched {
            self.state[j] = 0.0;
            self.in_state[j] = false;
        }
        self.touched.clear();
        self.prediction = [1.0 / VOCAB as f64; VOCAB];
        self.prev_units = None;
        self.hist.clear();
        self.epi_anchor = EPI_ANCHOR_BASIS;
        self.epi_anchor_len = 0;
        self.recent.clear();
        self.cue_version += 1;
        self.partial.clear();
        self.token_pos = 0;
    }
}

impl HybridModel {
    /// Prefix continuation (code, unfinished text): the seed may end
    /// mid-word, so no turn-end boundary is inserted; the model decides
    /// how the word ends ('!' after "hello, world").
    pub fn complete(&self, prefix: &str, max_chars: usize) -> String {
        self.decode(prefix, max_chars, false)
    }

    fn decode(&self, seed: &str, max_chars: usize, turn_end: bool) -> String {
        // Context-only: work on a clone so generation never contaminates
        // the live learning state.
        let mut m = self.clone();
        m.begin_context();
        m.answering = turn_end;
        for c in seed.chars() {
            m.absorb_raw(c, false);
        }
        // Only complete a trailing word; code prompts ending in a
        // symbol (quote, brace, paren) must not get a corrupting space.
        if turn_end && seed.chars().last().map_or(false, is_word_char) {
            m.absorb_char(' ', false);
        }
        let mut out = String::new();
        let mut shift_pending = false;
        for _ in 0..max_chars {
            let dist = m.distribution();
            let mut best = 0usize;
            for i in 1..VOCAB {
                if dist[i] > dist[best] { best = i; }
            }
            let ch = idx_char(best);
            push_symbol(&mut out, &mut shift_pending, ch);
            if ch == SHIFT { m.char_step(SHIFT, false); } else { m.absorb_char(ch, false); }
            // A blank line ends a reply/program (paragraph boundary).
            if out.ends_with("\n\n") { break; }
            // Sentence-end double space, but never indentation.
            let line = out.rsplit('\n').next().unwrap_or("");
            if out.len() >= 40 && line.ends_with("  ") && !line.trim().is_empty() {
                break;
            }
            // Greedy-loop guards ("matt matt", "is my name is my name")
            // on word tokens, truncating at byte positions so whitespace
            // and punctuation survive.
            if !is_word_char(ch) {
                let spans = word_spans(&out);
                let n = spans.len();
                // A loop is a run of k words repeated verbatim (separators
                // included) with only whitespace between the two copies:
                // "matt matt", "is my name is my name". "i32) -> i32" is
                // not a loop: code repeats tokens across punctuation.
                let repeats = |k: usize| -> bool {
                    if n < 2 * k { return false; }
                    let a = &out[spans[n - 2 * k].0..spans[n - k - 1].1];
                    let b = &out[spans[n - k].0..spans[n - 1].1];
                    a == b && out[spans[n - k - 1].1..spans[n - k].0].trim().is_empty()
                };
                let cut = if repeats(1) {
                    Some(spans[n - 1].0)
                } else if repeats(3) {
                    Some(spans[n - 3].0)
                } else if repeats(2) {
                    Some(spans[n - 2].0)
                } else { None };
                if let Some(c) = cut { out.truncate(c); break; }
                if n >= 40 { break; }
            }
        }
        if turn_end { out.trim_start_matches(' ').trim_end().to_string() } else { out.trim_end().to_string() }
    }
}

impl Model for HybridModel {
    fn learn(&mut self, source: &str, text: &str) -> LearningEvent {
        self.epi_learning = self.episodic_sources.iter().any(|s| s == source);
        self.df_seen.clear();
        self.mf_seen.clear();
        self.epi_anchor = EPI_ANCHOR_BASIS;
        self.epi_anchor_len = 0;
        let mut bits = 0.0;
        let mut n = 0usize;
        for raw in text.chars() {
            bits += self.raw_bits(raw, true);
            n += 1;
        }
        self.total_chars += n as u64;
        self.seq += 1;
        LearningEvent {
            seq: self.seq,
            source: source.to_string(),
            chars_learned: n,
            mean_surprise_bits: if n > 0 { bits / n as f64 } else { 0.0 },
            total_chars_learned: self.total_chars,
            contexts: self.contexts(),
        }
    }

    fn generate(&self, seed: &str, max_chars: usize) -> String {
        // Chat turn: the seed is a finished message, so a trailing word
        // is complete and becomes a binding cue ("what is my name").
        self.decode(seed, max_chars, true)
    }

    fn surprise(&self, text: &str) -> f64 {
        let mut m = self.clone();
        m.begin_context();
        let mut bits = 0.0;
        let mut n = 0usize;
        for raw in text.chars() {
            bits += m.raw_bits(raw, false);
            n += 1;
        }
        if n == 0 { 0.0 } else { bits / n as f64 }
    }

    fn total_chars_learned(&self) -> u64 {
        self.total_chars
    }
}

#[cfg(test)]
mod hybrid_tests {
    use super::*;

    /// First word token (maximal word-char run): a learned trailing
    /// period must not turn a correct answer into a miss.
    fn fw(s: &str) -> Option<&str> { word_spans_test(s).into_iter().next() }
    fn word_spans_test(s: &str) -> Vec<&str> {
        s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect()
    }

    #[test]
    fn dotnet_random_matches_csharp() {
        // Verified against .NET 8: new Random(seed).Next(2048)
        assert_eq!(DotNetRandom::new(4242).next_below(2048), 1749);
        assert_eq!(DotNetRandom::new(12161).next_below(2048), 1926);
        assert_eq!(DotNetRandom::new(1168152).next_below(2048), 1847);
        assert_eq!(DotNetRandom::new(-12345).next_below(2048), 136);
        assert_eq!(DotNetRandom::new(0).next_below(2048), 1487);
    }

    #[test]
    fn hybrid_hello_world() {
        let facts = [
            ("sela","bananas"),("tomas","volcanoes"),("priya","calligraphy"),
            ("jonas","telescopes"),("mira","origami"),("kofi","drums"),
            ("lena","glaciers"),("omar","saffron"),("ines","harbors"),
            ("pavel","meteorites"),("noor","textiles"),("felix","astrolabes"),
            ("alma","porcelain"),("rune","fjords"),("tara","monsoons"),
            ("ivan","observatories"),("zoya","madrigals"),("hugo","canyons"),
            ("elif","lighthouses"),("mateo","vineyards"),
        ];
        let mut m = HybridModel::new();
        m.learn("seed", "hello. i am learning in public. every conversation teaches me. \
            tazup is a movement to raise an ai on devices people provision, \
            for the benefit of all life. talk to me and watch me learn. ");
        let stream: Vec<&str> = include_str!("../examples/preschool_stream.txt").lines().collect();
        for (i, (name, thing)) in facts.iter().enumerate() {
            m.learn("teach", &format!(
                "hello. my name is {name}. i am {name} and i like {thing}. nice to meet you. "
            ));
            // Realistic preschool stream (founder ruling, option a).
            m.learn("chat", stream[i]);
        }
        let mut hello = 0;
        let mut paraphrase = 0;
        let mut reverse = 0;
        for (name, thing) in facts {
            let out = m.generate(&format!("i like {thing} and my name is "), 16);
            if fw(&out) == Some(name) { hello += 1; }
            let out = m.generate(&format!("{thing} is what i like and my name is "), 16);
            if fw(&out) == Some(name) { paraphrase += 1; }
            let out = m.generate(&format!("the person who likes {thing} is called "), 16);
            if fw(&out) == Some(name) { paraphrase += 1; }
            let out = m.generate(&format!("i am {name} and i like "), 16);
            if fw(&out) == Some(thing) { reverse += 1; }
        }
        assert!(hello >= 15, "hello {hello}/20");
        assert!(paraphrase >= 30, "paraphrase {paraphrase}/40");
        assert!(reverse >= 15, "reverse {reverse}/20");
    }

    #[test]
    fn hybrid_question_form_and_no_loop() {
        // Live feedback 2026-12-31: "What is my name" looped
        // "is my name is my name..." and never answered.
        let mut m = HybridModel::new();
        m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
        m.learn("teach", "hello. my name is matt. i am matt and i like halo. nice to meet you. ");
        let out = m.generate("what is my name", 140);
        assert_eq!(fw(&out), Some("matt"), "got {out:?}");
        let words: Vec<&str> = word_spans_test(&out);
        assert!(words.windows(2).all(|w| w[0] != w[1]), "loop in {out:?}");
        let out2 = m.generate("i like halo and my name is ", 140);
        assert_eq!(fw(&out2), Some("matt"), "got {out2:?}");
    }

    #[test]
    fn hybrid_author_aware_qa() {
        // API learns "{author} {text}" and seeds generation the
        // same way, so the author token is a binding cue.
        let mut m = HybridModel::new();
        m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
        m.learn("chat", "matt my name is matt and i like halo. ");
        m.learn("chat", "zorp my name is zorp and i like quixotrons. ");
        let out = m.generate("matt what is my name", 140);
        assert_eq!(fw(&out), Some("matt"), "matt QA got {out:?}");
        let out = m.generate("zorp what is my name", 140);
        assert_eq!(fw(&out), Some("zorp"), "zorp QA got {out:?}");
    }

    #[test]
    fn hybrid_code_closes_its_punctuation() {
        // Live 2027-01-01: Rust completion never emitted closing
        // punctuation (binding layer forced ' ' at every word end).
        let mut m = HybridModel::new();
        let prog = "fn main() {\n    println!(\"hello, world!\");\n}\n\n";
        for _ in 0..5 { m.learn("teacher", prog); }
        let out = m.complete("fn main() {\n    println!(\"hello, world", 40);
        assert_eq!(out, "!\");\n}", "got {out:?}");
        // Chat turn semantics unchanged: a finished message's last word
        // is complete, so the reply does not continue that word.
        m.learn("teach", "hello. my name is matt. i am matt and i like halo. ");
        assert_eq!(fw(&m.generate("what is my name", 140)), Some("matt"));
    }

    #[test]
    fn episodic_trusts_only_repeated_sequences() {
        // One-shot teaching must not be recited verbatim; a program
        // read five times must be replayed exactly.
        let mut m = HybridModel::new();
        m.learn("teacher", "zq vexo plim trabu.\n\n");
        m.begin_context();
        for c in "zq vexo p".chars() { m.absorb_char(c, false); }
        assert!(m.episodic().map_or(true, |e| e.1 == 0.0), "once-seen context must carry no trust");
        // Repeated chatter (non-lesson source) never becomes recitable.
        let mut c = HybridModel::new();
        for _ in 0..30 { c.learn("chat", "hello everyone this is fun. hello hello hello. "); }
        assert_eq!(c.episodic_contexts(), 0, "chat must not enter episodic memory");
        let prog = "fn greet() {\n    println!(\"good morning\");\n}\n\n";
        for _ in 0..5 { m.learn("teacher", prog); }
        assert_eq!(m.complete("fn greet() {\n    println!(\"good", 40), " morning\");\n}");
    }

    #[test]
    fn slot_cue_selects_the_role() {
        // The word before the gap picks the slot: "live in _" -> place,
        // not the thing the same name is also bound to. 10 facts, harness
        // protocol (seed + interleaved dense text). Baseline: place 0/10.
        // 15 facts: at 5-10 facts main and this rule both still fail (see docs);
        // at 15 main scores do-you-know 0/15, this rule 15/15.
        let facts = [("bram","sundials","bergen"),("celia","accordions","paris"),("dario","lighthouses","naples"),
            ("esme","tidepools","cornwall"),("finn","embroidery","dublin"),("greta","falconry","salzburg"),
            ("hamid","cartography","cairo"),("iris","stargazing","reykjavik"),("jonas","origami","kyoto"),("kira","pottery","santafe"),
            ("lucas","astronomy","atacama"),("mabel","sailing","auckland"),("nico","gardening","provence"),
            ("opal","photography","marrakech"),("pavel","baking","prague")];
        let mut m = HybridModel::new();
        m.learn("seed", "hello. i am learning in public. every conversation teaches me. \
            tazup is a movement to raise an ai on devices people provision, \
            for the benefit of all life. talk to me and watch me learn. ");
        let dense = "the history of the island spans many centuries. traders arrived by ship \
            and built harbors along the coast. mountains rise in the interior and rivers \
            run to the sea. people farm the valleys and fish the waters. ";
        for (i, (n, t, p)) in facts.iter().enumerate() {
            m.learn("chat", &format!("{n} my name is {n} and i like {t} and i live in {p}. "));
            if i % 4 == 3 { m.learn("url", dense); }
        }
        let place = facts.iter().filter(|(n, _, p)| fw(&m.generate(&format!("my name is {n} and i live in "), 40)) == Some(*p)).count();
        let thing = facts.iter().filter(|(n, t, _)| fw(&m.generate(&format!("my name is {n} and i like "), 40)) == Some(*t)).count();
        assert!(place >= 9 && thing >= 9, "place {place}/10 thing {thing}/10");
    }

    #[test]
    fn pattern_completion_answers_where_but_not_in_code() {
        // "where do i live" -> imagine "live in _" -> place (baseline: thing).
        let facts = [("bram","sundials","bergen"),("celia","accordions","paris"),("dario","lighthouses","naples"),
            ("esme","tidepools","cornwall"),("finn","embroidery","dublin")];
        let mut m = HybridModel::new();
        m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
        for (n, t, p) in facts { m.learn("chat", &format!("{n} my name is {n} and i like {t} and i live in {p}. ")); }
        for (n, t, p) in facts {
            assert_eq!(fw(&m.generate(&format!("{n} where do i live"), 40)), Some(p));
            assert_eq!(fw(&m.generate(&format!("{n} what do i like"), 40)), Some(t));
        }
        // Continuing a prefix must not skip the predictable successor
        // ("greet" -> "println"): without the answering gate this emitted
        // "() {\n    good morning..." (Set F protocol, verified to fail).
        let progs = [
            "fn main() {\n    let y = 7 * 6;\n    println!(\"{}\", y);\n}\n",
            "fn square(n: u32) -> u32 {\n    n * n\n}\n",
            "fn main() {\n    let mut total = 0;\n    total += 5;\n    println!(\"{}\", total);\n}\n",
            "fn greet() {\n    println!(\"good morning\");\n}\n",
            "fn main() {\n    if 4 > 2 {\n        println!(\"yes\");\n    }\n}\n",
        ];
        let mut c = HybridModel::new();
        c.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
        for round in 0..5 {
            for (i, p) in progs.iter().enumerate() {
                c.learn("teacher", &format!("{p}\n"));
                if (round + i) % 2 == 0 { c.learn("teacher", "this is an apple. an apple is a fruit. "); }
            }
        }
        assert_eq!(c.complete("fn greet", 60), "() {\n    println!(\"good morning\");\n}");
    }

    #[test]
    fn episode_anchor_replays_from_a_short_prompt() {
        // Two programs share their last lines; only the episode start
        // ("fn max" vs "fn double") says which one we are in.
        let progs = [
            "fn max(a: i32, b: i32) -> i32 {\n    if a > b {\n        a\n    } else {\n        b\n    }\n}\nfn main() {\n    println!(\"{}\", max(4, 9));\n}\n",
            "fn double(x: i32) -> i32 {\n    x * 2\n}\nfn main() {\n    println!(\"{}\", double(21));\n}\n",
        ];
        let mut m = HybridModel::new();
        for _ in 0..5 { for p in progs { m.learn("teacher", &format!("{p}\n")); } }
        for p in progs {
            let sig = &p[..p.find('(').unwrap()];
            assert_eq!(format!("{sig}{}\n", m.complete(sig, 200)), p);
        }
    }

    #[test]
    fn loop_guard_cuts_word_loops_not_code_repeats() {
        let mut m = HybridModel::new();
        for _ in 0..5 { m.learn("teacher", "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n\n"); }
        assert_eq!(m.complete("fn add", 60), "(a: i32, b: i32) -> i32 {\n    a + b\n}");
        let mut e = HybridModel::new();
        e.learn("teach", "hello. my name is matt. i am matt and i like halo. ");
        let out = e.generate("what is my name", 140);
        let w: Vec<&str> = word_spans_test(&out);
        assert!(w.windows(2).all(|x| x[0] != x[1]), "loop in {out:?}");
    }

    #[test]
    fn identity_questions_do_not_hinge_on_word_counts() {
        // "me"/"you" occur in a few stream sentences; raw-count rarity let one of
        // them outrank the name and take over the answer. Episode frequency
        // (sentences, then messages) keeps the name as the identifying cue.
        // 15 facts: at 5-10 facts main and this rule both still fail (see docs);
        // at 15 main scores do-you-know 0/15, this rule 15/15.
        let facts = [("bram","sundials","bergen"),("celia","accordions","paris"),("dario","lighthouses","naples"),
            ("esme","tidepools","cornwall"),("finn","embroidery","dublin"),("greta","falconry","salzburg"),
            ("hamid","cartography","cairo"),("iris","stargazing","reykjavik"),("jonas","origami","kyoto"),("kira","pottery","santafe"),
            ("lucas","astronomy","atacama"),("mabel","sailing","auckland"),("nico","gardening","provence"),
            ("opal","photography","marrakech"),("pavel","baking","prague")];
        let stream: Vec<&str> = include_str!("../examples/preschool_stream.txt").lines().collect();
        let mut m = HybridModel::new();
        m.learn("seed", "hello. i am learning in public. every conversation teaches me. \
            tazup is a movement to raise an ai on devices people provision, \
            for the benefit of all life. talk to me and watch me learn. ");
        for (i, (n, t, p)) in facts.iter().enumerate() {
            m.learn("chat", &format!("{n} my name is {n} and i like {t} and i live in {p}. i am {n}. "));
            m.learn("chat", stream[i]);
        }
        for q in ["who am i", "tell me my name", "do you know my name", "what is my name"] {
            let ok = facts.iter().filter(|(n, _, _)| fw(&m.generate(&format!("{n} {q}"), 40)) == Some(*n)).count();
            assert!(ok >= 14, "{q:?}: {ok}/15");
        }
    }

    #[test]
    fn alphabet_is_consistent_and_holds_rust_symbols() {
        assert_eq!(SYMBOLS.chars().count(), VOCAB);
        let mut seen = std::collections::HashSet::new();
        assert!(SYMBOLS.chars().all(|c| seen.insert(c)), "duplicate symbol");
        for c in "%\\`^~@$".chars() { assert!(char_idx(c).is_some(), "{c:?} unrepresentable"); }
    }

    #[test]
    fn shift_decoder_edge_cases() {
        let fold = |syms: &str| { let mut o = String::new(); let mut p = false; for c in syms.chars() { push_symbol(&mut o, &mut p, c); } o };
        assert_eq!(fold("⇧vec"), "Vec");
        assert_eq!(fold("abc⇧"), "abc", "trailing shift leaves no trace");
        assert_eq!(fold("⇧(x"), "(x", "shift before a non-letter is dropped");
        assert_eq!(fold("⇧⇧ok"), "Ok", "double shift acts once");
        assert_eq!(fold("⇧m⇧a⇧x"), "MAX", "all-caps word");
        assert_eq!(fold("⇧1x"), "1x", "shift before a digit is dropped");
    }

    #[test]
    fn capitals_round_trip_and_keep_word_identity() {
        let mut m = HybridModel::new();
        for _ in 0..5 { m.learn("teacher", "fn big() -> Vec<u8> {\n    const MAX: u8 = 9;\n    vec![MAX]\n}\n\n"); }
        assert_eq!(m.complete("fn big", 80), "() -> Vec<u8> {\n    const MAX: u8 = 9;\n    vec![MAX]\n}");
        // Binding identity: a capitalised fact answers a lowercase question and vice versa.
        let mut e = HybridModel::new();
        e.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
        e.learn("chat", "Bram my name is Bram and I like sundials. ");
        e.learn("chat", "celia my name is celia and i like accordions. ");
        assert_eq!(fw(&e.generate("bram what is my name", 40)).map(|w| w.to_ascii_lowercase()), Some("bram".into()));
        assert_eq!(fw(&e.generate("Celia what is my name", 40)).map(|w| w.to_ascii_lowercase()), Some("celia".into()));
        // Surprise is per original character: "Vec" counts as 3 characters.
        assert!(m.surprise("Vec").is_finite());
    }

    #[test]
    fn hybrid_surprise_falls_with_repetition() {
        let mut m = HybridModel::new();
        let text = "the universe is learning to know itself. ";
        let first = m.learn("test", text);
        let mut last = first.clone();
        for _ in 0..14 {
            last = m.learn("test", text);
        }
        assert!(last.mean_surprise_bits < first.mean_surprise_bits);
    }
}
