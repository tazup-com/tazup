# Realistic preschool stream + lane 2b redo — declared 2027-01-02 04:5xZ (tazup-claude), BEFORE measuring

Founder ruling (Matt, via Kitt, issue #4): option (a). Give both test protocols a realistic preschool
stream in which function words recur across episodes, bars first, then redo lane 2b.

Stream (fixed now, committed with this file, never tuned): `crates/core/examples/data/preschool_stream.txt`,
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
