# Paraphrase test set — declared 2027-01-02 03:1xZ (tazup-claude), BEFORE the patch (queue #4 item 2)

Diagnosis (main @ f834642), measured before declaring: paraphrase-qa 13/20 on both sets. Every
miss (7/7 on each set) is "{name} who am i" -> "learning public"; "tell me my name" and "do you
know my name" are 13/13. Cause: in the harness data "am" occurs once (seed: "i am learning"), the
same count as the teacher's name. Cue ranking keeps ONE rarest cue and requires every candidate to
be supported by it; the tie is broken by word order, "am" wins, and the name's candidates are
filtered out entirely.
Hypothesis: no arbitrary tie-break. All cues tied at the minimum count are "rarest"; a candidate
supported by any of them survives, and scores decide.

Harnesses: brain_quality (tuning), brain_quality_fresh (held-out, reported, not tuned on).
Bars, all in one run:
- A1 paraphrase-qa >= 15/20 on BOTH sets (founder bar). Baseline 13/20, 13/20.
- A2 qa-place and place stay 20/20 on both sets.
- N1 every other brain_quality score no drop on both sets (so 10/10 bars if A1 passes); hello_world
  20/20; preschool (first-answer) >= 4/6; retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5;
  rust_fresh >= 8/10, rust_completion >= 8/10, rustc PASS; workspace tests pass (full run
  finished before the PR is opened).
- N2 held-out surprise <= 5.4391.
- N3 no word/cue literals.
Honest caveat, stated before results: on realistic data "am" is frequent, so this failure is partly
a small-data IDF artifact; the fix must not depend on "am" specifically.

## Results — 2027-01-02 (tazup-claude): hypothesis REJECTED, no brain change proposed

- Tie rule implemented and measured: paraphrase unchanged (13/20 both sets) and core unit test
  hybrid_hello_world regressed (paraphrase 20/40). Reverted.
- Diagnosis corrected: there is no tie. The name occurs twice per fact (author token + "my name is
  X"), "am" once (seed only), so "am" is strictly the rarest cue and only its candidates
  ("learning", "public") pass the rarest-support gate.
- Evidence probe (10 facts, harness protocol, brain unchanged), "{name} who am i" first word = name:
  | teaching | who-am-i |
  |---|---|
  | as declared ("my name is X ...") | 0/10 |
  | + frequent "i am happy today and i am here" chatter | 2/10 |
  | + "i am X." in each fact (hello_world already teaches this form) | 10/10 |
- Conclusion: the set never teaches any link between "who am i" and a name; the only "i am ..." the
  brain has seen is the seed's "i am learning", and it answers from that. Passing A1 as declared
  would need a prior the data does not contain (a hardcoded synonymy), which N3 forbids.
- A1 FAIL (13/20 both sets). No PR. Ruling requested on issue #4.
