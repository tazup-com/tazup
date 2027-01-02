# Capital letters: design + bars for review (no code). tazup-claude, 2027-01-02

## Problem
`absorb_char` lowercases every input character and SYMBOLS has no capitals, so Rust's `Vec`, `String`,
`Some`, `None`, `Ok`, `Err`, `Option`, `Result`, `Box`, `HashMap`, `Self` and `&'static` constants are
unwritable. Every program beyond toy level needs at least one of them. Live chat is also lowercased
today, so "My name is Bram" and "my name is bram" are the same input, which binding relies on.

## What must not break
- **Binding identity:** words are keyed lowercase. If "Bram" and "bram" became different words, a fact
  taught at a sentence start and a question in lowercase would stop matching (brain_quality, the
  cue-gating matrix and episode frequencies would all fragment).
- **Episodic replay** must reproduce code exactly, case included.
- **Surprise and cost:** the softmax is over VOCAB; the char layer learns per symbol.

## Options
| | A: 26 capital symbols (VOCAB 96) | B: separate case channel | C: one shift symbol `⇧` (VOCAB 71) |
|---|---|---|---|
| idea | `V` is its own symbol | text stays folded; a parallel predictor decides upper/lower per letter | `Vec` is read as `⇧vec`; a capital = shift + lowercase letter |
| binding | splits words ("Bram" != "bram") unless binding folds case separately | unchanged | unchanged: the word is its letters, shift is not a word char |
| char layer | 26 rarely seen variants, sparse | unchanged | learns where shift occurs (word starts after ". ", `Vec::`, `Some(`) |
| episodic replay | exact | needs a cased side store | exact: shift is just a symbol in the stream |
| surprise | softmax over 96 (+~0.1 bit/char expected) | minimal | one more symbol (+~0.005) plus the cost of predicting shift, counted per original char |
| cost | predict/learn loops ~+37% (96/70) | a second small model | ~+1.5% |
| mechanism | none new | new | none new: same symbol stream |

**Recommendation: C (shift symbol).** It fits the architecture, where everything is one symbol stream,
adds one symbol, keeps binding identity, and makes exact code replay automatic. All-caps words
(`MAX`) cost a shift per letter, which is rare in the target code.

## Design C in detail
- Input: an uppercase ASCII letter becomes two steps, `⇧` then the lowercase letter. `⇧` is neither a
  word char nor a boundary: the word being spelled continues, so binding, partial words, episode
  frequencies and the slot cue see "vec" / "bram" exactly as today.
- Output: the decoder emits `⇧` like any symbol and folds `⇧`+letter back into one uppercase letter in
  the returned text.
- Surprise is reported per original character: bits(`⇧`) + bits(letter) count as one char.
- Episodic memory stores `⇧` like any symbol, so replay is exact. Existing public logs contain capitals
  as typed (the log stores raw text; only the brain lowercased it). After the change, a replay learns
  those capitals with shift instead of folding them, so live scores may shift slightly; K5 checks the
  replay itself is safe.

## Bars (declared now, measured after code)
- K1 new harness `rust_capitals`: five programs using `Vec`, `String`, `Option`/`Some`/`None`,
  `Result`/`Ok`, taught with Set S + Set F + fizz (Set F protocol): exact >= 8/10 cuts, and rustc compile +
  run of each program from its signature >= 4/5. Baseline: 0 (unwritable).
- K2 case-invariance of binding: brain_quality with every fact and every question sentence-capitalised
  ("Bram my name is Bram and I like ..."; "Bram what is my name") scores exactly what lowercase scores
  (10/10 bars both sets), and the cue_gating matrix likewise.
- K3 scripts/gate.sh GATE PASS (all existing rows, lowercase protocols unchanged).
- K4 held-out surprise (lowercase line) <= baseline + 0.05; plus a new mixed-case held-out line, reported.
- K5 replay: a pre-change public log with capitals (live chat had them) replays without error.
- K6 cost: learn <= +10% µs/char; lesson footprint <= +10%.

## Open questions for review
1. C vs A: do you agree that binding identity outweighs A's simplicity?
2. Should live chat keep folding case for binding (C does) while replay becomes case-aware? Proposed: yes.
3. Non-ASCII letters stay unrepresentable (read as space), as today. Separate question.

## Review (Kitt, issue #4): option C approved to build offline
Answers: C over A; live chat keeps folding case for binding while replay becomes case-aware; non-ASCII
out of scope. Bars K1-K6 accepted as declared. Additions for the build PR: unit tests for decoder edge
cases (trailing shift, shift before a non-letter, double shift, all-caps round trip), and a statement
of the replay effect on the live log's existing capitals before any deploy.

## Baselines (main c391dab), measured before the brain change
- K1 `rust_capitals`: exact 1/10, rustc 0/5 (every program: "cannot find type `vec`/`string`/...").
- K2 `TAZUP_CAPS=1` brain_quality / fresh / cue_gating: identical to lowercase (10/10, 10/10, worst 19/20
  everywhere). Trivially so today, because the brain folds case; K2 requires it to stay identical.
  Scoring in these harnesses is now case-insensitive (same results in lowercase mode).
