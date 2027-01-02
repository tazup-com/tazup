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
