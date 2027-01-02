//! Per-unit resource budgets + metering (docs/node-budgets-design.md).
//!
//! Std-only: the agent runs one work unit as a child process and polls
//! Linux /proc/<pid> every POLL_MS. Exceeding any budget kills the child.
//! Covers the direct child only; the sandbox/cgroup is the enforcement
//! boundary for untrusted, forking work (flagged in the design doc).

use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const POLL_MS: u64 = 20;
const USER_HZ: u64 = 100; // fixed by the Linux ABI for /proc/<pid>/stat

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Budget {
    pub cpu_ms: u64,
    pub rss_kb: u64,
    pub write_bytes: u64,
    pub wall_ms: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meter {
    pub cpu_ms: u64,
    pub peak_rss_kb: u64,
    pub write_bytes: u64,
    pub wall_ms: u64,
    pub outcome: String,
    pub exit_code: Option<i32>,
}

impl Meter {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"cpu_ms\":{},\"peak_rss_kb\":{},\"write_bytes\":{},\"wall_ms\":{},\"outcome\":\"{}\",\"exit_code\":{}}}",
            self.cpu_ms, self.peak_rss_kb, self.write_bytes, self.wall_ms, self.outcome,
            self.exit_code.map(|c| c.to_string()).unwrap_or_else(|| "null".into())
        )
    }
}

/// CPU time (ms) from the text of /proc/<pid>/stat: utime + stime.
pub fn cpu_ms_from_stat(stat: &str) -> Option<u64> {
    // comm may contain spaces/parens: fields resume after the LAST ')'.
    let rest = &stat[stat.rfind(')')? + 1..];
    let f: Vec<&str> = rest.split_whitespace().collect();
    // rest starts at field 3 (state); utime = field 14, stime = field 15.
    let ticks = f.get(11)?.parse::<u64>().ok()? + f.get(12)?.parse::<u64>().ok()?;
    Some(ticks * 1000 / USER_HZ)
}

fn field_kb(text: &str, key: &str) -> Option<u64> {
    let line = text.lines().find(|l| l.starts_with(key))?;
    line[key.len()..].split_whitespace().next()?.parse().ok()
}

fn io_write_bytes(io: &str) -> Option<u64> {
    let line = io.lines().find(|l| l.starts_with("write_bytes:"))?;
    line["write_bytes:".len()..].trim().parse().ok()
}

/// Reads the current counters of a live (or zombie) pid into `m`.
fn sample(pid: u32, m: &mut Meter) {
    if let Ok(s) = std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        if let Some(c) = cpu_ms_from_stat(&s) { m.cpu_ms = m.cpu_ms.max(c); }
    }
    if let Ok(s) = std::fs::read_to_string(format!("/proc/{pid}/status")) {
        if let Some(k) = field_kb(&s, "VmHWM:") { m.peak_rss_kb = m.peak_rss_kb.max(k); }
    }
    if let Ok(s) = std::fs::read_to_string(format!("/proc/{pid}/io")) {
        if let Some(b) = io_write_bytes(&s) { m.write_bytes = m.write_bytes.max(b); }
    }
}

fn exceeded(b: &Budget, m: &Meter) -> Option<&'static str> {
    if m.cpu_ms > b.cpu_ms { return Some("cpu"); }
    if m.peak_rss_kb > b.rss_kb { return Some("rss"); }
    if m.write_bytes > b.write_bytes { return Some("write"); }
    if m.wall_ms > b.wall_ms { return Some("wall"); }
    None
}

/// Runs `cmd` under `budget`, metering until it exits or is killed.
pub fn run_unit(mut cmd: Command, budget: Budget) -> Result<Meter, String> {
    let start = Instant::now();
    let mut child: Child = cmd.stdin(Stdio::null()).spawn().map_err(|e| format!("spawn: {e}"))?;
    let pid = child.id();
    let mut m = Meter::default();
    loop {
        sample(pid, &mut m); // also valid while the child is a zombie
        m.wall_ms = start.elapsed().as_millis() as u64;
        if let Some(st) = child.try_wait().map_err(|e| e.to_string())? {
            m.exit_code = st.code();
            m.outcome = match exceeded(&budget, &m) {
                Some(r) => format!("exceeded:{r}"),
                None => "completed".into(),
            };
            return Ok(m);
        }
        if let Some(r) = exceeded(&budget, &m) {
            let _ = child.kill();
            let _ = child.wait();
            m.outcome = format!("exceeded:{r}");
            return Ok(m);
        }
        std::thread::sleep(Duration::from_millis(POLL_MS));
    }
}

/// Built-in test workloads, so the bars need no external tools.
/// Prints the workload's own CPU ms at exit (for the accuracy bar).
pub fn workload(kind: &str, amount: u64, dir: &str) -> Result<(), String> {
    match kind {
        "cpu" => {
            // Burn `amount` ms of own CPU time.
            let mut x: u64 = 1;
            loop {
                for i in 0..200_000u64 { x = x.wrapping_mul(6364136223846793005).wrapping_add(i); }
                let s = std::fs::read_to_string("/proc/self/stat").map_err(|e| e.to_string())?;
                let c = cpu_ms_from_stat(&s).unwrap_or(0);
                if c >= amount {
                    println!("self_cpu_ms={c} x={}", x & 1);
                    return Ok(());
                }
            }
        }
        "ram" => {
            // Grow by 5 MB every 10 ms up to `amount` MB, touching every page.
            let mut held: Vec<Vec<u8>> = Vec::new();
            while (held.len() as u64) * 5 < amount {
                held.push(vec![1u8; 5 << 20]);
                std::thread::sleep(Duration::from_millis(10));
            }
            println!("held_mb={}", held.len() * 5);
            Ok(())
        }
        "write" => {
            // Write 1 MB + fsync every 10 ms up to `amount` MB.
            use std::io::Write;
            let path = format!("{dir}/tazup-write-{}.bin", std::process::id());
            let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
            let chunk = vec![7u8; 1 << 20];
            for _ in 0..amount {
                f.write_all(&chunk).map_err(|e| e.to_string())?;
                f.sync_data().map_err(|e| e.to_string())?;
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = std::fs::remove_file(&path);
            Ok(())
        }
        "sleep" => {
            std::thread::sleep(Duration::from_millis(amount));
            Ok(())
        }
        _ => Err(format!("unknown workload '{kind}'")),
    }
}
