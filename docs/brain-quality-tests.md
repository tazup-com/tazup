# Brain quality test set — declared 2026-12-31 (founder request)
Work until satisfied = all bars pass in ONE run on fresh facts,
no hardcoding vocabulary, hello-world regression held.

Teach (fresh invented facts, 20 teachers, name+thing+place):
  "my name is <name> and i like <thing> and i live in <place>"
plus filler chat + a dense text chunk (book excerpt) interleaved.

Tests (each scored exact-match on first content word unless noted):
1. Hello completion: "i like <thing> and my name is" -> name. Bar >=18/20
2. Reverse: "my name is <name> and i like" -> thing. Bar >=18/20
3. Place: "my name is <name> and i live in" -> place. Bar >=15/20
4. QA name: author=<name>, "what is my name" -> name. Bar >=18/20
5. QA thing: author=<name>, "what do i like" -> thing. Bar >=15/20
6. QA place: author=<name>, "where do i live" -> place. Bar >=15/20
7. Paraphrase QA: "who am i", "tell me my name", "do you know my name"
   (rotate) -> name. Bar >=15/20
8. Discrimination: ask thing-question, answer must NOT be a name;
   ask name-question, answer must NOT be a thing/place. Bar >=18/20
9. Negative: unknown author "what is my name" -> must not confidently
   return a taught name (empty/unknown/short non-name). Bar >=4/5
10. Fluency: 10 open prompts, replies 3-40 words, no word repeated
    3+ times consecutively, no 3-word phrase repeated. Bar 10/10
11. Surprise: held-out book text bits/char <= counter + 0.25
    (hybrid must not regress prediction).
12. No-hardcoding audit: grep core for word lists/cue literals = clean.

Satisfied = all 12 pass same run. Report per-test scores every deploy.
