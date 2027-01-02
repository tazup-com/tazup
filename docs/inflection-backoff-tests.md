# Preschool 4/6: inflection back-off. Bars declared 2027-01-02 (tazup-claude), BEFORE any brain change

Queue #4 (Kitt, 07:35 HST refill) item 2: "Preschool 4/6 mechanism bars-first".

## Diagnosis (main f7d1f92, no change)
`preschool` misses 2/6:
- "where does matt live" gives "likes halo".
- "what does matt like" gives "my name".
The lesson says "matt **lives** in hawaii. matt **likes** halo"; the questions say "live" and
"like". The brain has never seen "live" or "like" as whole words, and the cue code only uses
prompt words it has seen (`self.assoc.contains_key(cue)`). So the verb carries no signal, and the
remaining cue "matt" is dominated by 30 repetitions of dirty chatter ("matt what is my name"). The
missing piece is not a counting rule: a word form the brain has never heard contributes nothing,
while a child would hear "live" in "lives".

## Proposed mechanism (named before measuring)
While answering, a prompt word that the brain has never seen as a whole word backs off to the
seen word it is the shortest proper prefix of ("live" to "lives"; ties by lexical order, for
determinism). That word stands in as the cue and as the slot cue. Seen words are never replaced.
Nothing is listed: no suffixes, no word lists, no new constants. Prefix completion of the word
form is what the character layer already does, and here it is applied to cues.

## Held-out harness (written now, with these bars)
`crates/core/examples/inflection_heldout.rs` uses the same protocol as preschool with different
people, verbs and answers: "sara plays chess / reads books", "tom drinks tea / visits paris". It has
dirty history that mentions sara and tom, and questions in the base form.
**Main baseline, measured before any change: 0/4.**

## Bars
- I1: preschool (first-answer) >= 6/6. Main: 4/6.
- I2: held-out inflection >= 3/4. Main: 0/4.
- I3: every other gate row passes, and no measured score drops against main f7d1f92:
  - brain_quality 10/10 bars (+fresh, +capitalised)
  - hello 20/20
  - cue_gating worst >= 19
  - retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5
  - rust_completion 9/10, rust_fresh 10/10, rust_small 10/10 + 5/5, capitals 10/10 + 5/5, alphabet
  - teacher budget 3 6/6, held-out 5/5
  - rustc hello PASS
  - held-out surprise <= 5.4213 + 0.005
- I4: the mechanism applies only to prompt words never seen as whole words, and only while
  answering. A unit test must fail on main and pass with the change.
- I5: scores.json is regenerated with `gate.sh --write-scores`, and the gate passes 3/3 on a clean clone.

## Variant log (all measured on this branch, disclosed)
| variant | preschool | held-out A | brain_quality | cue_gating do-you-know | verdict |
|---|---|---|---|---|---|
| main | 4/6 | 0/4 | 10/10 | 19 | baseline |
| v1: back-off (shortest extension) | 5/6 | 4/4 | | | I1 fail: "where does matt live" gives "in" (the imagined successor of "lives" fills the gap) |
| v2: v1 + the imagined successor is not a candidate for the gap | **6/6** | **4/4** | **7/10** (paraphrase 14/20) | **0** | I3 fail |
| v3: v2 + the ending must be attested by another seen word pair | 6/6 | **0/4** | 10/10 | 19 | I2 fail: that vocabulary never shows "s" as an ending |

v2's regressions have a single cause, found with a trace: **"do" backs off to "dog"** (608 times in
brain_quality, 780 in cue_gating, always with "do" mid-question). Every other back-off in all four
harnesses is a true inflection: mountain to mountains, river to rivers, live to lives, like to likes,
play to plays, read to reads, drink to drinks, visit to visits.

**Held-out A is no longer clean**: I used its result (v3 0/4) to choose the next variant. So before
measuring v4 I wrote **held-out B** (`inflection_heldout_b.rs`): same protocol, new people, verbs and
answers (lena paints birds / sings songs; omar bakes bread / climbs hills).
**Main baseline on B: 0/4**, measured with the brain change stashed.

- Bar I2b: held-out B >= 3/4, measured once, on the finally proposed variant only.

v4 (next, named before measuring): v2, but the back-off applies only to the slot word (the prompt
word right before the gap), the same position rule the slot cue already uses. No constants.
