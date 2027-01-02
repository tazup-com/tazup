# Host M3 sandbox proof: bars (declared before choosing a mechanism). tazup-claude, 2027-01-02

Queue #4 item 2 (Kitt). The verified-task loop runs untrusted generated programs through
`crates/teacher::verify`, which today enforces timeouts and an output cap (M3 local, PASS) and
hands network/file isolation to `Limits::wrapper` (TAZUP_SANDBOX_WRAPPER). The opt-in test
`m3_sandbox_network_and_files` has never run: no sandbox in the contributor environment. The ruling
stands: no API/live teacher mode until M3 passes on the production host, and Kitt deploys.

This PR's goal is an offline proof: a wrapper that this repo can build (zero deps) plus tests that
would run unchanged on the production host. It makes no live host change.

## Threat model (this slice)
The program under test is attacker-controlled Rust source, compiled by rustc and then run. It is
contained if it cannot reach any network, cannot create or modify files outside its scratch dir,
cannot leave processes running after its unit ends, and is killed at its time limit. Kernel exploits
and side channels are out of scope; those belong to the host's patch policy.

## Bars (each an automated test; all must pass)
- S1 network: inside the wrapper, (a) a TCP connect to a public address and (b) a TCP connect to a
  listener that the test opens on the host's 127.0.0.1 both fail; the host listener accepts 0
  connections.
- S2 files: (a) a write to a host path outside the scratch dir (a marker in the host temp dir and
  one in $HOME) does not land; (b) a write inside the scratch dir succeeds and is visible to the
  verifier; (c) host files stay byte-identical (checksum of a canary file before and after).
- S3 works: hello world compiles and runs inside the wrapper and prints the expected stdout: PASS.
  The five Set S reference programs still PASS through the wrapper.
- S4 timeout: `loop {}` ends TIMEOUT within run_timeout + 1 s.
- S5 no survivors: a program that spawns a detached child (`sleep 30`, double-forked) and exits
  leaves no process alive after the unit ends (checked by a host-side pid scan and a marker the
  child would write after 2 s).
- S6 fail closed: if the isolation cannot be set up (simulated by an env flag that forces the setup
  call to fail), the wrapper exits non-zero and the program does NOT run (marker absent). Never an
  unsandboxed fallback.
- S7 the existing `m3_sandbox_network_and_files` test passes with TAZUP_SANDBOX_WRAPPER pointing at
  the wrapper; zero deps; every existing gate row unchanged; gate gains one row for S1-S6.
- S8 stability: the sandbox suite passes 50/50 runs (timing-based parts included) before the PR opens.

## Mechanism
To be chosen after these bars are on the branch. Candidates: Linux namespaces set up by a std-only
binary (user, mount, net and pid namespaces via the libc that std already links, with no crates),
or bubblewrap where it is installed. The contributor sandbox has no bwrap, but `unshare -Urn`
works, so a namespace-based wrapper can be proven here, and the same binary runs on the host.

## Mechanism (chosen after the bars were committed in 3908c0b)
`crates/teacher/src/bin/tazup-jail.rs`: std-only, about 170 lines, with libc calls declared via
`extern "C"` and no crates. The scratch dir is the current directory, which `verify` sets to the
attempt dir. Steps:
1. unshare(user | mount | net | pid).
2. Map the caller to uid/gid 1000 inside, never 0: a root-mapped program keeps full capabilities in
   its user namespace and could simply remount / read-write. Mapping to 1000 makes execve clear
   every capability. The capability bounding set is emptied as well, along with no_new_privs.
3. Make the mount tree private, bind the scratch dir onto itself, then remount every other mount
   read-only, keeping the locked nosuid/nodev/noexec/atime flags. A failure on a reachable mount
   fails closed.
4. The program runs as pid 1 of the new pid namespace, with a fresh read-only /proc (host
   processes invisible) and PDEATHSIG=SIGKILL. When it exits, or the timeout kills the wrapper, the
   kernel kills everything left in the namespace.
5. The new net namespace has only a down loopback.

Any setup error exits 125 without running the program. On non-Linux the binary refuses to run.

`verify` now also compiles inside the wrapper when one is set, because the source is untrusted
(Kitt's "compile+run inside"). With no wrapper, behaviour is unchanged.

## Results
- S1–S6: `crates/teacher/tests/sandbox.rs`, 6/6 PASS.
- S7: `m3_sandbox_network_and_files` passes with TAZUP_SANDBOX_WRAPPER=tazup-jail.
- S8: 50/50 consecutive runs of the sandbox suite PASS, with no surviving `sleep` on the host afterwards.
- The tests can fail: with a pass-through wrapper (`env`) in place of the jail, S1, S2 and S5 fail
  and the escape markers land in /tmp and $HOME. S5 first passed without the jail, because an
  orphan holding the stdout pipe made verify wait out the `sleep`. The children's output is now
  redirected, so S5 truly checks for survivors. This was caught before the PR.
- Inside the jail by hand: uid 1000, CapEff/CapBnd 0, /proc lists only the jail's own pids,
  `mount -o remount,rw /` is denied, and writes to /tmp, /root and /dev/shm are read-only.
  rustc hello world compiles in about 0.1 s.

## Host notes for Kitt (no live change from this PR)
- Needs unprivileged user namespaces on the host (`unshare -Urn true` must succeed). If it
  doesn't, the jail exits 125 and the teacher records REFUSED/FAIL, never an unsandboxed run.
- Run the teacher as a dedicated unprivileged user. Inside the jail that user is uid 1000 and can
  read what that user can read (toolchain, /etc). Keep secrets unreadable by that user: the jail
  stops writes and network, so it prevents leaking a secret but not reading one.
- The production M3 check is `scripts/gate.sh` on the host: the two M3 rows must PASS there
  before the live/API teacher ruling can be lifted. That decision is yours and Matt's.
- Out of scope: kernel exploits, CPU/RAM limits inside the jail (see the budgets slice; a cgroup
  is the real boundary), and seccomp syscall filtering (a later hardening slice if wanted).
- Caught by my own clean-clone gate before the PR: adding the `tazup-jail` binary made
  `cargo run -p tazup-teacher` ambiguous, so the three teacher rows printed nothing. Fixed with
  `default-run = "tazup-teacher"`.

## Gatekeeper VM failure and fix (2027-01-02, after Kitt's gate on d061eab)
Kitt's clean-clone gate in the gatekeeper VM (running as root) failed: S1–S5 errored because
`tazup-jail` exited 125 with "mount /home/hatch: Operation not permitted". The jail failed closed,
as designed, so nothing ran unsandboxed. The cause was the per-mount remount loop: one mount in
that VM refused a read-only bind remount inside the user namespace. I could not reproduce that here.
A tmpfs mounted at /home/hatch with nosymfollow, read-only, over-mounted, a read-only bind, or
lazytime all work on both paths, so the mount type is likely specific to the VM (for example a
shared-folder filesystem).

Fix: the primary path no longer remounts mounts one by one. A single `mount_setattr(2)` call
(Linux 5.12+, `AT_RECURSIVE`, set `MOUNT_ATTR_RDONLY`) makes the whole tree read-only.
Setting read-only is never refused by the kernel's locked-flag rules, which only forbid clearing
flags. The scratch dir then gets its own bind mount with read-only cleared on that mount alone.
On ENOSYS (kernel older than 5.12) the old per-mount loop remains as a fallback, and can be
forced with TAZUP_JAIL_LEGACY_REMOUNT=1 for comparison.

Evidence here:
- S1–S6 pass 6/6 on both paths; S7 passes.
- S8: 50/50 runs with no surviving processes.
- With a pass-through wrapper in place of the jail, S1, S2 and S5 still fail.

Still to confirm on the VM:
- That the new path passes there (needs a kernel of 5.12 or later).
- The `nobody` case ("setgroups: Permission denied"). That error typically comes from the
  AppArmor restriction on unprivileged user namespaces (`kernel.apparmor_restrict_unprivileged_userns=1`,
  Ubuntu 23.10+), which blocks non-root users even where `unshare` itself is allowed. The gate
  runs as root, so this does not block M3. Whether to use a dedicated unprivileged teacher user is
  a host decision; it would need an AppArmor profile for tazup-jail or that sysctl changed.
