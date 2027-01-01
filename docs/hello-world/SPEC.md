# Tazup hello-world test — spec (declared before first run, 2026-12-31)

Hello world: teach a fact it cannot guess, ask, get the fact back.
Step 1 (this test): completion. Step 2 (later): question answering.

Protocol:
- 20 invented names (never seen in seed/Hawaii text), each taught once:
  "my name is <name>. " interleaved with filler chat-like sentences.
- Quiz each: generate continuation of "my name is " (12 chars).
  Because all 20 share the same prompt, a pure completion model can
  only return one name — so ALSO quiz with a distinguishing cue:
  teach "i am <name> and i like <thing>. " with unique things, quiz
  "i like <thing> and my name is " -> expect <name>.
- Score: exact name match at start of continuation (case-insensitive).
- Bar to pass step 1: >= 15/20 cued completions correct.
- Baseline subject: current placeholder ContextualCharModel (order-4
  character counter), fresh instance, seed text as in production.
