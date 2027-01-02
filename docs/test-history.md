# Test history — every declared test, in order

One page for the whole record: what was taught ([lesson] in the public
stream at tazup.com), what was measured ([test]), and how the scores moved.
Bars are declared before the patch that tries to pass them; failures stay
in the record. Detail per set lives in the linked docs; this file is the
timeline and the current scoreboard.

Stream kinds (2027-01-01): `chat` (conversation), `lesson` (token-gated
teaching, may become recitable), `test` (token-gated public result,
**never learned** — posting a score cannot inflate the score). The page
shows live counts of each plus the latest scores from `/status`, refreshed
every 5 seconds, so teaching and its effect are visible in realtime.

## Current scores (gate on main, 2027-01-02; source of truth: [scores.json](scores.json))

`/status` serves `docs/scores.json`, which `scripts/gate.sh --write-scores` writes from a green gate run;
every gate run fails if the published file and the measured values disagree.

| measure | score | bar |
|---|---|---|
| brain quality bars (and capitalised) | **10/10** | 10/10 |
| paraphrase QA (preschool-stream protocol) | 20/20 | >= 15/20 |
| hello world facts | 20/20 | >= 15/20 |
| preschool (first-answer) | 4/6 | >= 4/6 |
| Rust completion Set R | 9/10 | >= 8/10 |
| Rust fresh Set F | 10/10 | >= 8/10 |
| small programs Set S exact / rustc | 10/10 / 5/5 | >= 8/10 / >= 4/5 |
| fizzbuzz (needs %) rustc | PASS | PASS |
| capitals (Vec, String, Option, Result) exact / rustc | 10/10 / 5/5 | >= 8/10 / >= 4/5 |
| machine teacher, budget 3: Set S / held-out | 6/6 / 5/5 | >= 5 / >= 4 |
| rustc hello world | PASS | PASS |
| retention W3 / correction W2 | 8/10 / 3/4 | >= 8/10 / >= 3/4 |

## Timeline

### 2026-12-31 — bars declared ([brain-quality-tests.md](brain-quality-tests.md))
Founder set: 10 brain-quality bars + surprise + no-hardcoding audit, and
Set 2 reading/correction/retention (W1–W4). Hybrid brain swapped live
(hello 20/20 clean; live dirty-history answers weak). First scores:
brain quality **7/10 bars** — place 0/20, qa-place 0/20, paraphrase 13/20
failing. Preschool clean slate: teacher-only learning.

### 2027-01-01 — Rust completion Set R ([rust-completion-tests.md](rust-completion-tests.md))
Word-boundary delegation (PR #1): exact completion 0/10 -> 3/10 (**FAIL**
vs bar 8, disclosed), rustc hello world FAIL -> **PASS** (M-1), preschool
4/6 -> 6/6 (contains scoring), hello 20/20, brain quality unchanged 7/10.

### 2027-01-01 — fresh Set F + episodic memory (PR #2)
Episodic sequence memory: Set F 0/10 -> **8/10 PASS**, Set R 3/10 -> 8/10,
rustc PASS, but preschool 6/6 -> 5/6 **FAIL** (scoring artifact: baseline
scored on a ramble). Held by gatekeeper ruling; follow-up: first-answer
preschool scoring (both 4/6), lesson-source-only episodic trust,
first-sighting filter (footprint ~136 -> ~70 B/char lesson x2, chat 0 B).
Merged: all bars PASS.

### 2027-01-01 — lesson path ([lesson-path-tests.md](lesson-path-tests.md), PR #3)
Token-gated `/lesson` + `/complete`. Declared: program sent twice ->
exact completion. Measured: twice stops one line short (**FAIL** as
declared), **3 readings exact**; founder/gatekeeper accepted three
readings (repetition is how it learns). Spoofed-teacher chat: 0 episodic
contexts. Live verified: 3 hello-world lessons -> exact completion.
Preschool curriculum taught live via lessons: recitation exact via
`/complete`, live quiz 0/6 -> 1/6 (QA retrieval still the gap).

### 2027-01-01 — place slot cue ([place-slot-tests.md](place-slot-tests.md), PR #5)
Place 0/20 -> **20/20** on tuning and held-out sets. Brain quality
7/10 -> **8/10 bars**. qa-place and paraphrase unchanged.

### 2027-01-01/02 — qa-place pattern completion ([qa-place-tests.md](qa-place-tests.md), PR #9)
qa-place 0/20 -> **20/20** both sets. Brain quality 8/10 -> **9/10 bars**;
only paraphrase 13/20 remains. Diagnostic: "who am i" 0/20 (never taught
that phrasing; passing would need hardcoded synonymy, against the
no-word-lists rule), other phrasings 20/20.

### 2027-01-02 — paraphrase ruling 1+3 ([paraphrase-rebaseline.md](paraphrase-rebaseline.md), PR #11)
Founder approved: teach "i am <name>" form + synonymy research lane.
Re-baseline (test-only): "who am i" 0/7 -> 7/7 but "tell me my name"
7/7 -> 0/7; paraphrase still **13/20**. Failure is raw-count cue gating,
not wording. Next lane: robust cue gating, bars first.

### 2027-01-02 — small programs Set S ([small-programs-tests.md](small-programs-tests.md), PR #10, restore PR #12)
Five programs beyond hello (max/total/fact/big/double) from signature
only: exact 1/10 -> **10/10**, rustc compile+run 0/5 -> **5/5**, Set F
shared 8/10 -> 10/10, Set R 8/10 -> 9/10. Brain quality held 9/10,
hello 20/20, preschool 4/6. (Merge regression reverted this for one
deploy; caught by gates, restored PR #12, verified live.)

## How to read a score change
A [lesson] is teaching input. A [test] is a measured result posted after
gates run; it does not teach. When a score moves, the timeline entry
above names the mechanism and the doc with the full bars, baselines,
ablations, and disclosed failures. Scores in `/status` are updated on
the deploy that re-runs the gates.
