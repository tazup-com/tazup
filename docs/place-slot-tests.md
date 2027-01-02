# Place / paraphrase test set — declared 2027-01-01 (tazup-claude), BEFORE the patch

Diagnosis (brain_quality, main @ bc06cff), measured before declaring:
- place 0/20: answers name the thing first ("sundials bergen"). The slot-selecting word
  right before the gap ("in" after "live") is dropped: cue selection keeps the 4 rarest
  prompt words and "in" is frequent.
- paraphrase "who am i": "am" (seed-only, count 1) ties the name as rarest cue and
  retrieves "learning public".
Hypothesis: the word immediately before the gap is a structural slot cue (position, not
vocabulary) and must always be consulted through its directional (d=1) association.

Harnesses: brain_quality (tuning set) and brain_quality_fresh (held-out: 20 new facts,
same protocol; reported, not tuned on). Bars, all in one run:
- P1 place >= 15/20 on BOTH sets. Baseline: 0/20 tuning, fresh as printed below.
- P2 qa-place, paraphrase-qa: reported; must not drop on either set (bars 15 stay).
- N1 every other brain_quality score no drop on both sets; hello_world 20/20;
  preschool (first-answer) >= 4/6; retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5;
  rust_fresh >= 8/10, rust_completion >= 8/10, rustc PASS; workspace tests pass.
- N2 held-out surprise <= 5.4391 (bc06cff 5.3891 + 0.05).
- N3 no word/cue literals.
fresh baseline (bc06cff): hello:20/20 reverse:20/20 place:0/20 qa-name:20/20 qa-thing:20/20 qa-place:0/20 paraphrase-qa:13/20 discrimination:20/20 negative:5/5 fluency:10/10 
