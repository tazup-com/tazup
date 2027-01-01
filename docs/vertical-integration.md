# Vertical integration — own the stack, remove dependencies

Founder direction 2027-01-01: remove as many dependencies as we can
and own as much end-to-end as possible; full-stack vertical
integration is the eventual end state (own language, own
infrastructure, hosted on the Tazup network itself).

## Current dependency audit (2027-01-01)

Owned already:
- Brain, API, ledger, agent: Rust, std-only, zero external crates.
- Chat page: single static HTML file, no framework, no CDN.
- Data: append-only log on disk, replayed; no database service.
- History: public git repo, check-in snapshots.

Borrowed (to remove over time, in order of feasibility):
1. TypeScript build for full site (dev-only; chat page needs none).
2. curl subprocess for HTTPS fetch/heartbeat (std Rust has no TLS;
   own TLS is a large, security-critical undertaking — last, and
   only with extreme care, or via the network's own transport).
3. Caddy reverse proxy + Let's Encrypt (TLS termination).
4. systemd service management.
5. Hosting: OCI Ampere (brain/API), Azure Static Web Apps (www),
   GitHub (repo/CI), NameSilo (DNS/registration), Google Workspace
   (guardian mail). End state: hosted on provisioned Tazup devices.
6. Rust compiler/toolchain itself. End state: language the AI
   designs and builds itself.

## Rule

Every new component defaults to owned/std-only. A new external
dependency needs a written reason in this file and a removal path.
Efficiency doctrine applies: owning more must not waste provider
resources.
