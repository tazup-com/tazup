# Hello world in Rust — education plan (founder 2027-01-01)

Goal M-1: Tazup writes a Rust hello-world that compiles and
prints, verified by rustc, learning from compile errors.
Before Ramsey: it starts building itself.

Blocker: alphabet is 27 symbols (space + a-z). Rust punctuation,
digits, capitals are unrepresentable.

Sequence, each step test-gated before live:
1. Preschool language mechanism (live quiz currently 0/5;
   harness 7/10 bars). Architecture work, not constants.
2. Symbol expansion experiment offline: extend VOCAB with
   punctuation/digits, measure held-out surprise + harness
   regression. No live swap without bars passing.
3. Code curriculum: tiny programs as reading, completion
   quizzes, compile-feedback correction loop (machine teacher).
4. Verified-task loop: attempt -> rustc -> error correction ->
   retry, all public in log.
5. Small programs (fizzbuzz etc.), search programs, Ramsey.

$300 OCI trial credits reserved for brain quality (founder):
temporary compute burst for mechanism/search sweeps before
~2027-01-09 expiry, teardown verified by Jan 8, production
stays Always Free.
