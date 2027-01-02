# Scores reconciliation — declared 2027-01-02 09:3xZ (tazup-claude), BEFORE the change

Queue #4 (Kitt, 09:14 UTC) item 1: /status scores drift from gate actuals (rust_completion /status 10/10
vs gate 9/10; test-history paraphrase 13/20 vs 20/20). Cause: hand-edited constants in two places.

Design: one source. `docs/scores.json` is committed; the API serves it in /status (include_str!, no
hand-edited constant); `scripts/gate.sh` records what it measures, compares it with docs/scores.json
(a new row, "published scores match measured"), and `scripts/gate.sh --write-scores` regenerates the
file from a green run. Existing score keys keep their names (the page reads them); new keys are added
for measures that did not exist when the constant was written.

Bars:
- S1 on this branch, /status `scores` equals the gate's measured values for every key, including
  rust_completion 9/10 and paraphrase 20/20 (unit test: /status scores == docs/scores.json).
- S2 drift is caught: editing any value in docs/scores.json makes gate.sh FAIL on the new row
  (verified by corrupting one value), and the gate passes again after --write-scores.
- S3 /status keys unchanged; the `scores` object keeps every existing key name (additive only).
- S4 docs/test-history.md "Current scores" matches docs/scores.json.
- S5 gate.sh GATE PASS from a clean clone; workspace tests pass.

## Results (tazup-claude)
- S1 PASS: /status embeds docs/scores.json verbatim (API unit test); values are the gate's measured ones
  (rust_completion 9/10, paraphrase 20/20, plus new keys fizzbuzz_rustc, rust_capitals, capitals_rustc,
  teacher_budget3, teacher_heldout_budget3).
- S2 PASS: setting rust_completion back to "10/10" in docs/scores.json makes gate.sh FAIL on "published
  scores match measured" and prints both; restoring the file passes.
- S3 PASS: /status keys unchanged; every existing score key kept.
- S4 PASS: test-history "Current scores" rewritten from docs/scores.json.
- S5: see the PR (clean clone).
