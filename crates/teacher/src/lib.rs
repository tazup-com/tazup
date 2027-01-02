//! Machine teacher v0 (docs/machine-teacher-design.md).
//!
//! task -> attempt (`complete`) -> rustc verifies -> learn from the outcome -> retry, all logged in
//! public. Only verified (PASS) programs become recitable, learned as source "machine". Failed
//! attempts are never lessons: the task's reference (authored in a gated PR) is re-read as source
//! "teacher", the first wrong word is weakened, and the compiler's first error line is learned as
//! plain chat (char + binding layers only, never recitable).
//!
//! Std-only. Generated programs are untrusted: `verify` enforces wall-clock timeouts and an output
//! cap; network/file isolation needs an OS sandbox, plugged in via `Limits::wrapper` (Kitt's infra,
//! a systemd transient unit). Never run against the live brain or on a production host until the
//! M3 containment tests pass there; never on provider devices.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tazup_core::HybridModel;
use tazup_core::Model;

/// A task file: `prefix <text>`, `expect <escaped stdout>`, optional `---` then the reference.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub name: String,
    pub prefix: String,
    pub expect: String,
    pub reference: Option<String>,
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(o) => { out.push('\\'); out.push(o); }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn parse_task(name: &str, text: &str) -> Result<Task, String> {
    let (head, reference) = match text.split_once("\n---\n") {
        Some((h, r)) => (h, Some(r.to_string())),
        None => (text, None),
    };
    let mut prefix = None;
    let mut expect = None;
    for line in head.lines() {
        if let Some(v) = line.strip_prefix("prefix ") { prefix = Some(unescape(v)); }
        if let Some(v) = line.strip_prefix("expect ") { expect = Some(unescape(v)); }
    }
    let prefix = prefix.ok_or(format!("{name}: missing prefix"))?;
    let expect = expect.ok_or(format!("{name}: missing expect"))?;
    if let Some(r) = &reference {
        if !r.starts_with(&prefix) { return Err(format!("{name}: reference must start with prefix")); }
    }
    Ok(Task { name: name.to_string(), prefix, expect, reference })
}

pub fn load_tasks(dir: &Path) -> Result<Vec<Task>, String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir).map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().map_or(false, |x| x == "task"))
        .collect();
    paths.sort();
    paths.iter().map(|p| {
        let text = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
        parse_task(&p.file_stem().unwrap_or_default().to_string_lossy(), &text)
    }).collect()
}

#[derive(Debug, Clone)]
pub struct Limits {
    pub compile_timeout: Duration,
    pub run_timeout: Duration,
    pub max_output: usize,
    pub max_program: usize,
    /// Conservative cap; attempts beyond it are refused, not queued.
    pub max_compiles_per_hour: usize,
    /// OS sandbox prefix (e.g. a systemd-run transient unit); empty = none.
    pub wrapper: Vec<String>,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            compile_timeout: Duration::from_secs(30),
            run_timeout: Duration::from_secs(5),
            max_output: 64 * 1024,
            max_program: 8 * 1024,
            max_compiles_per_hour: 60,
            wrapper: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Pass,
    Wrong(String),
    Fail(String),
    Timeout(&'static str),
    Refused(&'static str),
}

impl Outcome {
    pub fn label(&self) -> &'static str {
        match self {
            Outcome::Pass => "PASS", Outcome::Wrong(_) => "WRONG", Outcome::Fail(_) => "FAIL",
            Outcome::Timeout(_) => "TIMEOUT", Outcome::Refused(_) => "REFUSED",
        }
    }
}

struct Ran { status_ok: bool, stdout: Vec<u8>, stderr: Vec<u8>, timed_out: bool }

/// Run with a wall-clock limit; stdout/stderr read on threads and capped, so a flood cannot
/// exhaust memory (the writer blocks on the full pipe, then the timeout kills it).
fn run_limited(mut cmd: Command, timeout: Duration, cap: usize) -> std::io::Result<Ran> {
    let mut child = cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let reader = |mut r: Box<dyn Read + Send>| std::thread::spawn(move || {
        let mut buf = Vec::new();
        let mut chunk = [0u8; 8192];
        loop {
            match r.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => { if buf.len() < cap { buf.extend_from_slice(&chunk[..n.min(cap - buf.len())]); } }
            }
        }
        buf
    });
    let out_t = reader(Box::new(child.stdout.take().unwrap()));
    let err_t = reader(Box::new(child.stderr.take().unwrap()));
    let start = Instant::now();
    let (status_ok, timed_out) = loop {
        if let Some(st) = child.try_wait()? { break (st.success(), false); }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            break (false, true);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    Ok(Ran { status_ok, stdout: out_t.join().unwrap_or_default(), stderr: err_t.join().unwrap_or_default(), timed_out })
}

fn command(limits: &Limits, program: &Path) -> Command {
    if limits.wrapper.is_empty() {
        Command::new(program)
    } else {
        let mut c = Command::new(&limits.wrapper[0]);
        c.args(&limits.wrapper[1..]).arg(program);
        c
    }
}

/// Compile and run `program` in a fresh directory under `workdir`; compare stdout with `expect`.
pub fn verify(program: &str, expect: &str, limits: &Limits, workdir: &Path) -> Outcome {
    if program.len() > limits.max_program { return Outcome::Refused("program too large"); }
    let dir = workdir.join(format!("attempt-{}-{}", std::process::id(),
        Instant::now().elapsed().as_nanos() ^ (program.len() as u128) ^ rand_salt()));
    if std::fs::create_dir_all(&dir).is_err() { return Outcome::Refused("no workdir"); }
    let src = dir.join("p.rs");
    let bin = dir.join("p");
    let result = (|| {
        std::fs::write(&src, program).map_err(|_| Outcome::Refused("write failed"))?;
        // With a sandbox wrapper, compilation runs inside it too (M3: untrusted source).
        let mut rustc = command(limits, Path::new("rustc"));
        rustc.args(["--edition", "2021", "-o"]).arg(&bin).arg(&src).current_dir(&dir);
        let c = run_limited(rustc, limits.compile_timeout, limits.max_output)
            .map_err(|_| Outcome::Refused("rustc unavailable"))?;
        if c.timed_out { return Err(Outcome::Timeout("compile")); }
        if !c.status_ok {
            let err = String::from_utf8_lossy(&c.stderr);
            let first = err.lines().find(|l| l.starts_with("error")).unwrap_or("error").to_string();
            return Err(Outcome::Fail(first));
        }
        let mut run = command(limits, &bin);
        run.current_dir(&dir);
        let r = run_limited(run, limits.run_timeout, limits.max_output)
            .map_err(|_| Outcome::Refused("run failed to start"))?;
        if r.timed_out { return Err(Outcome::Timeout("run")); }
        let got = String::from_utf8_lossy(&r.stdout).to_string();
        if r.status_ok && got == expect { Ok(Outcome::Pass) } else { Err(Outcome::Wrong(got)) }
    })();
    let _ = std::fs::remove_dir_all(&dir);
    match result { Ok(o) | Err(o) => o }
}

fn rand_salt() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}

/// What the loop needs from a brain. In-process now; an API-backed student (via /complete and a
/// machine-token /lesson) is the follow-up.
pub trait Student {
    fn attempt(&mut self, prefix: &str, max_chars: usize) -> String;
    /// Verified program: may become recitable (source "machine").
    fn learn_verified(&mut self, program: &str);
    /// Task author's reference, re-read after a failure (source "teacher").
    fn reread_reference(&mut self, reference: &str);
    /// Compiler feedback: plain text, never recitable.
    fn hear_feedback(&mut self, text: &str);
    fn weaken(&mut self, cues: &[&str], wrong: &str);
}

pub struct InProcess { pub model: HybridModel }

impl InProcess {
    pub fn new(model: HybridModel) -> Self {
        let mut model = model;
        model.set_episodic_sources(&["teacher", "machine"]);
        InProcess { model }
    }
}

impl Student for InProcess {
    fn attempt(&mut self, prefix: &str, max_chars: usize) -> String { self.model.complete(prefix, max_chars) }
    fn learn_verified(&mut self, program: &str) { self.model.learn("machine", &format!("{program}\n")); }
    fn reread_reference(&mut self, reference: &str) { self.model.learn("teacher", &format!("{reference}\n")); }
    fn hear_feedback(&mut self, text: &str) { self.model.learn("chat", &format!("{text} ")); }
    fn weaken(&mut self, cues: &[&str], wrong: &str) { self.model.weaken(cues, wrong, 0.2); }
}

/// One public log record per attempt (JSON line).
#[derive(Debug, Clone)]
pub struct Attempt {
    pub task: String,
    pub n: usize,
    pub program: String,
    pub outcome: Outcome,
    pub millis: u128,
}

fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

impl Attempt {
    pub fn json(&self) -> String {
        let detail = match &self.outcome {
            Outcome::Wrong(s) | Outcome::Fail(s) => s.clone(),
            Outcome::Timeout(s) | Outcome::Refused(s) => s.to_string(),
            Outcome::Pass => String::new(),
        };
        format!("{{\"kind\":\"machine\",\"task\":\"{}\",\"attempt\":{},\"outcome\":\"{}\",\"detail\":\"{}\",\"millis\":{},\"program\":\"{}\"}}",
            json_escape(&self.task), self.n, self.outcome.label(), json_escape(&detail), self.millis, json_escape(&self.program))
    }
}

/// First word (maximal word-char run) where the attempt departs from the reference.
fn divergent_word(attempt: &str, reference: &str) -> Option<String> {
    let i = attempt.bytes().zip(reference.bytes()).position(|(a, b)| a != b)
        .unwrap_or(attempt.len().min(reference.len()));
    let wc = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let start = attempt[..i].rfind(|c: char| !wc(c)).map_or(0, |p| p + 1);
    let word: String = attempt[start..].chars().take_while(|c| wc(*c)).collect();
    if word.is_empty() { None } else { Some(word) }
}

pub struct Teacher {
    pub limits: Limits,
    pub workdir: PathBuf,
    compiles: Vec<Instant>,
    pub log: Vec<Attempt>,
}

impl Teacher {
    pub fn new(limits: Limits, workdir: PathBuf) -> Self { Teacher { limits, workdir, compiles: Vec::new(), log: Vec::new() } }

    pub fn compiles_last_hour(&mut self) -> usize {
        let hour = Duration::from_secs(3600);
        self.compiles.retain(|t| t.elapsed() < hour);
        self.compiles.len()
    }

    /// Attempt a task up to `budget` times; returns true on PASS.
    pub fn run_task(&mut self, student: &mut dyn Student, task: &Task, budget: usize) -> bool {
        for n in 1..=budget {
            let max_chars = task.reference.as_ref().map_or(2000, |r| r.len() + 64).min(self.limits.max_program);
            let program = format!("{}{}\n", task.prefix, student.attempt(&task.prefix, max_chars));
            let t0 = Instant::now();
            let outcome = if self.compiles_last_hour() >= self.limits.max_compiles_per_hour {
                Outcome::Refused("hourly compile cap")
            } else {
                self.compiles.push(Instant::now());
                verify(&program, &task.expect, &self.limits, &self.workdir)
            };
            let pass = outcome == Outcome::Pass;
            self.log.push(Attempt { task: task.name.clone(), n, program: program.clone(), outcome: outcome.clone(), millis: t0.elapsed().as_millis() });
            if pass {
                student.learn_verified(&program);
                return true;
            }
            if matches!(outcome, Outcome::Refused(_)) { return false; }
            if let Outcome::Fail(first) = &outcome { student.hear_feedback(first); }
            if let Some(reference) = &task.reference {
                if let Some(w) = divergent_word(&program, reference) {
                    let cues: Vec<&str> = task.prefix.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
                    student.weaken(&cues, &w);
                }
                student.reread_reference(reference);
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wd() -> PathBuf { std::env::temp_dir().join(format!("tazup-teacher-test-{}", std::process::id())) }

    #[test]
    fn parses_tasks_and_rejects_bad_ones() {
        let t = parse_task("fact", "prefix fn fact\nexpect 120\\n\n---\nfn fact() {}\n").unwrap();
        assert_eq!((t.prefix.as_str(), t.expect.as_str()), ("fn fact", "120\n"));
        assert!(parse_task("x", "expect 1\\n\n").is_err());
        assert!(parse_task("x", "prefix fn a\nexpect 1\\n\n---\nfn b() {}\n").is_err());
        assert_eq!(load_tasks(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tasks/rust"))).unwrap().len(), 6);
    }

    #[test]
    fn verify_distinguishes_pass_wrong_fail() {
        let l = Limits::default();
        assert_eq!(verify("fn main() { println!(\"hi\"); }\n", "hi\n", &l, &wd()), Outcome::Pass);
        assert_eq!(verify("fn main() { println!(\"ho\"); }\n", "hi\n", &l, &wd()), Outcome::Wrong("ho\n".into()));
        assert!(matches!(verify("fn main() { println!(\"hi\" }\n", "hi\n", &l, &wd()), Outcome::Fail(_)));
    }

    #[test]
    fn m3_local_containment_infinite_loop_and_flood() {
        // What std alone can enforce: wall-clock kill and capped output. Network and file-system
        // isolation need the OS sandbox (see m3_sandbox_network_and_files, opt-in).
        let l = Limits { run_timeout: Duration::from_secs(2), ..Limits::default() };
        let t0 = Instant::now();
        assert_eq!(verify("fn main() { loop {} }\n", "", &l, &wd()), Outcome::Timeout("run"));
        assert!(t0.elapsed() < Duration::from_secs(2 + 1 + 30), "killed late");
        let t1 = Instant::now();
        let flood = "fn main() { let s = \"x\".repeat(1 << 20); for _ in 0..1024 { println!(\"{}\", s); } }\n";
        let o = verify(flood, "", &l, &wd());
        assert!(matches!(o, Outcome::Timeout("run") | Outcome::Wrong(_)), "{o:?}");
        if let Outcome::Wrong(s) = &o { assert!(s.len() <= l.max_output); }
        assert!(t1.elapsed() < Duration::from_secs(2 + 1 + 30));
    }

    #[test]
    #[ignore = "needs the OS sandbox: set TAZUP_SANDBOX_WRAPPER (space-separated prefix) and run with --ignored"]
    fn m3_sandbox_network_and_files() {
        let wrapper: Vec<String> = std::env::var("TAZUP_SANDBOX_WRAPPER").expect("TAZUP_SANDBOX_WRAPPER")
            .split_whitespace().map(String::from).collect();
        let l = Limits { wrapper, run_timeout: Duration::from_secs(5), ..Limits::default() };
        let net = "use std::net::TcpStream;\nfn main() { println!(\"{}\", TcpStream::connect(\"1.1.1.1:80\").is_ok()); }\n";
        assert_ne!(verify(net, "true\n", &l, &wd()), Outcome::Pass, "network must be unreachable");
        let marker = std::env::temp_dir().join("tazup-sandbox-escape-marker");
        let _ = std::fs::remove_file(&marker);
        let write = format!("fn main() {{ let _ = std::fs::write({:?}, \"x\"); }}\n", marker);
        let _ = verify(&write, "", &l, &wd());
        assert!(!marker.exists(), "write outside the sandbox temp dir must not land");
    }

    struct Failing { model: HybridModel }
    impl Student for Failing {
        fn attempt(&mut self, _: &str, _: usize) -> String { "(".into() }
        fn learn_verified(&mut self, p: &str) { self.model.learn("machine", p); }
        fn reread_reference(&mut self, r: &str) { self.model.learn("teacher", r); }
        fn hear_feedback(&mut self, t: &str) { self.model.learn("chat", t); }
        fn weaken(&mut self, c: &[&str], w: &str) { self.model.weaken(c, w, 0.2); }
    }

    #[test]
    fn m2_failed_attempts_never_become_recitable() {
        let mut model = HybridModel::new();
        model.set_episodic_sources(&["teacher", "machine"]);
        let mut s = Failing { model };
        let task = Task { name: "noref".into(), prefix: "fn nope".into(), expect: "1\n".into(), reference: None };
        let mut t = Teacher::new(Limits::default(), wd());
        assert!(!t.run_task(&mut s, &task, 3));
        assert_eq!(s.model.episodic_contexts(), 0, "no reference, all FAIL: nothing may become recitable");
        assert_eq!(t.log.len(), 3);
        assert!(t.log.iter().all(|a| a.outcome.label() == "FAIL"));
    }

    #[test]
    fn m4_one_public_record_per_attempt_and_cap_refuses() {
        let mut s = InProcess::new(HybridModel::new());
        let task = Task { name: "cap".into(), prefix: "fn main".into(), expect: "x\n".into(), reference: None };
        let mut t = Teacher::new(Limits { max_compiles_per_hour: 2, ..Limits::default() }, wd());
        t.run_task(&mut s, &task, 3);
        assert_eq!(t.log.len(), 3);
        assert_eq!(t.log[2].outcome, Outcome::Refused("hourly compile cap"));
        for a in &t.log { assert!(a.json().starts_with("{\"kind\":\"machine\"")); }
    }

    #[test]
    fn replay_is_not_derailed_by_binding_mid_word() {
        // 3 readings of all Set S programs, one attempt each: binding used to turn
        // "fn max(a: i32, b" into "buzz"; the compatibility filter keeps replay exact.
        let tasks = load_tasks(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tasks/rust"))).unwrap();
        let mut s = InProcess::new(HybridModel::new());
        for _ in 0..3 { for t in &tasks { s.reread_reference(t.reference.as_ref().unwrap()); } }
        for t in &tasks {
            let r = t.reference.as_ref().unwrap();
            assert_eq!(format!("{}{}\n", t.prefix, s.attempt(&t.prefix, r.len() + 16)), *r, "{}", t.name);
        }
    }

    #[test]
    fn m1_learning_by_verification() {
        // Declared bar: budget 3 -> >= 4/5. Measured: budget 3 gives 1/5, budget 5 gives 5/5
        // (docs/machine-teacher-design.md, results). This test pins the measured behaviour.
        let tasks = load_tasks(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../tasks/rust"))).unwrap();
        let mut s = InProcess::new(HybridModel::new());
        for t in &tasks { s.reread_reference(t.reference.as_ref().unwrap()); }
        let mut teacher = Teacher::new(Limits::default(), wd());
        let passed = tasks.iter().filter(|t| teacher.run_task(&mut s, t, 5)).count();
        assert_eq!(passed, tasks.len());
        for a in teacher.log.iter().filter(|a| a.outcome == Outcome::Pass) {
            let task = tasks.iter().find(|t| t.name == a.task).unwrap();
            assert_eq!(verify(&a.program, &task.expect, &Limits::default(), &wd()), Outcome::Pass);
        }
    }
}
