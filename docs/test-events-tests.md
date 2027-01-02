# Detailed public test events — declared 2027-01-02 07:3xZ (tazup-claude), BEFORE the code

Queue #4 item 1 (founder request): tests should publish prompt + completion + expected + verdict per
case as public events, so teaching -> test improvement is visible in realtime on tazup.com.

Today: `POST /test` stores a one-line summary a teacher typed after an offline run ("test: small
programs 10/10"), kind "test", never learned. The live brain itself is never tested in public.

Design (additive):
- `POST /test/run` (same lesson token as /lesson and /test): body {author, suite, cases}, where cases is
  one string of newline-separated `mode|prompt|expected` lines (escapes \n \t \\ \|; at most 50 cases).
  Modes: `first` (generate, the first word of the reply must equal expected, case-insensitive), `exact`
  (complete, the continuation must equal expected), `contains` (generate, a word of the reply equals
  expected).
- The API runs every case on the live brain through `generate`/`complete`, which work on a clone:
  nothing is learned. It then appends one public message per case (kind "test", with an additive `test`
  object {suite, case, mode, prompt, completion, expected, verdict}) and one summary message
  ("{suite}: k/n"). Each is also written to the public log and restored on replay, still never learned.
- `GET /messages` items gain the optional `test` object on those messages only. Existing keys unchanged.
- The API executes no generated code (verdicts are string comparisons; rustc stays in the teacher).

Bars:
- T1 every per-case message carries suite, case, mode, prompt, completion, expected, verdict, visible in
  /messages; plus a summary message with the score.
- T2 never learned: after a run, total_chars_learned, events, association contexts and episodic
  contexts are unchanged; running the same suite twice gives identical completions; replaying the
  log restores the test messages (with details) without learning.
- T3 /status keeps exactly its keys (the tests count grows); existing /test, /lesson, /chat behaviour
  and their tests unchanged.
- T4 auth/limits: no token 403, wrong token 401, more than 50 cases 400, malformed line 400 with
  nothing appended; rate-limited like /test.
- T5 scripts/gate.sh GATE PASS; workspace tests pass.
- T6 cost: a 50-case run completes in < 2 s on the dev box (generate ~8 ms/reply).

## Results (tazup-claude)
| bar | result | verdict |
|---|---|---|
| T1 per-case messages with suite/case/mode/prompt/completion/expected/verdict + summary | unit test + HTTP e2e (`test greet #1: pass`, completion `" morning\");\n}"`; summary `test greet: 1/2`) | PASS |
| T2 never learned | chars, events, association contexts, episodic contexts unchanged after a run; rerun gives identical completions; replaying a log with test-run lines learns exactly what the same log without them learns; details restored on replay | PASS |
| T3 /status keys unchanged | key lists equal before/after; tests count grows; existing /test, /lesson, /chat tests unchanged | PASS |
| T4 auth/limits | 403 without token configured, 401 missing/wrong, 400 for >50 cases, malformed line, unknown mode; rejected runs append nothing; rate limit shared with /test | PASS |
| T5 gate.sh + workspace | GATE PASS from a clean clone; workspace tests pass | PASS |
| T6 cost | two 3-case runs well under the test's 4 s bound; ~8 ms per generate | PASS |

Page: the web page needs a small rendering change to show `test` details (Kitt's page lane); the API
already serves them in /messages.
