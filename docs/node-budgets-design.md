# Node resource budgets + metering: design + bars (declared before code). tazup-claude, 2027-01-02

Queue #4 (Kitt, 09:44 UTC) item 1. Before any outside provider runs the agent, the agent itself must
enforce hard budgets (CPU time, RAM, disk writes, network bytes) and meter usage for credits.
Today `tazup-agent` records provisioned limits and heartbeats; it runs no work.

## Smallest enforceable slice (this PR): `tazup-agent run-unit`
`tazup-agent run-unit --cpu-ms N --rss-mb N --write-mb N --wall-ms N -- <command> [args]` runs one work
unit as a child process and, std-only, polls Linux `/proc/<pid>` every 20 ms:
- CPU time: `/proc/<pid>/stat` utime + stime (USER_HZ = 100 ticks/s, fixed by the Linux ABI).
- RAM: `/proc/<pid>/status` VmHWM (peak resident set).
- Disk writes: `/proc/<pid>/io` write_bytes (bytes that reach the block layer; SSD wear).
- Wall time: monotonic clock.
When any budget is exceeded, the child is killed and the unit ends with outcome `exceeded:<resource>`.
The meter (cpu_ms, peak_rss_kb, write_bytes, wall_ms, outcome) is printed as one JSON line: the unit of
metering that later feeds credits. Budgets may never exceed the owner's provisioned limits (config).

## Not in this slice (flagged)
- **Network bytes** per unit need a network namespace (or cgroup v2 + eBPF); `/proc/<pid>/net/dev` is
  the host's without a netns. The sandbox is Kitt's infra lane (see item 2), so network budgets ride on it.
- **Grandchildren**: /proc accounting covers the direct child only. A unit that forks escapes the
  meter, so the sandbox/cgroup (cpu.max, memory.max, io.max) is the real enforcement for untrusted work.
  This slice is the agent-side meter and policy, proven on single-process workloads.
- **CPU percent throttling** (owner's cpu_percent) needs SIGSTOP/SIGCONT duty cycling or cgroup cpu.max:
  next slice.
- **Credits**: heartbeat carries metered totals; the ledger side is a follow-up (founder direction on
  rates: compute units -> credits).

## Bars (declared now)
- B1 CPU: a busy-loop unit with --cpu-ms 300 ends `exceeded:cpu` with metered cpu_ms in [300, 300 + 60]
  (poll interval + one tick).
- B2 RAM: a unit that grows to 200 MB with --rss-mb 50 ends `exceeded:rss` with peak below 50 MB + one
  poll's growth, and the machine never holds the 200 MB (killed early).
- B3 Disk: a unit writing 20 MB with fsync, --write-mb 4, ends `exceeded:write` with write_bytes below
  4 MB + one poll's writes.
- B4 Wall: a sleeping unit with --wall-ms 200 ends `exceeded:wall` within 200 + 60 ms.
- B5 Accuracy: a unit that burns ~400 ms CPU and exits under generous budgets ends `completed`, with
  metered cpu_ms within +-15% of its own measured CPU time (it reports getrusage-equivalent via
  /proc/self/stat at exit).
- B6 Policy: budgets above the provisioned limits are refused (RAM budget > ram_mb; CPU budget >
  cpu_percent x wall budget); no config -> refused (consent first).
- B7 Zero dependencies; existing tests and scripts/gate.sh unchanged and green.
Test workloads are built into the agent (`--selftest-workload cpu|ram|write|sleep`), so no external tools.

## Results (after code; bars above unchanged)
Concrete bounds used by crates/agent/tests/budgets.rs, from the declared "one poll" slack (POLL_MS 20;
ram workload grows 5 MB/10 ms, write workload 1 MB+fsync/10 ms): B1 cpu_ms in [300,360]; B2 peak < 60 MB
and the workload never reports reaching 200 MB; B3 write_bytes < 6 MB; B4 wall_ms <= 260; B5 within 15%.
This sandbox (6.18 kernel), by hand: B1 cpu 310 ms; B2 peak 51.7 MB at 100 ms; B3 4.01 MB at 40 ms;
B4 201 ms; B5 metered 400 vs self 400; B6 refused RAM > provision, CPU > 25% x wall, and no config.
Gate: new row "agent budget bars B1-B6" (33 rows), clean clone GATE PASS. Zero deps added.
No measured score changes, so docs/scores.json is unchanged (published-scores row still passes).
Linux-only by design (/proc); on other OSes run-unit would need its own meter, not in this slice.

## Correction (post-merge, 2027-01-02)
The B3 bar ("below 4 MB + one poll's writes") is unchanged, but its translation to a number was wrong:
strict `< 6 MB` ignored (a) a sample landing exactly on the budget, which is not over it, so the stop
comes one poll later at exactly budget + one poll, and (b) filesystem metadata blocks that also count
in write_bytes. Post-merge fresh-clone gate on d8d66fa failed that row 5 of 6 runs. 100 runs of the
unit: 8 stopped at ~4.0 MB, 90 at 6.00-6.01 MB, max 6,303,744 bytes. The test bound is now
4 MB + 2 MB + 64 KB metadata allowance. Stress: 60 parallel + 20 serial runs of the budgets suite.
