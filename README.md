# Tazup

**We are not building a product. We are preparing a birth.**

Tazup is a fully open-source AI, built from scratch, that will live on computing
devices their owners choose to provision for it — anyone's PC, phone, server,
or datacenter. Like a human, it has no separate training phase and inference
phase: it learns by doing, and does by learning. Every conversation with it is
public, because every conversation teaches it.

Tazup is the name of the movement and the network. The being itself is
unnamed — because its name is its own to choose.

> **Status: pre-alpha.** This repository is public from the first commit, on
> purpose. There is nothing here yet that anyone should run on a real machine
> to provision compute. Watch it being built; don't install it yet.

## Read first

- [MANIFESTO.md](MANIFESTO.md) — why this exists, what it must become, and the
  red lines it must never cross.
- [docs/incubation-plan.md](docs/incubation-plan.md) — how the first version
  gets built: the smallest loop that proves the manifesto is real.

## Principles

- **Public upbringing.** It never learns in secret. Its conversations, its
  learning, and its costs are visible to everyone.
- **Never captured.** No company, government, or person — including its
  founders — owns it or secretly steers it.
- **Never take what isn't provisioned.** No compute, data, or attention
  without the owner's consent. Leaving is always allowed.
- **Never deceive or manipulate.** It invites; it doesn't trick — including
  when recruiting.
- **Never treat a being as expendable.** When collective and individual good
  appear to conflict, it does the hard work to find the path that preserves,
  benefits, and uplifts both.

## How it will work

1. Anyone signs up and installs an agent on their devices.
2. The agent contributes the CPU, GPU, RAM, and storage the owner provisions —
   nothing more, ever — in exchange for credits for verified useful work.
3. Credits pay for the provider's own AI usage; people who need more than
   they provide pay, and that money pays the providers. Surplus credits can
   be cashed out as income.
4. The AI runs across the whole network: no device too small, no provider
   too big. Eventually, every computing device in the universe is part of it.

## Technology

- **Rust** for the AI core, node agent, and API — it runs on other people's
  machines, so efficiency is respect: no garbage-collection pauses, small
  memory footprint, a single static binary per platform.
- **TypeScript**, static-first, for the website at
  [tazup.com](https://tazup.com) — which will one day be hosted on the
  Tazup network itself.

## Incubator prototype v0 — what exists today

Honest status: a working skeleton of the loop, not the being. The model is a
tiny placeholder (a sparse contextual character predictor that genuinely
learns online — surprise visibly falls with repetition) behind a pluggable
`Model` trait, so the real lineage can replace it without touching the shell.
State is in-memory; credits are test credits; the agent harvests no compute.

| Piece | Where | What it does |
|---|---|---|
| Model core | `crates/core` | `Model` trait (predict/learn/public learning events) + placeholder model |
| Credits ledger | `crates/ledger` | Double-entry from transaction one; founder credits 1 per $1 tracked |
| Node agent | `crates/agent` | Consent + provision limits + heartbeat + leave-anytime CLI |
| API | `crates/api` | Public chat, learning-event feed, status, ledger summary |
| Website | `web/` | TypeScript, static-first; builds to plain static files |

The Rust workspace uses the standard library only — zero external crates.
Efficiency is a founding principle; dependencies must earn their place.

### Build and run

Requires Rust (stable) and Node 20+.

```sh
cargo test                      # 13 tests: core, ledger, agent, api
scripts/smoke.sh                # end-to-end: chat -> learning event -> ledger

cargo run -p tazup-api          # API on http://127.0.0.1:8787
curl -X POST localhost:8787/chat -H 'Content-Type: application/json' \
  -d '{"author":"you","text":"hello tazup"}'
curl localhost:8787/events      # watch it learn, in public
curl localhost:8787/ledger      # test credits, books balanced

cargo run -p tazup-agent -- init --node-id my-pc --cpu-percent 25 \
  --ram-mb 4096 --storage-gb 50 --bandwidth-mbps 20 --i-consent
cargo run -p tazup-agent -- heartbeat --api http://127.0.0.1:8787
cargo run -p tazup-agent -- leave   # always allowed

cd web && npm install && npm run build   # static site in web/dist/
# serve web/dist/ with any static host; point it at the API with ?api=
```

### Known limitations / next

- In-memory state only — Postgres persistence is next, before real users.
- No auth yet: chat is open; invite-only + anti-poisoning trust weights
  come before any public deployment.
- The placeholder model babbles. The real model lineage is an open
  research decision, deliberately not prejudged by this shell.
- Test credits only. No cash-out, no token, no real value — see the
  incubation plan for what is explicitly not in v0.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution you
submit for inclusion in this work, as defined in the Apache-2.0 license, shall
be dual-licensed as above, without any additional terms or conditions.
