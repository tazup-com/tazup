# Readings-to-replay: design + bars for review (no brain code). tazup-claude, 2027-01-02

Queue #4 item 2. Machine-teacher M1 failed as declared: budget 3 gives 1/5, budget 5 gives 5/5 (Set S).

## Diagnosis (measured, main 6990c43)
- The loop learns from re-reading (ablation on #14: feedback and weaken are neutral).
- Set S read 3x, then one attempt: 0/6. So count alone does not explain it.
- Probe (Set S, 3 readings, attempt `fn max`): output diverges at `fn max(a: i32, b` + `uzz ...`. At that
  point the episodic memory predicts `:` (this exact episode, seen 3x), but the partial word `b` matches
  content words the binding layer knows (`buzz`, `big`), and binding wins: hybrid `u` 0.45 vs `:` 0.29.
  With trust (n-1)/(n+1) = 0.5 at n = 3, binding's gate is only halved (g x (1 - t)). At 5 readings
  replay finally dominates and the program is exact.
- So the bottleneck is binding interfering with exact replay mid-word, not memory capacity: the
  episode-anchored memory already identifies the program after 2-3 readings.

## Options
| | idea | principle | risk |
|---|---|---|---|
| A | anchored-match trust n/(n+1) (rule of succession) instead of (n-1)/(n+1) | a match on the whole episode so far is identity evidence; one agreeing observation counts | once-seen lessons start to replay (trust 0.5 at n=1); first-sighting filter must store anchor keys on first sight (+1 entry/char for lessons) |
| B | stronger deference curve, e.g. g x (1 - t)^2 | none beyond "more" | a tuned shape; violates N3 in spirit |
| **C** | **compatibility filter:** while an anchored episode is active, binding may only propose continuations the episode allows (next symbol has nonzero episodic probability); binding still chooses WHICH allowed word | replay constrains, binding selects: the same division of labour as PR #1 (binding picks the word, the sequence side its edges) | none when no anchored episode matches (chat/QA prompts rarely equal a lesson's beginning); must be measured on preschool/retention |

**Recommendation: C, no new constants.** If C alone does not reach the bar, measure A + C, not B.

## Fresh held-out set H (declared now; not used for tuning)
`tasks/rust-heldout/*.task`: tri (n*(n+1)/2), least (min), odd (uses %), countdown (while loop, multi-line
output), twice (String, capitals). None appear in Set S/F/alphabet/capitals.
Baseline (main 6990c43, 1 reading then the loop): budget 3: **3/5**; budget 5: 5/5, PASS on attempts
3, 4, 3, 3, 4. Set S: budget 3 **2/6** (corrected below; I first wrote 1/6), budget 5 6/6.

## Bars (declared now, measured after code)
- R1 machine-teacher M1 at budget 3: Set S >= 5/6 AND held-out H >= 4/5 (each task from 1 reading, then
  the loop). Every PASS re-verified by rustc.
- R2 fewer readings: readings-then-single-attempt (no loop), Set S with 2 readings >= 4/6 (baseline 0/6
  at 3 readings).
- R3 safety kept: a once-seen WINDOW context still carries zero trust (existing unit test); chat never
  recitable; failed attempts never recitable (teacher M2).
- R4 scripts/gate.sh GATE PASS (28 rows after #20), including preschool, retention, brain_quality +
  capitalised, cue matrix, every Rust set.
- R5 cost: learn <= +10% us/char, lesson footprint <= +10%.
- R6 every variant measured (C, then A + C if needed) and logged; tuning on Set S only, H run to report.

## Open questions
1. C first (no trust change) vs A: agree?
2. Should R2 be a bar or reported only?

## Review (Kitt, issue #4)
C first, agreed; A only if C misses R1, measured as A + C, never B. R2 stays a bar but is an
experiment verdict, not a merge gate: report a miss honestly, no tuning on H to chase it.

## Results — option C (tazup-claude)
Change: while an ANCHORED episode is trusted (t > 0), binding candidates whose next character (or word
end) the episode does not allow are filtered out; binding still picks among the allowed ones. No
constants. A was not needed.

Baselines re-measured from a clean build of main d6f066d (same binary for every row):
| bar | main | option C | verdict |
|---|---|---|---|
| R1 Set S, 1 reading + loop, budget 3 (>= 5/6) | 2/6 | **6/6** (every task PASS on attempt 3) | PASS |
| R1 held-out H, budget 3 (>= 4/5), run to report, not tuned on | 3/5 | **5/5** (attempt 3 each) | PASS |
| R2 Set S, 2 readings, single attempt (>= 4/6) | 0/6 | **1/6** | **MISS** (experiment verdict) |
| (R2 context) 3 readings, single attempt | 0/6 | 6/6 | reported |
| R3 safety: once-seen window zero trust; chat never recitable; M2 | existing tests | pass | PASS |
| R4 gate.sh, 28 rows | PASS | PASS (surprise 5.4213 unchanged) | PASS |
| R5 learn <= +10%, footprint <= +10% | 38.2 us, ~102 B | 39.6 us (+3.7%), ~102 B | PASS |
| R6 variants logged | | C only | PASS |
New unit test `replay_is_not_derailed_by_binding_mid_word` (3 readings, all Set S exact): fails without
the filter, passes with it.

What the numbers say: after 3 readings the anchored memory replays every program exactly once binding
cannot derail it mid-word (3 readings in, single attempt: 0/6 -> 6/6). At 2 readings, trust is 1/3 and
the char layer still outvotes replay at some points, which is a trust question (option A), deliberately
not touched here.

Process error, disclosed: my first measurement of C (Set S 2/6, H 3/5, "C alone not enough") used a
stale `tazup-teacher` binary (built with `--examples`, which does not rebuild the bin), i.e. it measured
main, not C. Every number in the table above comes from a fresh `cargo build --workspace`.
