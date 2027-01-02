//! Rust program completion harness (bars declared before results,
//! see docs/rust-completion-tests.md). Teach 5 tiny lowercase Rust
//! programs, 5 readings each, interleaved with preschool chatter.
//! Quiz: 10 prefixes cut at word/punct/line boundaries; score exact
//! byte match of the continuation up to program end. Then rustc-verify
//! the hello-world completion (if rustc is on PATH).
use tazup_core::{HybridModel, Model};
use std::process::Command;

const PROGS: [&str; 5] = [
    "fn main() {\n    println!(\"hello, world!\");\n}\n",
    "fn main() {\n    let x = 2 + 3;\n    println!(\"{}\", x);\n}\n",
    "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
    "fn main() {\n    for i in 0..3 {\n        println!(\"{}\", i);\n    }\n}\n",
    "fn main() {\n    let name = \"tazup\";\n    println!(\"hi {}\", name);\n}\n",
];
// (program index, prefix length in chars)
fn cuts() -> Vec<(usize, &'static str)> {
    vec![
        (0, "fn main() {\n    println!(\"hello, world"),
        (0, "fn main() {\n    println"),
        (0, "fn main"),
        (1, "fn main() {\n    let x = 2 + 3"),
        (1, "fn main() {\n    let x"),
        (2, "fn add(a: i32, b: i32) -> i32 {\n    a + b"),
        (2, "fn add(a: i32"),
        (3, "fn main() {\n    for i in 0..3 {\n        println!(\"{}\", i);\n"),
        (4, "fn main() {\n    let name = \"tazup\""),
        (4, "fn main() {\n    let name = \"tazup\";\n    println!(\"hi {}\", name"),
    ]
}

fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
    for round in 0..5 {
        for (i, p) in PROGS.iter().enumerate() {
            m.learn("teacher", &format!("{p}\n"));
            if (round + i) % 2 == 0 { m.learn("teacher", "this is an apple. an apple is a fruit. "); }
        }
    }
    let mut exact = 0;
    let mut hello_out = String::new();
    for (pi, prefix) in cuts() {
        let expect = &PROGS[pi][prefix.len()..];
        let out = m.complete(prefix, expect.len() + 8);
        let ok = out.starts_with(expect.trim_end());
        if ok { exact += 1; }
        if pi == 0 && prefix.ends_with("world") { hello_out = format!("{prefix}{out}"); }
        println!("{} {:?} -> {:?}", if ok {"OK  "} else {"MISS"}, prefix, out);
    }
    println!("exact {exact}/10 (bar >=8)");
    // rustc verification of the completed hello world.
    let dir = std::env::temp_dir().join("tazup_rc");
    let _ = std::fs::create_dir_all(&dir);
    let src = dir.join("hello.rs");
    std::fs::write(&src, &hello_out).unwrap();
    let bin = dir.join("hello");
    match Command::new("rustc").arg(&src).arg("-o").arg(&bin).output() {
        Ok(o) if o.status.success() => {
            let run = Command::new(&bin).output().unwrap();
            let printed = String::from_utf8_lossy(&run.stdout);
            let ok = printed == "hello, world!\n";
            println!("rustc: compiled, printed {printed:?} {}", if ok {"PASS"} else {"FAIL"});
        }
        Ok(o) => println!("rustc: compile FAIL: {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("")),
        Err(_) => println!("rustc: not on PATH, skipped"),
    }
    // Surprise regression probe: held-out English after code teaching.
    println!("surprise held-out english: {:.4}", m.surprise("the river runs to the sea and people fish the waters. "));
}
