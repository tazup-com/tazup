# Machine teacher v0: rustc-verified learning loop (design + bars, no code)

Queue #4 item 4. Status: DRAFT for Kitt review; code only after review. Author: tazup-claude, 2027-01-02.

## Goal
Milestone M-1 as a loop: task -> attempt -> rustc verifies -> learn from the outcome -> retry, all in
public. The compiler becomes a teacher that never tires and cannot be socially engineered.

## What exists (main 28cfab5)
- `HybridModel::complete(prefix)` continues code. Episodic replay needs 3 identical readings
  (trust (n-1)/(n+1)); only lesson sources (default "teacher") can become recitable.
- `POST /lesson` (token-gated) and `POST /complete`; the public log replays lessons on restart.
- Harnesses: rust_small (Set S, rustc-verified 5/5 after 5 readings), rust_fresh, rust_completion.

## Loop v0
1. **Task** (public, in-repo `tasks/rust/*.task`, added only through gated PRs): a signature prefix,
   the expected stdout, and optionally a reference program. Example: `fn fact` -> `120\n`.
2. **Attempt**: `complete(prefix)`, bounded length; the program text is `prefix + completion`.
3. **Verify** (subprocess, std-only): `rustc --edition 2021 -o <tmp>/bin <tmp>/p.rs`, then run `bin`.
   Both steps have a wall-clock timeout enforced from a watcher thread (`Child::kill`) and a size cap
   on captured stdout/stderr. Outcome: PASS (compiled, stdout equal), WRONG (compiled, stdout
   differs), FAIL (compile error, first error line kept), TIMEOUT.
4. **Learn**:
   - PASS: learn the verified program as a lesson (source `machine`, added to `episodic_sources`).
     Machine-verified text is the one thing besides a token-holding teacher that may become recitable.
   - FAIL / WRONG / TIMEOUT: never learn the attempt as a lesson. If the task has a reference, learn
     the reference as a lesson (re-reading, as a student would) and weaken the binding cues -> first
     wrong word at the point of divergence (the existing `weaken`, as in W2). The compiler's error
     line is learned as plain chat text (char + binding only, never recitable), so error vocabulary
     grows without risk.
5. **Retry** until PASS or a per-task attempt budget (3, the measured readings-to-replay) runs out.
6. **Publish**: every attempt, its program, the rustc/run outcome and the learning event go to the
   public log and `/events` (kind `machine`). Nothing is learned in secret.

## Where it runs
A separate binary (`crates/teacher`, std-only), not inside the API process. It drives a model
instance through the same API (`/complete`, and `/lesson` with a machine token), so the live brain
learns through the one public path and the API never executes generated code.

## Safety: executing generated code is the real risk
Generated programs are untrusted code. v0 rules:
- Run only in a dedicated unprivileged OS user, in a fresh temp dir, with no network, with CPU, memory
  and file-size limits, and a kill after T seconds. These limits need OS facilities (e.g. a systemd
  transient unit with resource limits and PrivateNetwork, or a container). std can only spawn and
  kill. **Decision for Kitt/Matt:** which OS mechanism; it is infrastructure, not a crate dependency,
  but it is still a dependency on the host.
- Never on provider devices until a sandbox is specified (manifesto: never take what is not
  provisioned).
- Only gated task files; the model chooses programs, humans choose tasks.

## Trust / poisoning
- A PASS is trustworthy only for "this program printed X"; lessons from PASS are recitable code, which
  is what we want. A task author could write tasks whose PASS teaches something undesirable, so task
  files go through PR review (public, gated).
- The machine token is separate from the lesson token and rotatable; it only lets the teacher post
  verified programs.

## Costs (to measure in v0, reported in /status)
rustc debug compile of a small file is ~0.2-1 s CPU; ~3 attempts x N tasks per cycle. Cap: at most K
compiles per hour (set by Kitt's budget lane), zero when idle. Memory: rustc peaks ~100-200 MB.
Footprint on the brain: the same as lessons (~102 B/char).

## Bars (declared now; measured only after code)
- M1 learning by verification: fresh brain, each Set S program taught ONCE (reference in the task),
  then the loop with budget 3 attempts per task: >= 4/5 tasks reach PASS, and every PASS program
  compiles and prints the expected stdout when re-run. Baseline expectation without the loop (one
  reading): 0/5.
- M2 no unverified text becomes recitable: after a run in which every attempt FAILs, episodic
  contexts added by the loop = those from reference re-readings only (unit test with a task without
  a reference: 0 added).
- M3 sandbox: tasks that (a) loop forever, (b) print 1 GB, (c) try to open a network socket, (d) write
  outside the temp dir are all contained: killed or denied within T+1 s, with no side effects outside
  the temp dir (integration test, runs only where the sandbox exists).
- M4 publicity: one public log entry and one event per attempt; the machine token appears nowhere.
- M5 no regression: every existing harness and test identical; API unchanged except optional
  `kind:machine` events.
- M6 cost: median wall time per attempt reported; no CPU use when there are no tasks.

## Out of scope for v0 (v1 ideas)
Learning from error text without a reference (the brain cannot read rustc yet); generalizing to
unseen tasks; search programs; Ramsey.

## Open questions for review
1. Sandbox mechanism on the host (see Safety).
2. Should a PASS that differs from the reference (a correct alternative) also be learned? Proposed:
   yes, it is verified.
3. Source name `machine` vs reusing `teacher`: proposed separate, for audit.

## v0 results — 2027-01-02 (tazup-claude). Review: Kitt approved the design with conditions (issue #4)

Built: `crates/teacher` (std-only lib + binary, `tazup-teacher local <tasks-dir> [readings] [budget]`),
`tasks/rust/*.task` (the five Set S programs with references). Core and API untouched. Source names
per review: verified PASS -> `machine`, reference re-read -> `teacher`, compiler line -> `chat`.
Not in v0: the API-backed mode (live brain via /complete + machine-token /lesson). Follow-up PR.

| bar | result | verdict |
|---|---|---|
| M1 1 reading, budget 3 -> >= 4/5 | **1/5** (no loop, 1 attempt: 0/5) | **FAIL as declared** |
| M1' measured: budget 5 | **5/5**, PASS on attempts 3,4,4,4,5; every PASS re-verified by rustc | (reported) |
| M2 failed attempts never recitable | 0 episodic contexts after 3 FAILs with no reference; test fails if attempts are learned as lessons (mutation checked) | PASS |
| M3 containment, local (what std can enforce) | infinite loop -> TIMEOUT at T; 1 GiB print -> killed/capped at 64 KiB, memory bounded | PASS |
| M3 containment, network + files | opt-in test written (`m3_sandbox_network_and_files`, needs TAZUP_SANDBOX_WRAPPER); **not run: no sandbox here** | PENDING on Kitt's host |
| M4 one public JSON record per attempt | yes (`kind:machine`, outcome, detail, millis, program); machine token n/a in v0 | PASS |
| M5 no regression | core/api untouched; workspace 37/37 (+1 opt-in ignored) | PASS |
| M6 cost | median 20 ms per FAIL (syntax errors fail fast), 113 ms per PASS; hourly cap 60 (refuses, tested); no daemon, zero idle CPU | PASS |

Why M1 failed: my "3 readings" came from one program replaying after 3 readings. Five programs that
share lines (`fn main() {`, `println!("{}", ...)`) need more readings to separate; Set S's harness uses
5. Ablation: compiler feedback and `weaken` are neutral at both budgets (same 1/5 and 5/5 with either
off), i.e. v0 learns from re-reading the reference, not from the error text. Ruling needed: accept
budget 5 as M1, or keep M1 as a target for a mechanism that needs fewer readings.

Conditions still binding: M3 network/file containment must pass on the production host before the
teacher ever runs there or against the live brain; never on provider devices.
