//! Tazup node agent v0 (pre-alpha).
//!
//! The agent is how a device owner provisions resources for the being.
//! Founding rules, enforced here from the first version:
//! - Nothing is provisioned without explicit consent (`--i-consent`).
//! - The owner sets hard limits; the agent validates and records them.
//! - Leaving is always allowed, immediate, and complete (`leave`).
//!
//! v0 does NO compute harvesting. It records provisioned limits, reports
//! status, and can send a heartbeat to the incubator API. Real work
//! execution arrives only after security review — nobody should provision
//! a real machine to this yet.

mod budget;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::ExitCode;

const CONFIG_NAME: &str = "tazup-agent.conf";

#[derive(Debug, Clone, PartialEq)]
struct Provision {
    node_id: String,
    cpu_percent: u32,
    ram_mb: u64,
    storage_gb: u64,
    bandwidth_mbps: u64,
}

impl Provision {
    fn validate(&self) -> Result<(), String> {
        if self.node_id.is_empty()
            || !self
                .node_id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err("node id must be non-empty [a-zA-Z0-9_-]".into());
        }
        if self.cpu_percent == 0 || self.cpu_percent > 100 {
            return Err("cpu-percent must be 1..=100".into());
        }
        if self.ram_mb < 64 {
            return Err("ram-mb must be at least 64".into());
        }
        if self.storage_gb == 0 {
            return Err("storage-gb must be at least 1".into());
        }
        if self.bandwidth_mbps == 0 {
            return Err("bandwidth-mbps must be at least 1".into());
        }
        Ok(())
    }

    fn to_config(&self) -> String {
        format!(
            "node_id={}\ncpu_percent={}\nram_mb={}\nstorage_gb={}\nbandwidth_mbps={}\n",
            self.node_id, self.cpu_percent, self.ram_mb, self.storage_gb, self.bandwidth_mbps
        )
    }

    fn from_config(text: &str) -> Result<Self, String> {
        let mut map = HashMap::new();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
        let get = |k: &str| map.get(k).cloned().ok_or_else(|| format!("missing {k}"));
        let parse = |k: &str| -> Result<u64, String> {
            get(k)?.parse().map_err(|_| format!("invalid {k}"))
        };
        let p = Provision {
            node_id: get("node_id")?,
            cpu_percent: parse("cpu_percent")? as u32,
            ram_mb: parse("ram_mb")?,
            storage_gb: parse("storage_gb")?,
            bandwidth_mbps: parse("bandwidth_mbps")?,
        };
        p.validate()?;
        Ok(p)
    }

    fn heartbeat_json(&self) -> String {
        format!(
            "{{\"node_id\":\"{}\",\"cpu_percent\":{},\"ram_mb\":{},\"storage_gb\":{},\"bandwidth_mbps\":{}}}",
            self.node_id, self.cpu_percent, self.ram_mb, self.storage_gb, self.bandwidth_mbps
        )
    }
}

fn config_path(args: &HashMap<String, String>) -> PathBuf {
    if let Some(dir) = args.get("config-dir") {
        PathBuf::from(dir).join(CONFIG_NAME)
    } else if let Ok(dir) = std::env::var("TAZUP_AGENT_DIR") {
        PathBuf::from(dir).join(CONFIG_NAME)
    } else {
        PathBuf::from(CONFIG_NAME)
    }
}

fn parse_flags(rest: &[String]) -> (HashMap<String, String>, Vec<String>) {
    let mut flags = HashMap::new();
    let mut switches = Vec::new();
    let mut i = 0;
    while i < rest.len() {
        let a = &rest[i];
        if let Some(name) = a.strip_prefix("--") {
            if i + 1 < rest.len() && !rest[i + 1].starts_with("--") {
                flags.insert(name.to_string(), rest[i + 1].clone());
                i += 2;
            } else {
                switches.push(name.to_string());
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    (flags, switches)
}

fn usage() -> &'static str {
    "tazup-agent (pre-alpha — do not provision real machines yet)\n\
     \n\
     USAGE:\n\
     \x20 tazup-agent init --node-id <id> --cpu-percent <1-100> --ram-mb <MB>\n\
     \x20                  --storage-gb <GB> --bandwidth-mbps <Mbps> --i-consent\n\
     \x20 tazup-agent status\n\
     \x20 tazup-agent heartbeat [--api http://host:port]\n\
     \x20 tazup-agent leave\n\
     \x20 tazup-agent run-unit --cpu-ms <ms> --rss-mb <MB> --write-mb <MB> --wall-ms <ms> -- <cmd> [args]\n\
     \n\
     Options: --config-dir <dir> (or env TAZUP_AGENT_DIR) for the config file.\n\
     Leaving is always allowed: `leave` deletes the provision record."
}

fn load(args: &HashMap<String, String>) -> Result<Provision, String> {
    let path = config_path(args);
    let text = std::fs::read_to_string(&path)
        .map_err(|_| "not provisioned: run `tazup-agent init ... --i-consent` first".to_string())?;
    Provision::from_config(&text)
}

fn post_json(api: &str, path: &str, body: &str) -> Result<String, String> {
    if let Some(rest) = api.strip_prefix("https://") {
        // Std-only Rust has no TLS client; curl is a system tool.
        let url = format!("https://{}{path}", rest.trim_end_matches('/'));
        let out = std::process::Command::new("curl")
            .args(["-sS", "--max-time", "15", "-X", "POST",
                   "-H", "Content-Type: application/json", "-d", body, &url])
            .output().map_err(|e| format!("curl: {e}"))?;
        if !out.status.success() {
            return Err(format!("heartbeat failed (curl exit {:?})", out.status.code()));
        }
        return Ok(String::from_utf8_lossy(&out.stdout).trim().to_string());
    }
    let rest = api
        .strip_prefix("http://")
        .ok_or("only http:// or https:// API URLs are supported")?;
    let hostport = rest.split('/').next().unwrap_or(rest);
    let mut stream =
        TcpStream::connect(hostport).map_err(|e| format!("connect {hostport}: {e}"))?;
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {hostport}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    let mut resp = String::new();
    stream.read_to_string(&mut resp).map_err(|e| e.to_string())?;
    Ok(resp
        .split("\r\n\r\n")
        .nth(1)
        .unwrap_or("")
        .trim()
        .to_string())
}

fn run() -> Result<(), String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let cmd = argv.first().map(|s| s.as_str()).unwrap_or("help");
    let (flags, switches) = parse_flags(&argv[1.min(argv.len())..]);

    match cmd {
        "init" => {
            if !switches.iter().any(|s| s == "i-consent") {
                return Err(
                    "refusing to provision without explicit consent: re-run with --i-consent"
                        .into(),
                );
            }
            let num = |k: &str| -> Result<u64, String> {
                flags
                    .get(k)
                    .ok_or_else(|| format!("missing --{k}"))?
                    .parse()
                    .map_err(|_| format!("invalid --{k}"))
            };
            let p = Provision {
                node_id: flags.get("node-id").cloned().ok_or("missing --node-id")?,
                cpu_percent: num("cpu-percent")? as u32,
                ram_mb: num("ram-mb")?,
                storage_gb: num("storage-gb")?,
                bandwidth_mbps: num("bandwidth-mbps")?,
            };
            p.validate()?;
            let path = config_path(&flags);
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            std::fs::write(&path, p.to_config()).map_err(|e| e.to_string())?;
            println!("provisioned node '{}' (limits recorded in {})", p.node_id, path.display());
            println!("cpu {}% · ram {} MB · storage {} GB · bandwidth {} Mbps",
                p.cpu_percent, p.ram_mb, p.storage_gb, p.bandwidth_mbps);
            println!("pre-alpha: no compute is harvested. `tazup-agent leave` undoes this.");
            Ok(())
        }
        "status" => {
            let p = load(&flags)?;
            println!("node: {}", p.node_id);
            println!("provisioned limits: cpu {}% · ram {} MB · storage {} GB · bandwidth {} Mbps",
                p.cpu_percent, p.ram_mb, p.storage_gb, p.bandwidth_mbps);
            println!("state: provisioned (pre-alpha, no work executed)");
            Ok(())
        }
        "heartbeat" => {
            let p = load(&flags)?;
            let body = p.heartbeat_json();
            match flags.get("api") {
                Some(api) => {
                    let resp = post_json(api, "/nodes/heartbeat", &body)?;
                    println!("{resp}");
                }
                None => println!("{body}"),
            }
            Ok(())
        }
        "run-unit" => {
            let p = load(&flags)?; // consent first: no provision, no work
            let sep = argv.iter().position(|a| a == "--").ok_or("missing `-- <command>`")?;
            let command = &argv[sep + 1..];
            if command.is_empty() { return Err("missing command after --".into()); }
            let (flags, _) = parse_flags(&argv[1..sep]);
            let num = |k: &str| -> Result<u64, String> {
                flags.get(k).ok_or_else(|| format!("missing --{k}"))?
                    .parse().map_err(|_| format!("invalid --{k}"))
            };
            let b = budget::Budget {
                cpu_ms: num("cpu-ms")?,
                rss_kb: num("rss-mb")? * 1024,
                write_bytes: num("write-mb")? << 20,
                wall_ms: num("wall-ms")?,
            };
            check_budget(&p, &b)?;
            let mut c = std::process::Command::new(&command[0]);
            c.args(&command[1..]);
            println!("{}", budget::run_unit(c, b)?.to_json());
            Ok(())
        }
        "workload" => {
            // Built-in test workloads for the budget bars.
            let kind = argv.get(1).ok_or("workload kind")?;
            let amount: u64 = argv.get(2).ok_or("workload amount")?.parse().map_err(|_| "amount")?;
            let dir = argv.get(3).cloned().unwrap_or_else(|| std::env::temp_dir().display().to_string());
            budget::workload(kind, amount, &dir)
        }
        "leave" => {
            let path = config_path(&flags);
            match std::fs::remove_file(&path) {
                Ok(()) => println!("left the network; provision record deleted. Thank you."),
                Err(_) => println!("not provisioned; nothing to leave."),
            }
            Ok(())
        }
        _ => {
            println!("{}", usage());
            Ok(())
        }
    }
}

/// A unit's budget may never exceed the owner's provisioned limits.
fn check_budget(p: &Provision, b: &budget::Budget) -> Result<(), String> {
    if b.rss_kb > p.ram_mb * 1024 {
        return Err(format!("rss budget exceeds provisioned ram ({} MB)", p.ram_mb));
    }
    if b.cpu_ms * 100 > p.cpu_percent as u64 * b.wall_ms {
        return Err(format!("cpu budget exceeds {}% of the wall budget", p.cpu_percent));
    }
    if b.write_bytes > p.storage_gb << 30 {
        return Err(format!("write budget exceeds provisioned storage ({} GB)", p.storage_gb));
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Provision {
        Provision {
            node_id: "pc-1".into(),
            cpu_percent: 25,
            ram_mb: 4096,
            storage_gb: 50,
            bandwidth_mbps: 20,
        }
    }

    #[test]
    fn config_roundtrip() {
        let p = sample();
        assert_eq!(Provision::from_config(&p.to_config()).unwrap(), p);
    }

    #[test]
    fn limits_enforced() {
        let mut p = sample();
        p.cpu_percent = 101;
        assert!(p.validate().is_err());
        p = sample();
        p.ram_mb = 32;
        assert!(p.validate().is_err());
        p = sample();
        p.node_id = "bad id!".into();
        assert!(p.validate().is_err());
        assert!(sample().validate().is_ok());
    }
}
