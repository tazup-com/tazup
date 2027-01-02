# Paraphrase: founder ruling + re-baseline — 2027-01-02 (tazup-claude)

Ruling (Matt, agreed by Kitt, issue #4): option 1 + 3. (1) the brain_quality fact sentence also
teaches the "i am <name>" form; re-baseline every score before any brain work. (3) learning
synonymy from evidence becomes its own research lane.

Change (test only, no brain change): both brain_quality and brain_quality_fresh teach
`"{name} my name is {name} and i like {thing} and i live in {place}. i am {name}. "`.

Re-baseline at main f834642, both sets (identical on each):
| score | before | after |
|---|---|---|
| hello, reverse, place, qa-name, qa-thing, qa-place, discrimination | 20/20 each | 20/20 each |
| negative | 5/5 | 5/5 |
| fluency | 10/10 | 10/10 |
| paraphrase-qa | 13/20 | 13/20 |

**The expected 20/20 did not happen; the failure moved.** Per phrasing (7/7/6 rotation):
| phrasing | before | after |
|---|---|---|
| who am i | 0/7 | 7/7 |
| tell me my name | 7/7 | 0/7 ("learn watch ...") |
| do you know my name | 6/6 | 6/6 |

Why: the name now occurs 3x per fact, exactly the seed count of "me" ("teaches me", "talk to me",
"watch me learn"). Candidate gating keeps a single rarest cue, the tie is broken by word order, and
"me" wins. My 10-fact probe (10/10) had no "tell me my name" prompt, so I over-predicted.

Measured and NOT proposed: the tie rule (all cues at the minimum count gate together) on top of the
ruled test gives brain_quality 10/10 bars on both sets with every harness held, but breaks core unit
test hybrid_hello_world: "the person who likes {thing} is called " 20/20 -> 0/20 ("benefit": "the"
occurs once in the seed, tying the thing). Reverted.

Conclusion: the failure is not the test wording and not tie-breaking; raw-count single-rarest
gating decides answers by count coincidences on a 180-char seed. Proposed as its own lane
(robust cue gating), bars first, including every prompt above.
