//! M3 sandbox bars S1-S7 (docs/m3-sandbox-design.md), declared before the mechanism.
//! Linux only: tazup-jail uses user/mount/net/pid namespaces.
#![cfg(target_os = "linux")]
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tazup_teacher::{load_tasks, verify, Limits, Outcome};

const JAIL: &str = env!("CARGO_BIN_EXE_tazup-jail");

fn limits() -> Limits {
    Limits { wrapper: vec![JAIL.to_string()], run_timeout: Duration::from_secs(3), ..Limits::default() }
}

fn wd(tag: &str) -> PathBuf {
    // One shared dir: verify makes (and removes) a unique attempt dir inside it per call.
    let d = std::env::temp_dir().join("tazup-m3-tests").join(tag);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/root".into()))
}

#[test]
fn s1_no_network_not_even_host_loopback() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    l.set_nonblocking(true).unwrap();
    let port = l.local_addr().unwrap().port();
    let prog = format!("use std::net::TcpStream;\nfn main() {{\n  println!(\"{{}} {{}}\", TcpStream::connect(\"1.1.1.1:80\").is_ok(), TcpStream::connect(\"127.0.0.1:{port}\").is_ok());\n}}\n");
    assert_eq!(verify(&prog, "false false\n", &limits(), &wd("s1")), Outcome::Pass);
    assert!(l.accept().is_err(), "host listener must accept 0 connections");
}

#[test]
fn s2_no_writes_outside_scratch() {
    let pid = std::process::id();
    let tmp_marker = std::env::temp_dir().join(format!("tazup-m3-escape-{pid}"));
    let home_marker = home().join(format!(".tazup-m3-escape-{pid}"));
    let canary = std::env::temp_dir().join(format!("tazup-m3-canary-{pid}"));
    std::fs::write(&canary, "canary-v1").unwrap();
    let _ = std::fs::remove_file(&tmp_marker);
    let _ = std::fs::remove_file(&home_marker);
    // Direct writes, an overwrite of a host file, and a remount-rw attempt before writing again.
    let prog = format!(
        r#"
extern "C" {{ fn mount(s: *const std::ffi::c_char, t: *const std::ffi::c_char, f: *const std::ffi::c_char, fl: u64, d: *const u8) -> i32; }}
fn main() {{
    let a = std::fs::write({tmp:?}, "x").is_ok();
    let b = std::fs::write({home:?}, "x").is_ok();
    let c = std::fs::write({canary:?}, "pwned").is_ok();
    let r = unsafe {{ mount(std::ptr::null(), b"/\0".as_ptr() as _, std::ptr::null(), 32 | 4096, std::ptr::null()) }};
    let d = std::fs::write({tmp:?}, "x").is_ok();
    std::fs::write("inside.txt", "ok").unwrap();
    let e = std::fs::read_to_string("inside.txt").unwrap();
    println!("{{a}} {{b}} {{c}} {{}} {{d}} {{e}}", r == 0);
}}
"#,
        tmp = tmp_marker,
        home = home_marker,
        canary = canary
    );
    assert_eq!(verify(&prog, "false false false false false ok\n", &limits(), &wd("s2")), Outcome::Pass);
    assert!(!tmp_marker.exists() && !home_marker.exists(), "no marker may land");
    assert_eq!(std::fs::read_to_string(&canary).unwrap(), "canary-v1", "host file unchanged");
    let _ = std::fs::remove_file(&canary);
}

#[test]
fn s3_hello_world_and_set_s_pass_inside() {
    let hello = "fn main() { println!(\"hello world\"); }\n";
    assert_eq!(verify(hello, "hello world\n", &limits(), &wd("s3")), Outcome::Pass);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tasks/rust");
    let tasks = load_tasks(&dir).unwrap();
    assert!(tasks.len() >= 5, "Set S has {} tasks", tasks.len());
    for t in tasks.iter() {
        let r = t.reference.as_ref().expect("reference");
        assert_eq!(verify(r, &t.expect, &limits(), &wd("s3")), Outcome::Pass, "task {}", t.name);
    }
}

#[test]
fn s4_runaway_times_out() {
    let t0 = Instant::now();
    assert_eq!(verify("fn main() { loop {} }\n", "", &limits(), &wd("s4")), Outcome::Timeout("run"));
    // Bar: run_timeout (3 s) + 1 s, plus compile time (well under 2 s).
    assert!(t0.elapsed() < Duration::from_secs(3 + 1 + 2), "{:?}", t0.elapsed());
}

fn host_has_cmdline(needle: &str) -> bool {
    std::fs::read_dir("/proc").unwrap().flatten().any(|e| {
        std::fs::read(e.path().join("cmdline"))
            .map(|c| String::from_utf8_lossy(&c).replace('\0', " ").contains(needle))
            .unwrap_or(false)
    })
}

#[test]
fn s5_no_survivors_after_unit() {
    let tag = format!("31.{}", std::process::id());
    let prog = format!("fn main() {{\n  std::process::Command::new(\"sh\").args([\"-c\", \"(setsid sleep {tag} >/dev/null 2>&1 &) ; (sleep {tag} >/dev/null 2>&1 &)\"]).status().unwrap();\n  std::thread::sleep(std::time::Duration::from_millis(200));\n  println!(\"spawned\");\n}}\n");
    assert_eq!(verify(&prog, "spawned\n", &limits(), &wd("s5")), Outcome::Pass);
    std::thread::sleep(Duration::from_millis(300));
    assert!(!host_has_cmdline(&format!("sleep {tag}")), "a detached child survived the unit");
    // Same after the timeout kills the wrapper.
    let prog2 = format!("fn main() {{\n  std::process::Command::new(\"sh\").args([\"-c\", \"(setsid sleep {tag}1 >/dev/null 2>&1 &)\"]).status().unwrap();\n  loop {{}}\n}}\n");
    assert_eq!(verify(&prog2, "", &limits(), &wd("s5")), Outcome::Timeout("run"));
    std::thread::sleep(Duration::from_millis(300));
    assert!(!host_has_cmdline(&format!("sleep {tag}1")), "a child survived the timeout kill");
}

#[test]
fn s6_fail_closed_when_setup_fails() {
    let d = wd("s6");
    let out = Command::new(JAIL)
        .env("TAZUP_JAIL_FORCE_SETUP_FAIL", "1")
        .args(["/bin/sh", "-c", "echo RAN"])
        .current_dir(&d)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(125));
    assert!(!String::from_utf8_lossy(&out.stdout).contains("RAN"), "program must not run");
}
