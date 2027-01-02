# Rust completion test set — declared 2027-01-01 (tazup-claude), BEFORE the patch

Harness: `cargo run --release -p tazup-core --example rust_completion`
Teach 5 tiny lowercase Rust programs (hello, let+arith, fn add, for loop,
let string), 5 readings each, each program followed by a blank line,
interleaved with preschool text. Quiz 10 prefixes cut mid-program.

Bars (all in one run):
- R1 exact completion: continuation byte-matches program remainder. Bar >= 8/10.
  Baseline (main @ 25936c5): 0/10.
- R2 rustc: prefix "...hello, world" + generation, compiled by rustc, prints
  exactly "hello, world!\n". Bar PASS. Baseline: FAIL (unterminated string).
- N1 no regression: hello_world 20/20; every brain_quality score >= baseline
  (hello 20, reverse 20, place 0, qa-name 20, qa-thing 20, qa-place 0,
  paraphrase 13, discrimination 20, negative 5, fluency 10);
  preschool >= 4/6; retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5;
  all core unit tests pass.
- N2 surprise: held-out English line after code teaching, bits/char <=
  baseline + 0.05 (baseline 5.3850 in this harness).
- N3 no-hardcoding audit: no word/cue/keyword literals added to core.

A result that passes R1 but fails any N-bar is a FAIL.

## Results — 2027-01-01, word-boundary delegation (tazup-claude)

| bar | baseline | patched | verdict |
|---|---|---|---|
| R1 exact completion >= 8/10 | 0/10 | 3/10 | **FAIL** |
| R2 rustc hello world prints "hello, world!\n" | FAIL | PASS | PASS |
| N1 hello_world 20/20 | 20/20 | 20/20 | PASS |
| N1 brain_quality (no score drops) | 20/20/0/20/20/0/13/20/5/10 | identical | PASS |
| N1 preschool >= 4/6 | 4/6 | 6/6 | PASS |
| N1 retention W2 >= 3/4, W3 >= 8/10, hello-after 5/5 | 3/4, 8/10, 5/5 | 3/4, 8/10, 5/5 | PASS |
| N1 unit tests | 9/9 | 10/10 (+1 new) | PASS |
| N2 surprise <= 5.4350 | 5.3850 | 5.3850 | PASS |
| N3 no word/cue literals added | — | clean | PASS |

Deviations, disclosed:
1. Scoring changed after bars were declared: harnesses tokenized with
   split_whitespace(), so a correct answer with a learned period
   ("fruit.") scored as a miss. Now word tokens = word-char runs. Applied
   to the unpatched brain in its own commit: every baseline score identical.
   Before this fix the patch's raw scores dropped (e.g. preschool 1/6)
   purely from trailing periods; all 41 unit-test misses were of that form.
2. R1 harness calls the new `complete()` (prefix semantics); baseline has
   only `generate()`. Cut "fn main" is ambiguous across 4 of 5 taught
   programs (my harness error, left as declared): R1 max is effectively 9/10.

Attribution (ablations, same harness):
- Char layer alone (binding off): R1 3/10, same misses. After the patch the
  binding layer neither helps nor hurts code; English QA fully held.
- The 7 remaining misses are char-layer context: after a space/newline the
  chain resets (prev_units = None, fixed space code, DECAY 0.5), so
  "\n    " cannot recall which program it is in and falls back to
  "apple is a fruit". That is the next bottleneck.
- Tried and dropped: (a) global confidence arbitration g *= 1 - max p_char
  (all English bars collapsed, e.g. hello 10/20); (b) whitespace-run
  chaining (indentation depth correct, R1 unchanged at 3/10, N2 worsened
  to 5.4762: fails bar, not included).

## Set F — fresh held-out programs, declared 2027-01-01 (tazup-claude), BEFORE mechanism work

Harness: `cargo run --release -p tazup-core --example rust_fresh`. 5 programs never
used in earlier tuning, same teaching protocol. Each cut is asserted to be a prefix
of exactly one taught program (fixes Set R's ambiguous "fn main" cut). Scoring: the
continuation must equal the program remainder exactly (trailing newline trimmed).

Bars (all in one run):
- F1 fresh exact >= 8/10. Baseline (main @ 33c0e4f): 0/10 (measured once to
  validate the harness, before this declaration).
- R1 (Set R) reported, no bar change (3/10 at 33c0e4f).
- R2 rustc hello world still PASS.
- N1/N2/N3 as Set R, against the 33c0e4f baselines: hello 20/20, brain_quality
  20/20/0/20/20/0/13/20/5/10, preschool 6/6, retention W2 3/4 W3 8/10
  hello-after 5/5, unit tests pass, held-out surprise <= 5.4350, no literals.
Tuning happens on Set R only; Set F is run to report, not to tune.

## Results — 2027-01-01, episodic sequence memory (tazup-claude)

Mechanism: hashed exact contexts of length 4/6/8/12/16/24 -> next-symbol counts,
learned online in char_step. Longest seen context gives distribution d and trust
t = (n_top - 1)/(n_total + 1) x L/24: only repeated, deterministic, long episodes
count; a once-seen context has t = 0. Sequence side p_char = (1-t) p_layer + t d;
binding gate g *= (1 - t), so binding still picks which word except during
long exact replay. No word lists; everything is counts and lengths.

| bar | baseline 33c0e4f | patched | verdict |
|---|---|---|---|
| F1 fresh exact >= 8/10 | 0/10 | 8/10 | PASS |
| R1 Set R (reported; tuned on) | 3/10 | 8/10 | (PASS vs old bar) |
| R2 rustc hello world | PASS | PASS | PASS |
| N1 hello_world | 20/20 | 20/20 | PASS |
| N1 brain_quality (no drops) | 20/20/0/20/20/0/13/20/5/10 | identical | PASS |
| N1 preschool >= 6/6 | 6/6 | 5/6 | **FAIL** |
| N1 retention W2 3/4, W3 8/10, hello-after 5/5 | | identical | PASS |
| N1 unit tests | 10/10 | 11/11 (+1) | PASS |
| N2 surprise <= 5.4350 | 5.3850 | 5.3891 | PASS |
| N3 no literals | | clean | PASS |

Preschool FAIL, analysed: the lost item is "what does matt like". Both baseline and
patch answer "my name." first; baseline scored only because contains-scoring found
"halo" later in its ramble. Scored on first two words, baseline = patch = 4/6. The
patch's ramble now recites the 30x-repeated dirty chatter: repeated text becomes
recitable. That is the real side effect and bears on "dirty history remains".

Tuning trail on Set R (all disclosed): trust n_top/(n+1) recited one-shot facts
(qa-name 0/20); (n_top-1)/(n+1) still overrode binding (qa-name 1/20); moving replay
inside the sequence side restored QA but code fell to 5/10; length-scaled deference
gave 8/10 but paraphrase 4/20; single length-scaled trust for both -> this result.
Set F was run after each step for reporting (disclosed: seen, not tuned on).

Cost: ~2.1 new contexts/char on varied text (~150 B/char), learn ~25 us/char.
Fine at preschool scale; ~1.5 GB per 10M chars of chat. Follow-up: a first-sighting
filter, since once-seen contexts carry zero trust anyway.
Remaining Set F misses: "let y" (single-letter word after a shared 16-char context)
and "fn square" (9-char prompt, only shared short contexts).

## Results — 2027-01-01, lesson-only episodic trust + first-sighting filter (HOLD follow-up)

Kitt ruling + Matt approval: HOLD; mechanism accepted. Changes:
1. Preschool scored first-answer (own commit 589630a): expected word must be in the
   reply's first clause. Re-measured: main 33c0e4f 4/6, PR #2 head 4/6. Bar >= 4/6.
2. Episodic memory learns only from configured lesson sources
   (`set_episodic_sources`, default "teacher"). Chat, quizzes, URLs still teach the
   char and binding layers; they can no longer become recitable.
3. First-sighting filter: fixed 4 MiB bitset over hashed (context, next); an entry
   is created on the second sighting at count 2 (no counts lost; false positive =
   one early entry at trust <= 1/3). Allocated on first lesson only.
4. Memory and filter shared copy-on-write (Arc), so generate()'s clone no longer
   copies them.

| bar | baseline | patched | verdict |
|---|---|---|---|
| F1 fresh exact >= 8/10 | 0/10 | 8/10 | PASS |
| R1 Set R | 3/10 | 8/10 | (reported) |
| R2 rustc hello world | PASS | PASS | PASS |
| hello_world | 20/20 | 20/20 | PASS |
| brain_quality, no drops | 20/20/0/20/20/0/13/20/5/10 | identical | PASS |
| preschool (first-answer) >= 4/6 | 4/6 | 4/6, replies byte-identical to baseline | PASS |
| retention W2 3/4, W3 8/10, hello-after 5/5 | | identical | PASS |
| unit tests | | 11/11 (chat-not-recitable asserted) | PASS |
| surprise <= 5.4350 | 5.3850 | 5.3891 | PASS |
| no literals | | clean (one default source label, configurable) | PASS |

Footprint (`cargo run --release -p tazup-core --example footprint`, 82k-char varied text):
chat x2: 0 contexts, 0 B. Lesson x1: 0.33 ctx/char (~21 B/char). Lesson x2: 1.09 ctx/char
(~70 B/char), vs 2.13 ctx/char (~136 B/char) before. Plus 4 MiB fixed filter once any
lesson is learned. Learn ~25 us/char; generate ~7 ms/reply.
Filter saturation: 6 inserts/char -> false positives rise past ~5M lesson chars; at
that scale resize or age the filter (not needed in preschool).

Live impact, for Matt: the API learns under "chat"/"chat-replay"/"url:", so live chat
gets no replay until a lesson path (source "teacher") exists, e.g. the code curriculum.
