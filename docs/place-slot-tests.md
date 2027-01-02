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

## Results — 2027-01-01, slot cue (tazup-claude)

Change: the content word immediately before the gap is always added to the cue set
(if it has directional associations), alongside the 4 rarest cues. Same weighting as
every other cue. No constants, no word lists.

| bar | tuning set | held-out set | verdict |
|---|---|---|---|
| P1 place >= 15/20 | 0 -> 20/20 | 0 -> 20/20 | PASS |
| P2 qa-place (reported, no drop) | 0 -> 0 | 0 -> 0 | PASS (no drop; still fails its bar) |
| P2 paraphrase-qa (no drop) | 13 -> 13 | 13 -> 13 | PASS (no drop; still fails its bar) |
| N1 other brain_quality scores | identical | identical | PASS |
| N1 hello 20/20, preschool 4/6, retention 3/4 8/10 5/5, rust F/R 8/10, rustc | identical | | PASS |
| N2 surprise <= 5.4391 | 5.3891 | | PASS |
| N3 literals | clean | | PASS |
| unit tests | workspace 27/27 (+1 slot_cue_selects_the_role, 10 facts) | | PASS |

Scale check (harness protocol, place correct / N): baseline 0 at every N;
patch 2/3, 4/5, 10/10, 15/15, 19/20. Thing recall unchanged (N/N).

Fragility, disclosed: place-over-thing margins are thin (e.g. 8.47 vs 8.29). With a
short seed (42 chars instead of 180), the generic word "my" wins outright, because a
prompt's first word sits in author position and escapes the echo penalty (pre-existing
quirk, not addressed here). The slot cue still ranks place above thing in all 4
seed/dense variants tested.

Dropped variant: giving the slot cue's directional term the rarest cue's IDF (role
evidence not down-weighted by frequency) widened margins and fixed the short-seed case,
but dropped paraphrase 13 -> 12 and retention W2 3 -> 2/4, W3 8 -> 7/10: fails N1.

qa-place stays 0/20: in "where do i live" the slot word is "live", whose directional
neighbour is "in", not the place (distance 2). Next candidate mechanism, separate PR.
