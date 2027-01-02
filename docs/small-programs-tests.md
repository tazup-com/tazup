# Small programs test set (Set S) — declared 2027-01-02 03:4xZ (tazup-claude), BEFORE brain changes

Queue #4 item 3. Harness: `cargo run --release -p tazup-core --example rust_small`.
Five held-out helper+main programs (max, total, fact, big, double), taught as "teacher" lessons
together with Set F in ONE brain (Set F protocol). Each program's helper name is unique.
- S-exact: 10 unambiguous cuts (signature-only and mid-body), exact remainder.
- S-rustc: from each signature prefix ("fn max", ...) generate the whole program, compile with
  rustc, run, compare stdout (9, 10, 120, true, 42).
- F-shared: Set F's 10 cuts scored in the same shared brain.

Baseline (main @ f834642), measured before declaring: S-exact 1/10, S-rustc 0/5, F-shared 8/10.
Observed: (1) mid-body cuts replay correctly up to the line shared by all five programs,
`println!("{}",`, then lose which program they are in (24-char episodic window); (2) signature-only
prompts ("fn max", 6 chars) are unique and seen 5x, but trust x L/24 gives them ~0.17, so binding
takes over and emits fragments.

Bars, all in one run:
- S1 S-exact >= 8/10.
- S2 S-rustc >= 4/5 (compiles AND prints the expected output).
- S3 F-shared >= 8/10; rust_fresh >= 8/10; rust_completion >= 8/10; rustc hello PASS.
- N1 brain_quality and brain_quality_fresh: every score no drop (9/10 bars, paraphrase 13/20);
  hello_world 20/20; preschool (first-answer) >= 4/6; retention W2 >= 3/4, W3 >= 8/10,
  hello-after 5/5; workspace tests pass (full run finished before the PR).
- N2 held-out surprise <= 5.4391.
- N3 no word/cue literals. N4 footprint (example footprint): lesson x2 <= 105 B/char (main ~70),
  chat 0 B.

Alphabet finding (not addressed here): SYMBOLS lacks % \ ` ^ ~ @ $, so remainder (fizzbuzz),
escapes and several operators are unwritable. Set S avoids them; follow-up item.

## Results — 2027-01-02 (tazup-claude)

Two changes, both required:
1. Episode-anchored episodic context (core): besides the 4..24-symbol windows, lessons also key the
   memory on a rolling hash of EVERY symbol since the episode began (start of a learn() call or a
   prompt, or after a blank line). Consulted first; trust = repetition rule only (no length
   discount), since an anchored match identifies the episode; ambiguous prefixes ("fn ma") show up
   as disagreeing counts, i.e. low trust. Lesson-source only, like all episodic learning.
2. Loop guard (decoder): a loop is k words repeated verbatim, separators included, with only
   whitespace between the copies. The old guard compared word tokens with punctuation stripped, so
   "(a: i32, b: i32) -> i32" was cut as a "i32 i32" loop.

| bar | baseline f834642 | patched | verdict |
|---|---|---|---|
| S1 S-exact >= 8/10 | 1/10 | 10/10 | PASS |
| S2 S-rustc >= 4/5 | 0/5 | 5/5 (9, 10, 120, true, 42) | PASS |
| S3 F-shared >= 8/10 | 8/10 | 10/10 | PASS |
| S3 rust_fresh / rust_completion / rustc hello | 8, 8, PASS | 10, 9 (ceiling: "fn main" ambiguous), PASS | PASS |
| N1 brain_quality + fresh | 9/10 bars | identical | PASS |
| N1 hello 20/20, preschool 4/6, retention 3/4 8/10 5/5 | | identical | PASS |
| N2 surprise <= 5.4391 | 5.3891 | 5.3922 | PASS |
| N4 footprint lesson x2 <= 105 B/char; chat 0 | ~70 | ~102; chat 0 | PASS (little margin) |
| tests | 28 | 30/30 (+2, each verified to fail without its fix) | PASS |

Ablation (Set S exact, rustc, F-shared, fresh): guard only 1/10, 0/5, 8/10, 8/10;
anchor only 6/10, 1/5, 9/10, 9/10; both 10/10, 5/5, 10/10, 10/10.

Costs, disclosed: one extra memory entry per lesson char (footprint ~70 -> ~102 B/char, just under
the 105 bar); learn ~25 -> ~36 us/char (not barred). No chat cost (chat stores nothing).
Alphabet gap (% \\ ` ^ ~ @ $) still open: fizzbuzz needs %.
