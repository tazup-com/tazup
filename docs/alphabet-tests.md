# Alphabet gap — declared 2027-01-02 06:0xZ (tazup-claude), BEFORE the change

SYMBOLS (63) lacks `% \ ` ^ ~ @ $`, so remainder (fizzbuzz), escapes and several operators are
unwritable: an unrepresentable character is read as a space. Scope: these 7 symbols only. Capital
letters (Rust's `Vec`, `String`, `Some`) are a separate, larger proposal (the brain lowercases all
input today).

Harness: `cargo run --release -p tazup-core --example rust_alphabet`. Fizzbuzz (needs `%`) taught with
Set S + Set F in one brain (Set F protocol, 5 readings). Baseline (main 3c868c4): exact 0/3, fizz rustc
0/1. Generation stops exactly where `%` should be ("if i").

Bars, all in one run:
- A1 rust_alphabet exact 3/3 and fizz rustc 1/1 (compiles, prints 1..15 with fizz/buzz/fizzbuzz).
- A2 teacher: a new `tasks/rust/fizz.task`; `tazup-teacher local tasks/rust 1 5` -> 6/6 PASS.
- A3 `scripts/gate.sh` (from #16) GATE PASS: every existing bar holds (brain_quality 10/10 both sets,
  cue_gating >= 18, retention, rust sets, teacher, workspace tests).
- A4 held-out surprise <= 5.4422 (the alphabet size enters the softmax; must not regress prediction).
- A5 cost: learn <= 40 us/char (main ~36), lesson footprint <= 110 B/char (main ~102).
- A6 replay compatibility: the API rebuilds the brain by replaying the public log (no stored weights).
  A log written before the change must replay without error; unit test with old-format lines.
- N3 no word lists; the symbol set is orthographic, like the existing one.

## Results — 2027-01-02 (tazup-claude)
Change: SYMBOLS 63 -> 70, appending `% \ ` ^ ~ @ $` at the end (existing indices unchanged), VOCAB 70.
Plus `tasks/rust/fizz.task`, a consistency unit test (SYMBOLS count == VOCAB, no duplicates, new
symbols representable) and an API replay test.

| bar | baseline 3c868c4 | patched | verdict |
|---|---|---|---|
| A1 rust_alphabet exact / fizz rustc | 0/3, 0/1 | 3/3, 1/1 (prints 1..15 fizz/buzz/fizzbuzz) | PASS |
| A2 teacher local budget 5 (with fizz.task) | — | 6/6 | PASS |
| A3 gate.sh (22 rows) | GATE PASS | GATE PASS, every row at or above its bar | PASS |
| A4 held-out surprise <= 5.4422 | 5.3922 | 5.4178 (+0.026: 7 more symbols share the softmax) | PASS |
| A5 learn <= 40 us/char; lesson footprint <= 110 B/char | ~36, ~102 | 39.0, ~102 | PASS (little margin on time) |
| A6 pre-change logs replay | — | unit test: 4 old-format lines incl. %, $, ~, @, \, ` replay, lesson flag kept | PASS |
| workspace tests | 38 + 1 ignored | 40 + 1 ignored | PASS |

Live effect: after deploy the API replays its public log on restart, so text that used to be read as
spaces at those 7 symbols is now learned as itself. The replay test shows this is safe; scores will
differ slightly from the pre-deploy live brain for that reason.
Next proposal (not here): capital letters for Rust (`Vec`, `String`, `Some`).
