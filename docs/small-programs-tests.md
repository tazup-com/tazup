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
