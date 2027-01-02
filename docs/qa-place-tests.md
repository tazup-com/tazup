# QA-place test set — declared 2027-01-02 02:5xZ (tazup-claude), BEFORE the patch (queue #4 item 1b)

Diagnosis (main @ cecaf26): "{name} where do i live" -> "sundials bergen": thing first, then place.
The slot word is "live"; its learned directional successor is "in", and "in"'s successor is the
place. The slot cue (PR #5) consults "live", which points at "in", not at the place.
Hypothesis: pattern completion. When the slot word has a learned directional successor that is
not itself in the prompt, the strongest such successor also acts as the slot cue (the brain
imagines "live in _"). Position + learned sequence, no word lists.

Harnesses: brain_quality (tuning), brain_quality_fresh (held-out, reported, not tuned on).
Bars, all in one run:
- Q1 qa-place >= 15/20 on BOTH sets (founder bar, first-word scoring unchanged). Baseline 0/20, 0/20.
- Q2 place stays 20/20 on both; paraphrase-qa no drop (13/20 both).
- N1 every other brain_quality score no drop on both sets; hello_world 20/20; preschool
  (first-answer) >= 4/6; retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5; rust_fresh >= 8/10,
  rust_completion >= 8/10, rustc PASS; workspace tests pass.
- N2 held-out surprise <= 5.4391.
- N3 no word/cue literals.
