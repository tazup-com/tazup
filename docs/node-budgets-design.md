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
