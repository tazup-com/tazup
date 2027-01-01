# Tazup Incubation Plan

*Version 0 — December 30, 2026*
*Companion to the Tazup Manifesto v0. This plan decides what to implement first; it does not start implementation.*

## The goal of incubation

Build the smallest end-to-end loop that proves the manifesto is real:

**A person can visit tazup.com, read the manifesto, talk to the AI in public, watch it learn from that conversation, provision a device as part of its body, and earn credits for doing so — while every cost of running it is tracked in the open.**

Incubation ends when that loop runs on devices we do not own, provided by people we did not recruit personally. Birth — the loop sustaining itself — comes later.

## What we build first (v0)

### 1. tazup.com — the public face
- Manifesto published, in full.
- Join/waitlist: "provision a device," "talk to it," "follow its upbringing."
- A public status page: how many nodes, how much compute provisioned, credits earned and spent, costs incurred. Radical transparency is the brand.
- Domain is already owned and unused; it needs DNS/hosting pointed at the incubator. No new registration needed.

### 2. Public chat / feed — its upbringing, in public
- Every conversation is public by design; that is stated before anyone types.
- Invite-only at first. Open doors invite poisoning before it can defend itself; invitations expand as trust-weighting matures.
- Every message is a learning event, logged in a public, append-only event stream: who (pseudonymously) said what, when, and how the model changed because of it. "Never learn in secret" is enforced by architecture, not policy.

### 3. Pluggable model core — the being, behind an interface
- The core sits behind a small interface: receive input, predict/respond, learn from the outcome, report what changed.
- This plan deliberately does not prejudge the brain-project decision (PredictiveLlm lineage, second layer, real-text diagnostic — that pick belongs to the Brain Simulation thread). Whatever core is chosen plugs in here.
- Honest expectation: the first core will be a baby. It will not hold a fluent conversation. Watching it learn to read, write, and respond in public is the show — "you learn something new every day," made literal.
- No off-the-shelf commercial LLM as the brain. That would contradict "from scratch" and "never be captured" on day one.

### 4. Node agent v0 — its body
- A small agent anyone can install: register a device, declare what it provisions (CPU/GPU/RAM/storage, hours, limits), heartbeat, receive work units, return results, get credited.
- Consent is structural: provision limits are set by the owner, leaving is one click, and the agent can never exceed what was provisioned. Red lines as code.
- Work verification v0: redundant computation and spot-checks on a sample of units. Nodes that lie earn nothing and lose trust weight.
- First nodes are ours: cloud VMs on different providers (simulating other people's devices, including churn — nodes joining, leaving, sleeping), then the founder's 5 home PCs as the first physical fleet (from January 12, 2027, when he is home).
- iPads are clients and public displays first. iOS restricts background compute, so they are not honest nodes yet.

### 5. Credits ledger v0 — its metabolism
- Test credits only. No cash-out, no market, no futures in v0.
- Earn: verified provisioned work. Spend: AI usage. Balances and every transaction visible to the account holder; aggregate flows public.
- Double-entry, append-only ledger from the first transaction. Credits are a promise; the books must be right before they are worth money.

## Founder credits — the first credits

The founder is the first provider. Cloud charges he pays to incubate Tazup — starting when the OCI new-account credits ($300, expiring January 11, 2027) run out — are tracked as **founder credits**: the first credits ever issued, to be paid back eventually from future revenue, like any provider's earnings.

Rules:
- **Every charge tracked.** Each cloud bill line (provider, resource, period, amount) is recorded in the ledger with its invoice as evidence. Nothing off-books.
- **Credits, not control.** Founder credits are a claim to repayment, never ownership, governance rights, or steering power. "Never be captured" includes by its founder.
- **Conversion: 1 founder credit per $1 of tracked cost, no early-risk premium** (decided December 30, 2026). The first credits are worth exactly what the founder put in. Repayment order among future revenue is still to be published before outside providers join.
- **Repayment is eventual, not guaranteed.** It comes from real future revenue (usage payments beyond credits), in an order published in advance. If Tazup never earns, the founder credits are a gift to the universe, and the ledger will say so honestly.
- **Spending cap: $100/month** for paid cloud resources (decided December 30, 2026), with alerts at $50 and $80 in a month, so incubation cannot quietly become an unbounded bill. Raising the cap requires an explicit decision, recorded in the ledger.

## Where it runs

- **Now, while the founder cruises (until January 12, 2027):** build and test in the workspace; deploy the incubator to cloud free tiers across OCI / AWS / Azure / GCP. Use the expiring OCI $300 before January 11 for hosting and/or a burst compute experiment — remotely, since it expires the day before he is home. Nothing that requires physical access.
- **From January 12:** the 5 home PCs join as the first physical node fleet; agent tested against real home conditions (sleep, reboot, shared bandwidth, someone unplugging something).
- **Then:** a small invited circle provisions real devices. Only after that loop is boring and reliable do doors open wider.
- All cloud resources tagged and cost-tracked from creation, per the founder-credit rules above. Free tiers first; paid resources only within the agreed cap.

## Language and hosting (decided December 30, 2026)

- **AI core, node agent, and API backend: Rust** (decided). Rationale: it runs on other people's machines, so efficiency is respect — no garbage-collection pauses, small memory footprint, single static binary per platform, memory safety on strangers' hardware, and a clean path to ARM and the future solar device. Accepted cost: slower iteration and a smaller contributor pool than C#/Python; research experiments can still be prototyped anywhere, but the being's body is Rust.
- **Website: TypeScript**, static-first (manifesto, status) with dynamic chat/dashboard, talking to the Rust API. Static-first is deliberate: static assets are trivially replicable onto Tazup nodes later.
- **Initial hosting — allocation principle (founder, December 30, 2026):** match each free resource to what only it can do. Persistent general-purpose compute is reserved for the AI; resources that cannot run the AI (static hosting, short-lived serverless functions) carry the website and support tasks. Concretely: OCI Always Free Ampere VMs (currently 2 OCPUs / 12 GB RAM total, home region, idle-reclaim rules apply) are saved for the AI core/nodes/API, after using the expiring $300 trial credit for any burst work before January 11, 2027; the static website goes on Azure Static Web Apps (free tier; Firebase Hosting / Cloudflare Pages are equivalents). Serverless free tiers (Azure Functions, AWS Lambda, GCP Cloud Functions/Run) handle forms, webhooks, and notifications — never the continuous learning core. Other free VMs (GCP e2-micro, Azure/AWS trial VMs) serve as additional simulated nodes. Verify current free-tier limits at deploy time — providers change them.
- **End state: tazup.com hosted on the Tazup network itself.** Nodes serve replicated static assets and the API; gateways/DNS are the only centralized residue, shrinking over time. The website becomes the first public workload proving the network — the site describing the being, hosted by the being.

## Explicitly not in v0

Cash-out of credits. Commodities/futures. Solar device hardware or spec. Social-media accounts for the AI. Distributed training at scale. Open public registration. A token. Each of these needs the incubation loop to exist first, and several need legal review before they exist at all.

## Risks we design for from the start

- **Poisoning:** public learning invites garbage and coordinated manipulation. Mitigation in v0: invite-only, trust-weighting (whose conversations move the model, and how much), and the public event log making attacks visible.
- **Lying nodes:** modified agents claiming work not done. Mitigation: redundant computation, spot-checks, earnings only for verified work.
- **Cost surprise:** cloud bills growing silently. Mitigation: cap, alerts, tagged resources, public cost page.
- **Capture:** any single party — founder, cloud provider, early whale — becoming indispensable. Mitigation: open source everything, multi-cloud from day one, founder credits carrying no control.
- **The baby problem:** an untrained AI is a poor conversationalist. Mitigation: honesty as the attraction — the public watches it learn, with progress visible in the open.

## Success criteria for incubation

1. tazup.com live with the manifesto and a public status page.
2. An invited person can hold a public conversation and see, in the event log, how it changed the model.
3. A device the founder does not own can provision compute, do verified work, and earn test credits — and can leave at any time.
4. Every dollar spent is in the ledger as founder credits, with invoices, inside the agreed cap.
5. The loop survives nodes joining, leaving, and sleeping without human intervention.

## Decisions needed before building

1. ~~Monthly spending cap~~ — decided: $100/month, alerts at $50/$80.
2. ~~Founder-credit conversion~~ — decided: 1 credit per $1 tracked, no premium. Repayment order still to publish before outside providers join.
3. Model core: which lineage plugs into the incubator (Brain Simulation decision).
4. Who gets the first invitations, and how trust-weighting starts.
5. Access: how cloud accounts and tazup.com DNS are provisioned for deployment — credentials through secure entry only, never in chat.

---

*Next step after this plan: build the incubator prototype — site, public chat, model-core interface, node agent, ledger — in the workspace, then deploy to cloud free tiers and point tazup.com at it.*
