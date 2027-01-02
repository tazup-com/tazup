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
