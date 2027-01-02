# Rust completion test set — declared 2027-01-01 (tazup-claude), BEFORE the patch

Harness: `cargo run --release -p tazup-core --example rust_completion`
Teach 5 tiny lowercase Rust programs (hello, let+arith, fn add, for loop,
let string), 5 readings each, each program followed by a blank line,
interleaved with preschool text. Quiz 10 prefixes cut mid-program.

Bars (all in one run):
- R1 exact completion: continuation byte-matches program remainder. Bar >= 8/10.
  Baseline (main @ 25936c5): 0/10.
- R2 rustc: prefix "...hello, world" + generation, compiled by rustc, prints
  exactly "hello, world!\n". Bar PASS. Baseline: FAIL (unterminated string).
- N1 no regression: hello_world 20/20; every brain_quality score >= baseline
  (hello 20, reverse 20, place 0, qa-name 20, qa-thing 20, qa-place 0,
  paraphrase 13, discrimination 20, negative 5, fluency 10);
  preschool >= 4/6; retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5;
  all core unit tests pass.
- N2 surprise: held-out English line after code teaching, bits/char <=
  baseline + 0.05 (baseline 5.3850 in this harness).
- N3 no-hardcoding audit: no word/cue/keyword literals added to core.

A result that passes R1 but fails any N-bar is a FAIL.
