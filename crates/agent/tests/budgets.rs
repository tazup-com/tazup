//! Bars B1-B6 of docs/node-budgets-design.md, declared before the code.
use std::process::Command;

const A: &str = env!("CARGO_BIN_EXE_tazup-agent");

fn provisioned(cpu_percent: u32) -> String {
    let d = std::env::temp_dir().join(format!("tazup-budget-{}-{cpu_percent}-{:?}",
        std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&d).unwrap();
    let d = d.display().to_string();
    let ok = Command::new(A).args(["init", "--node-id", "t", "--cpu-percent", &cpu_percent.to_string(),
        "--ram-mb", "4096", "--storage-gb", "10", "--bandwidth-mbps", "10", "--i-consent",
        "--config-dir", &d]).status().unwrap().success();
    assert!(ok);
    d
}

/// Runs a unit; returns (meter json line, all stdout, success).
fn unit(dir: &str, b: [u64; 4], work: &[&str]) -> (String, String, bool) {
    let (cpu, rss, wr, wall) = (b[0].to_string(), b[1].to_string(), b[2].to_string(), b[3].to_string());
    let mut args = vec!["run-unit", "--config-dir", dir, "--cpu-ms", &cpu, "--rss-mb", &rss,
        "--write-mb", &wr, "--wall-ms", &wall, "--", A, "workload"];
    args.extend_from_slice(work);
    let out = Command::new(A).args(&args).output().unwrap();
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    let meter = s.lines().filter(|l| l.starts_with('{')).last().unwrap_or("").to_string();
    (meter, s, out.status.success())
}

fn num(json: &str, key: &str) -> u64 {
    let k = format!("\"{key}\":");
    let i = json.find(&k).unwrap_or_else(|| panic!("{key} in {json}")) + k.len();
    json[i..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap()
}

#[test]
fn b1_cpu_budget_stops_busy_loop() {
    let d = provisioned(100);
    let (m, _, _) = unit(&d, [300, 500, 100, 10_000], &["cpu", "5000"]);
    assert!(m.contains("\"outcome\":\"exceeded:cpu\""), "{m}");
    let c = num(&m, "cpu_ms");
    assert!((300..=360).contains(&c), "cpu_ms {c} not in [300,360]");
}

#[test]
fn b2_rss_budget_stops_growth_early() {
    let d = provisioned(100);
    let (m, s, _) = unit(&d, [5000, 50, 100, 10_000], &["ram", "200"]);
    assert!(m.contains("\"outcome\":\"exceeded:rss\""), "{m}");
    assert!(num(&m, "peak_rss_kb") < 60 * 1024, "{m}");
    assert!(!s.contains("held_mb"), "workload reached 200 MB: {s}");
}

#[test]
fn b3_write_budget_stops_writer() {
    let d = provisioned(100);
    let (m, _, _) = unit(&d, [5000, 500, 4, 10_000], &["write", "20", &d]);
    assert!(m.contains("\"outcome\":\"exceeded:write\""), "{m}");
    // Bar: at most budget + one poll's writes (20 ms at 1 MB/10 ms = 2 MB). A sample can land
    // exactly on the budget (4 MB is not over 4 MB), so the stop comes one poll later; filesystem
    // metadata/journal blocks also count in write_bytes. Bound: 4 MB + 2 MB + 64 KB. The first
    // translation (strict < 6 MB) flaked post-merge on d8d66fa; 100 runs: max 6,303,744 bytes.
    assert!(num(&m, "write_bytes") <= (6 << 20) + (64 << 10), "{m}");
}

#[test]
fn b4_wall_budget_stops_sleeper() {
    let d = provisioned(100);
    let (m, _, _) = unit(&d, [100, 500, 100, 200], &["sleep", "5000"]);
    assert!(m.contains("\"outcome\":\"exceeded:wall\""), "{m}");
    assert!(num(&m, "wall_ms") <= 260, "{m}");
}

#[test]
fn b5_meter_matches_workload_self_report() {
    let d = provisioned(100);
    let (m, s, ok) = unit(&d, [5000, 500, 100, 10_000], &["cpu", "400"]);
    assert!(ok && m.contains("\"outcome\":\"completed\""), "{m}");
    let own: u64 = s.split("self_cpu_ms=").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    let metered = num(&m, "cpu_ms");
    let diff = metered.abs_diff(own) as f64 / own as f64;
    assert!(diff <= 0.15, "metered {metered} vs self {own}");
}

#[test]
fn b6_budgets_capped_by_provision_and_consent() {
    let d = provisioned(25);
    // RAM budget above provisioned ram_mb.
    assert!(!unit(&d, [10, 5000, 1, 1000], &["sleep", "1"]).2);
    // CPU budget above cpu_percent x wall budget (25% of 1000 ms = 250 ms).
    assert!(!unit(&d, [300, 100, 1, 1000], &["sleep", "1"]).2);
    assert!(unit(&d, [250, 100, 1, 1000], &["sleep", "1"]).2);
    // No provision record: refused (consent first).
    assert!(!unit("/nonexistent-tazup", [10, 10, 1, 1000], &["sleep", "1"]).2);
}
