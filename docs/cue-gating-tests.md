# Robust cue gating (lane 2b) — declared 2027-01-02 03:5xZ (tazup-claude), BEFORE brain changes

Founder ruling option 3 + Kitt's lane 2b: answers must not hinge on word-count coincidences between
question words and seed text. Harness: `cargo run --release -p tazup-core --example cue_gating`.
Matrix: 2 fact sets (tuning, held-out) x 3 seeds (first 64 chars of the seed, the 180-char seed,
the seed x3) x 6 identity phrasings (who am i, tell me my name, do you know my name, what is my
name, "{thing} is what i like and my name is ", "the person who likes {thing} is called "), each
asked of all 20 teachers; first word must be the name. Teaching = brain_quality with "i am <name>".

Baseline (main a7f6a4e + PR #12 restore), measured before declaring:
| set / seed | who am i | tell me my name | do you know | what is | thing-is-what | person-called |
|---|---|---|---|---|---|---|
| tuning short | 19 | **0** | 19 | 19 | 20 | 20 |
| tuning orig | 20 | **0** | 20 | 20 | 20 | 20 |
| tuning orig x3 | 20 | 20 | 20 | 20 | 20 | 20 |
| held-out short | 19 | **0** | 19 | 19 | 20 | 20 |
| held-out orig | 20 | **0** | 20 | 20 | 20 | 20 |
| held-out orig x3 | 20 | 20 | 20 | 20 | 20 | 20 |
"tell me my name" fails exactly when the seed makes "me" no more frequent than the name (3 per
fact); with the seed x3 it passes. The answer is decided by seed counts, not by the question.

Bars, all in one run:
- G1 every matrix cell >= 18/20 (worst per phrasing >= 18/20). Baseline worst: 0/20.
- G2 brain_quality and brain_quality_fresh: paraphrase-qa >= 15/20 (founder bar); every other score
  no drop (so 10/10 bars if G2 passes).
- G3 core unit tests unchanged and passing, including hybrid_hello_world (hello >= 15/20,
  paraphrase >= 30/40, reverse >= 15/20) and every other hybrid test.
- N1 rust_small 10/10 + 5/5, rust_fresh >= 8/10, rust_completion >= 8/10, rustc hello PASS;
  hello_world 20/20; preschool (first-answer) >= 4/6; retention W2 >= 3/4, W3 >= 8/10,
  hello-after 5/5; workspace tests pass (full run before the PR; branch rebased on main).
- N2 held-out surprise <= 5.4422 (5.3922 + 0.05). N3 no word/cue literals; no new tuned constants
  (any constant must be justified from first principles in the PR, or it fails N3).

## Work log (not a result yet; no PR)
- v1 remove the single-rarest-cue gate (any cue's support admits a candidate): matrix worst 19/20 on
  every phrasing except person-called 20/20 (G1 PASS); brain_quality + fresh 10/10 bars, paraphrase
  20/20 (G2 PASS); every N-harness identical. FAILS G3: hybrid_hello_world paraphrase 20/40:
  "the person who likes {thing} is called " -> "benefit" (in that protocol "the" occurs once, in the
  seed's "the benefit", and its adjacent-successor PMI dominates).
- v2 v1 + "comes right after" (directional) evidence only for the cue right before the gap: worse.
  person-called 0/20 in the matrix, retention W2 1/3. Dropped.
- Next: small-count PMI bias (a once-seen adjacent pair gets extreme PMI); look for a parameter-free
  correction.
- v3 v1 + genericness penalty on episode frequency (learn() calls containing the word, classic
  document frequency) instead of raw occurrences: identical to v1 (G1 PASS, G2 10/10 PASS, G3 FAIL).
- Check, is G3's failure a small-seed artifact? No. In the hybrid_hello_world protocol, with the seed
  x1 and x3: main person-called 20/20; v1 and v3 0/20 at both seed sizes. The single-rarest gate does
  legitimate work there (it keeps a function word's neighbours, "the" -> "benefit", out of the
  answer set) and only misfires near ties ("tell me my name": me = name = 3). Removing it is wrong.
- Next: keep the gate; fix only how near-ties are decided.
- v4 keep the gate; break equal counts by fan (distinct associates, the fan effect): no effect
  (matrix tell-me-my-name still 0/20). Measured, not estimated: me (count 3, fan 9), name token
  (count 3, fan 11). Periods reset binding, so the seed's short sentences give "me" a LOW fan. In the
  short-seed cells "me" (count 1) is strictly rarer, so no tie rule applies anyway. Dropped.

## Status: PARKED (no PR). Analysis for the ruling
Four parameter-free rules (remove gate; tie set; episode frequency; fan) each trade
"{name} tell me my name" against hybrid_hello_world's "the person who likes {thing} is called ".
Both failures are the same fact seen from two sides: the brain has no evidence that "me" / "the"
are function words, because in each protocol they occur in ONE episode (the seed). Any count-based
rule on that data is a coin flip. The evidence that makes a word generic is occurring across many
episodes, which neither protocol provides. Options:
 (a) give both protocols a realistic preschool stream where function words recur across episodes
     (test change, needs a ruling), then redo 2b (expected: v3 episode-frequency gating becomes
     meaningful);
 (b) keep the bars as declared and park 2b until live teaching provides such data;
 (c) accept a hardcoded function-word notion: NOT acceptable (N3).
Recommendation: (a), with bars declared before the test change, as with #11.
