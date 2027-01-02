# Lesson path test set — declared 2027-01-01 (tazup-claude), BEFORE the patch

Direction (Matt, 2027-01-01): token-gated lesson source so episodic replay reaches
the live model. Reason for the token: "teacher" on /chat is a claimed author name
(TAZUP_TEACHERS match, no proof; empty list = everyone), and lesson text sent twice
becomes recitable verbatim, so name-gated lessons would be a poisoning path.

Design under test:
- POST /lesson {author, text}, header `Authorization: Bearer <TAZUP_LESSON_TOKEN>`.
  Token unset/empty: endpoint disabled (403). Missing/wrong token: 401.
  Accepted: learn("teacher", text); public message (lesson:true) + learning event;
  append to the public log with "lesson":true; replayed as "teacher" on restart.
- POST /complete {prefix}: prefix continuation (model.complete), no learning.
- /chat unchanged.

Bars (api unit tests, `cargo test -p tazup-api`, plus core harnesses):
- L1 no token configured -> 403; missing or wrong token -> 401; in all three cases
  total_chars_learned, events, messages and episodic contexts are unchanged.
- L2 with the token, fn-greet program sent twice via /lesson -> /complete of
  "fn greet() {\n    println!(\"good" returns exactly " morning\");\n}".
- L3 restart: a new State replaying the same log file gives the same L2 completion;
  lesson messages reappear with lesson:true.
- L4 spoof: /chat with author in TAZUP_TEACHERS sending the same program 5x ->
  0 episodic contexts (chat never becomes recitable).
- L5 publicity: every accepted lesson appears in /messages (lesson:true) and /events.
- N1 every core harness and core unit test identical to 7f93211 (core untouched);
  existing api tests pass.
- N2 token never appears in /messages, /events, the log, or any response body.
