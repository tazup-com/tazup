//! `tazup-teacher local <tasks-dir> [readings] [budget]`: in-process run on a fresh brain.
//! Each task's reference is read `readings` times (default 1), then the verified loop runs with
//! `budget` attempts per task (default 3). Prints one public JSON line per attempt and a summary.
//! The API-backed mode (live brain via /complete + machine-token /lesson) is not in v0.
use std::path::PathBuf;
use tazup_core::HybridModel;
use tazup_teacher::{load_tasks, InProcess, Limits, Student, Teacher};

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 || args[1] != "local" {
        eprintln!("usage: tazup-teacher local <tasks-dir> [readings] [budget]");
        return std::process::ExitCode::from(2);
    }
    let tasks = match load_tasks(&PathBuf::from(&args[2])) {
        Ok(t) => t,
        Err(e) => { eprintln!("error: {e}"); return std::process::ExitCode::from(1); }
    };
    let readings: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let budget: usize = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(3);
    let mut student = InProcess::new(HybridModel::new());
    for _ in 0..readings {
        for t in &tasks { if let Some(r) = &t.reference { student.reread_reference(r); } }
    }
    let mut teacher = Teacher::new(Limits::default(), std::env::temp_dir().join("tazup-teacher"));
    let mut passed = 0;
    for t in &tasks { if teacher.run_task(&mut student, t, budget) { passed += 1; } }
    for a in &teacher.log { println!("{}", a.json()); }
    eprintln!("summary: {passed}/{} tasks PASS, {} attempts, {} compiles in the last hour (cap {})",
        tasks.len(), teacher.log.len(), teacher.compiles_last_hour(), teacher.limits.max_compiles_per_hour);
    std::process::ExitCode::SUCCESS
}
