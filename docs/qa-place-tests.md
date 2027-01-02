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

## Results — 2027-01-02 (tazup-claude)

Change: pattern completion on the slot cue. If the slot word has a learned directional successor
that carries the majority of its successor weight, is not in the prompt, and has successors of its
own, that successor also acts as the slot cue ("where do i live" -> imagined "live in _"). Applied
only when answering a chat turn (generate), never when continuing a prefix (complete).

| bar | tuning | held-out | verdict |
|---|---|---|---|
| Q1 qa-place >= 15/20 | 0 -> 20/20 | 0 -> 20/20 | PASS |
| Q2 place 20/20; paraphrase no drop | 20, 13 | 20, 13 | PASS |
| N1 other brain_quality | identical | identical | PASS |
| N1 hello 20/20, preschool 4/6, retention 3/4 8/10 5/5, rust F 8/10 R 8/10, rustc | identical | | PASS |
| N2 surprise 5.3891 | identical | | PASS |
| N3 literals | clean | | PASS |
| tests | workspace 28/28 (+1) | | PASS |

brain_quality now 9/10 bars on both sets (only paraphrase-qa 13/20 remains).
Scale check (harness protocol): qa-place baseline 0 at N=3,5,10,15,20; patch N/N at every N;
qa-thing N/N unchanged.

Tuning trail (all disclosed): v1 always-complete -> qa-place 20/20 but reverse/qa-thing/
discrimination 19/20, rust fresh 7/10, retention W2 2/4 W3 7/10 (completion through "like" picked
one arbitrary thing). v2 majority rule -> English restored, rust fresh still 7/10 ("fn greet"
skipped "println"). v3 answering-only (this) -> all bars. Held-out sets were run after each step.
