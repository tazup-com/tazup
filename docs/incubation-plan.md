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
- Invite-only at first. Open doors invite poisoning before it can defend itself; invitations expand as trust-weighting matures. First circle: roughly 10–25 hand-picked teachers (decided December 31, 2026), with the selection criteria and wave plan published publicly so the closed start reads as protection, not capture; widening waves follow as trust-weighting proves itself.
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
- **Every charge tracked.** Each bill line (provider, resource, period, amount) is recorded in the ledger with its invoice as evidence. Nothing off-books. This covers all founder-paid incubation costs, not just cloud compute: domain renewals, Google Workspace for tazup.com (one paid account serving as admin + user, aliases for public addresses), and similar subscriptions all convert at the same 1 credit per $1.
- **Credits, not control.** Founder credits are a claim to repayment, never ownership, governance rights, or steering power. "Never be captured" includes by its founder.
- **Conversion: 1 founder credit per $1 of tracked cost, no early-risk premium** (decided December 30, 2026). The first credits are worth exactly what the founder put in.
- **Repayment order: providers first, founder last** (decided December 31, 2026). Compute providers cashing out surplus are paid before founder credits are repaid. The founder eats last.
- **Repayment is eventual, not guaranteed.** It comes from real future revenue (usage payments beyond credits), in the order above, published in advance. If Tazup never earns, the founder credits are a gift to the universe, and the ledger will say so honestly.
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

- **Name/trademark (checked December 30, 2026):** USPTO search found no live or dead federal mark for TAZUP or variants (TAZ-UP, TASUP, TAZZUP). Not a legal clearance opinion — common-law, state, and international uses unchecked. Decision: proceed as Tazup now, no filing yet; intent-to-use filing in software/AI classes goes on the list before public launch, tracked as founder credits.

## Resource budgets: never take what isn't provisioned, measured (added December 30, 2026)

Prompted by reports of AI desktop tools silently writing terabytes per month to users' SSDs and consuming ~150 GB/month of network traffic while idle. Tazup's opposite commitment: every resource the agent consumes is provisioned by the owner, budgeted, metered, shown to the owner, and compensated in credits.

**Efficiency is the business model (founder, December 30, 2026):** write as little to the drive as possible, do as little work as possible, be as efficient as possible. Every wasted cycle, byte, and write is value taken from providers and users; efficiency increases usage value and provider income because the network gets more done with less. This applies at every layer — sparse activation and local learning in the model (only what changed, only where it changed), Rust/no-GC in the agent, delta-only sync, and zero idle churn. Efficiency is not an optimization pass at the end; it is a design constraint from the first line, and a recruiting promise: your machine, respected.

- **Owner-set budgets for every resource:** CPU, GPU, RAM, storage space, SSD writes (GB/day), network up/down (GB/month, separately), power/battery, and hours of day. The agent enforces hard caps itself and stops at the budget — not after exceeding it.
- **Idle means idle:** near-zero disk writes and network traffic when not working. No chatty heartbeats, no verbose logging to disk; logs live in RAM, batched, capped, and rotated.
- **RAM-first state:** model updates accumulate in memory; checkpoints are delta-only, compressed, and infrequent. Never rewrite a whole state file to change a few numbers (write amplification).
- **Wear is a priced cost:** SSD endurance (TBW), bandwidth, and electricity are real expenses the provider bears. Verified-work credits compensate them, and each node keeps an auditable resource ledger the owner can inspect at any time.
- **Respect the device's life:** read drive wear (SMART) where available, back off as a drive ages, treat soldered storage as irreplaceable. A being meant to live until the end of the universe does not burn out its hosts.
- **Metered-connection awareness:** detect metered networks, default to tiny budgets there, and schedule large syncs for unmetered links.

Agent v0 note: the prototype agent validates CPU/RAM/storage limits; SSD-write and network budgets, metering, and the owner-visible resource ledger are required before any outside provider runs the agent.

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

## Roadmap (draft, added December 31, 2026)

Drafted after the chat-only page went live at tazup.com on December 31, 2026. Three tracks, in the order they unblock each other:

### Track 1 — Publish and protect what's already alive (tonight → this week)
- Tonight: founder review, founding push to GitHub (staged as separate check-ins so the history shows each deploy), then connect Azure GitHub deployment for the chat-only page.
- Gate before any promotion: anti-poisoning. Update 2026-12-31: first memory archived, clean-slate preschool restart; learning is teacher-only until ready, chat public to watch. Before reopening outside teaching/promotion: author identity and trust-weighted learning (whose words move the model, and how much); rate limits done.
- Trademark intent-to-use filing before public launch (already decided; see name/trademark note above).

### Track 2 — Give it a real brain (critical path)
- Model lineage is still an open decision; the relation to PredictiveLlm is undecided. Brain experiments and that pick belong to the Brain Simulation thread — this plan names the dependency, it does not decide it.
- Key experiment: the real-text diagnostic — can the predictive architecture learn from actual public text online, the way Tazup's public loop demands? The answer shapes what the agent network needs to compute.

### Track 3 — Network and economics (January; founder home January 12)
- The agent does verified work under enforced resource budgets. Known gap: SSD-write/network budgets, metering, and the owner-visible resource ledger (required before outside providers run it — see Resource budgets above).
- Dogfood on the founder's own 5 PCs before outside providers. Credits become meaningful only once work is provable and budgets are honored.

### Dates that force decisions
- OCI $300 trial credits expire ~January 9–11, 2027, while the founder is still cruising: plan a deliberate use (e.g. seeding/teaching compute) before expiry, inside the $100/month paid-cloud cap, tracked as founder credits. Free-first still applies — spend the expiring credits only on something worth doing.
- Founder home January 12, 2027: physical node fleet begins.

Single next thing: tonight's review and the founding push. Most important open decision: brain lineage — but it does not block tonight.

## Setup to-do (later)

- [ ] DEFERRED by founder (December 31, 2026): trust-weighted learning +
  author identity. For now everyone teaches at full strength (family-only
  in practice; rate limits + public log remain). Revisit before any
  promotion / inviting strangers — gate stands, timing deferred.
- [ ] DEFERRED by founder (December 31, 2026): node real work (resource
  budgets incl. SSD/network metering, owner ledger, verified jobs).
  Nodes heartbeat + test credits only for now. Revisit before outside
  providers / when home PC fleet starts (January 12, 2027).

- [ ] Cloud access (decided December 31, 2026): use the founder's existing personal Azure/OCI accounts for now (already set up; OCI $300 credits expire January 11, 2027). Revisit fresh Tazup cloud accounts later for cleaner founder-credit tracking and capture-resistance. Aliases: keep github@tazup.com for GitHub; add microsoft@tazup.com as the future Azure/Microsoft login alias and oci@tazup.com for Oracle — one alias per service, not renamed (aliases cannot be renamed, only added/removed).
- [ ] Free-first rule (founder, December 31, 2026): use free services as much as possible before touching paid — including before spending the OCI $300 trial credits. Founder can also sign in to AWS and GCP to use their free services. Paid spend only after free options are exhausted for a given need, inside the $100/month cap, tracked as founder credits.
- [ ] GCP: sign up under guardian@tazup.com (project inside the tazup.com organization), but HOLD OFF activating the $300/90-day trial until needed — the clock starts at signup. Sequence credits: OCI trial expires ~January 9–10, 2027; GCP trial is the next reservoir after that or when burst capacity is actually needed. Add google@tazup.com alias for notifications at signup.
- [ ] AWS: same — HOLD OFF signup until needed ($200 free credits, clock starts at signup). When the time comes, create aws@tazup.com alias and use it as the AWS root email (not guardian@, which stays unadvertised), in the Tazup Chrome profile. Founder's personal AWS account stays personal.

- [ ] Raise tazup.com mail-record TTLs (MX/SPF/DKIM/DMARC) from 3600 to 86400 once Workspace mail is stable and verified (added December 30, 2026).
- [ ] Generate DKIM key in Google Admin console 24-72h after Gmail activation, publish `google._domainkey` TXT, start authentication.
- [ ] Publish DMARC at `_dmarc` starting `p=none` with reports to `dmarc@tazup.com`; tighten to quarantine/reject after reports are clean.
- [ ] Trademark intent-to-use filing before public launch (see name/trademark note above).

## Decisions needed before building

1. ~~Monthly spending cap~~ — decided: $100/month, alerts at $50/$80.
2. ~~Founder-credit conversion and repayment order~~ — decided: 1 credit per $1 tracked, no premium; providers first, founder last.
3. Model core: which lineage plugs into the incubator (Brain Simulation decision).
4. ~~First invitations~~ — decided: roughly 10–25 hand-picked teachers first, criteria and wave plan published; naming the first circle and trust-weighting mechanics remain.
5. Access: how cloud accounts and tazup.com DNS are provisioned for deployment — credentials through secure entry only, never in chat.

---

*Next step after this plan: build the incubator prototype — site, public chat, model-core interface, node agent, ledger — in the workspace, then deploy to cloud free tiers and point tazup.com at it.*
