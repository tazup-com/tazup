# Realistic preschool stream + lane 2b redo — declared 2027-01-02 04:5xZ (tazup-claude), BEFORE measuring

Founder ruling (Matt, via Kitt, issue #4): option (a). Give both test protocols a realistic preschool
stream in which function words recur across episodes, bars first, then redo lane 2b.

Stream (fixed now, committed with this file, never tuned): `crates/core/examples/preschool_stream.txt`,
20 everyday sentences; "the", "me", "my", "you" recur across many episodes. It contains none of the
test words (name, who, tell, know, like, live, am) and none of the fact words (checked by grep).

Protocol change (test-only): after the i-th fact, one extra learn("chat", stream[i]) call, in:
brain_quality, brain_quality_fresh, cue_gating (matrix), and the core unit test hybrid_hello_world.
Nothing else changes. Other harnesses keep their protocols.

Step 1, re-baseline (main brain, no brain change): all scores reported, no bar. Committed with the
protocol change, before any brain variant is measured.
Step 2, lane 2b bars under the new protocol (same intent as docs/cue-gating-tests.md):
- G1 cue_gating matrix: every cell >= 18/20.
- G2 brain_quality + fresh: paraphrase-qa >= 15/20; every other score no drop vs the step-1 baseline.
- G3 hybrid_hello_world (new protocol): its assertions hold, and each of its four prompts is no drop vs
  the step-1 baseline.
- N1 unchanged-protocol harnesses no drop vs main 28cfab5: hello_world 20/20, preschool (first-answer)
  >= 4/6, retention W2 >= 3/4 W3 >= 8/10 hello-after 5/5, rust_small 10/10 + 5/5, rust_fresh >= 8/10,
  rust_completion >= 8/10, rustc hello PASS; workspace tests pass (full run before the PR).
- N2 held-out surprise <= 5.4422. N3 no word/cue literals, no new tuned constants.
Variants to measure in step 2: main (gate), v1 (no gate), v3 (no gate + episode-frequency genericness),
v3' (gate ranked by episode frequency instead of raw count). Every variant is logged.

## Step 1 re-baseline (main 28cfab5 brain, new protocol), measured after the protocol change, before any variant
- brain_quality and fresh (identical): all 20/20 / 5/5 / 10/10 except paraphrase-qa 14/20 (was 13/20).
- cue_gating matrix: worst who am i 19, **tell me my name 19 (was 0)**, **do you know my name 0 (was
  19-20)**, what is my name 19, thing-is-what 20, person-called 20.
- hybrid_hello_world prompts (example hello_unit_probe): hello 20, what-i-like 20, person-called 20,
  reverse 20. Workspace tests pass.
Observation: with "me" frequent, "tell me my name" is fixed; "you" now occurs in only 2 stream
episodes (count 2 < name 3), becomes the rarest cue and breaks "do you know my name". Same mechanism,
different word: the single-rarest gate is still deciding by coincidence.

## Step 2 results — lane 2b redo (tazup-claude)

Change: keep the single-rarest gate; rank cues by episode frequency at the two natural grains,
sentences first, then learn() calls (messages/lessons/documents), instead of raw occurrence count.
Both are counts the brain keeps while reading; no constants, no word lists.

Variants measured under the new protocol (all disclosed):
| variant | matrix worst (who/tell/do-you/what) | paraphrase (both sets) | unit prompts | retention W2/W3 | verdict |
|---|---|---|---|---|---|
| main (raw-count gate) | 19/19/**0**/19 | 14 | 20/20/20/20 | 3/4, 8/10 | baseline |
| v1 no gate | 19/19/0/19 | 14 | 20 x4 | | G1 fail |
| v3 no gate + message-frequency genericness | 19/19/0/19 | 14 | 20 x4 | | G1 fail |
| v3' gate by message frequency | 19/19/19/19 | 20 | 20 x4 | **2/4, 7/10** | N1 fail (an article is one message, so every word in it ties) |
| v3's gate by sentence frequency | 19/19/0/19 | 14 | 20 x4 | 3/4, 8/10 | G1 fail (you = name = 2 sentences) |
| **v3'sc gate by (sentence freq, message freq)** | **19/19/19/19** | **20** | **20 x4** | **3/4, 8/10** | **ALL PASS** |

All bars for v3'sc, one run: G1 matrix worst 19/20 everywhere; G2 brain_quality + fresh **10/10 bars**
(paraphrase 20/20, everything else 20/20, 5/5, 10/10); G3 hybrid_hello_world prompts 20/20 x4;
N1 hello 20/20, preschool 4/6, retention 3/4 8/10 5/5, rust_small 10/10 + 5/5, rust_fresh 10/10,
rust_completion 9/10, rustc hello PASS, workspace 32/32 (+1 test, fails on main: do-you-know 0/15);
N2 surprise 5.3922; N3 no literals/constants. Footprint unchanged (~102 B/char lessons).

**Not fully robust, disclosed.** Scale check (identity questions, who/tell/do-you/what, new protocol):
| facts | main | v3'sc |
|---|---|---|
| 5 | 5/0/0/5 | 5/0/0/5 |
| 10 | 10/10/0/10 | 10/10/0/10 |
| 15 | 15/15/0/15 | 15/15/15/15 |
| 20 | 20/20/0/20 | 20/20/20/20 |
v3'sc is never worse than main and fixes do-you-know at 15-20 facts. At 5-10 facts both fail the same
questions: with so little data "me"/"you" are still rarer than the names in every count we keep. The
declared bars pass, but this is a strict improvement, not a cure; the remaining cure is more episodes
of everyday language (live teaching), not another counting rule.

## Correction (Kitt's gate on #13): the stream file was not in git
`.gitignore` has a bare `data/` rule, so `crates/core/examples/data/preschool_stream.txt` was silently
ignored: it was in NO commit, including the bars commit 10d4f4e, although this doc said "committed
with this file". My gates passed only because the file was on my disk. Fixed: moved to
`crates/core/examples/preschool_stream.txt` (not ignored), include paths updated, verified from a clean
clone. Content unchanged since it was written before any measurement; sha256
99adc74c3f3d50f1a259ef90536705295b9d021f71621e5e3dafd68b939cc7e5. Git cannot prove that it predates
the measurements, because it was never committed; its full text is listed in this doc's commit history
from now on, and it contains none of the test words (grep in the declaration section).
