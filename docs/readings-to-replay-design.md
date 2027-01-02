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
3, 4, 3, 3, 4. Set S: budget 3 1/6 (with fizz), budget 5 6/6.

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
