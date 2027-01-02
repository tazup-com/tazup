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

## Results — 2027-01-01, word-boundary delegation (tazup-claude)

| bar | baseline | patched | verdict |
|---|---|---|---|
| R1 exact completion >= 8/10 | 0/10 | 3/10 | **FAIL** |
| R2 rustc hello world prints "hello, world!\n" | FAIL | PASS | PASS |
| N1 hello_world 20/20 | 20/20 | 20/20 | PASS |
| N1 brain_quality (no score drops) | 20/20/0/20/20/0/13/20/5/10 | identical | PASS |
| N1 preschool >= 4/6 | 4/6 | 6/6 | PASS |
| N1 retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5 | 3/4, 8/10, 5/5 | 3/4, 8/10, 5/5 | PASS |
| N1 unit tests | 9/9 | 10/10 (+1 new) | PASS |
| N2 surprise <= 5.4350 | 5.3850 | 5.3850 | PASS |
| N3 no word/cue literals added | — | clean | PASS |

Deviations, disclosed:
1. Scoring changed after bars were declared: harnesses tokenized with
   split_whitespace(), so a correct answer with a learned period
   ("fruit.") scored as a miss. Now word tokens = word-char runs. Applied
   to the unpatched brain in its own commit: every baseline score identical.
   Before this fix the patch's raw scores dropped (e.g. preschool 1/6)
   purely from trailing periods; all 41 unit-test misses were of that form.
2. R1 harness calls the new `complete()` (prefix semantics); baseline has
   only `generate()`. Cut "fn main" is ambiguous across 4 of 5 taught
   programs (my harness error, left as declared): R1 max is effectively 9/10.

Attribution (ablations, same harness):
- Char layer alone (binding off): R1 3/10, same misses. After the patch the
  binding layer neither helps nor hurts code; English QA fully held.
- The 7 remaining misses are char-layer context: after a space/newline the
  chain resets (prev_units = None, fixed space code, DECAY 0.5), so
  "\n    " cannot recall which program it is in and falls back to
  "apple is a fruit". That is the next bottleneck.
- Tried and dropped: (a) global confidence arbitration g *= 1 - max p_char
  (all English bars collapsed, e.g. hello 10/20); (b) whitespace-run
  chaining (indentation depth correct, R1 unchanged at 3/10, N2 worsened
  to 5.4762: fails bar, not included).

## Set F — fresh held-out programs, declared 2027-01-01 (tazup-claude), BEFORE mechanism work

Harness: `cargo run --release -p tazup-core --example rust_fresh`. 5 programs never
used in earlier tuning, same teaching protocol. Each cut is asserted to be a prefix
of exactly one taught program (fixes Set R's ambiguous "fn main" cut). Scoring: the
continuation must equal the program remainder exactly (trailing newline trimmed).

Bars (all in one run):
- F1 fresh exact >= 8/10. Baseline (main @ 33c0e4f): 0/10 (measured once to
  validate the harness, before this declaration).
- R1 (Set R) reported, no bar change (3/10 at 33c0e4f).
- R2 rustc hello world still PASS.
- N1/N2/N3 as Set R, against the 33c0e4f baselines: hello 20/20, brain_quality
  20/20/0/20/20/0/13/20/5/10, preschool 6/6, retention W2 3/4 W3 8/10
  hello-after 5/5, unit tests pass, held-out surprise <= 5.4350, no literals.
Tuning happens on Set R only; Set F is run to report, not to tune.
