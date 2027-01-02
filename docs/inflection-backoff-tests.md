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
