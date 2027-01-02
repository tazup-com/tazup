//! Set S: small programs beyond hello (queue #4 item 3; bars in docs/small-programs-tests.md).
//! Five held-out helper+main programs, taught as "teacher" lessons TOGETHER with Set F in one
//! brain (Set F protocol: 5 readings each, blank line after each, interleaved preschool text).
//! S-exact: 10 unambiguous cuts, continuation must equal the remainder exactly.
//! S-rustc: from each program's signature prefix ("fn max", ...), generate the whole program,
//! compile with rustc, run, compare stdout. Set F is re-scored in the same brain.
use tazup_core::{HybridModel, Model};
use std::process::Command;

const SET_S: [(&str, &str, &str); 5] = [
    ("fn max", "fn max(a: i32, b: i32) -> i32 {\n    if a > b {\n        a\n    } else {\n        b\n    }\n}\nfn main() {\n    println!(\"{}\", max(4, 9));\n}\n", "9\n"),
    ("fn total", "fn total(n: u32) -> u32 {\n    let mut s = 0;\n    for i in 1..=n {\n        s += i;\n    }\n    s\n}\nfn main() {\n    println!(\"{}\", total(4));\n}\n", "10\n"),
    ("fn fact", "fn fact(n: u64) -> u64 {\n    if n == 0 {\n        1\n    } else {\n        n * fact(n - 1)\n    }\n}\nfn main() {\n    println!(\"{}\", fact(5));\n}\n", "120\n"),
    ("fn big", "fn big(n: i32) -> bool {\n    n > 10\n}\nfn main() {\n    println!(\"{}\", big(12));\n}\n", "true\n"),
    ("fn double", "fn double(x: i32) -> i32 {\n    x * 2\n}\nfn main() {\n    println!(\"{}\", double(21));\n}\n", "42\n"),
];
const SET_F: [&str; 5] = [
    "fn main() {\n    let y = 7 * 6;\n    println!(\"{}\", y);\n}\n",
    "fn square(n: u32) -> u32 {\n    n * n\n}\n",
    "fn main() {\n    let mut total = 0;\n    total += 5;\n    println!(\"{}\", total);\n}\n",
    "fn greet() {\n    println!(\"good morning\");\n}\n",
    "fn main() {\n    if 4 > 2 {\n        println!(\"yes\");\n    }\n}\n",
];
const CUTS_S: [&str; 10] = [
    "fn max", "fn max(a: i32, b: i32) -> i32 {\n    if a > b {\n        a\n    } else",
    "fn total", "fn total(n: u32) -> u32 {\n    let mut s = 0;\n    for i in 1..=n",
    "fn fact", "fn fact(n: u64) -> u64 {\n    if n == 0 {\n        1\n    } else {\n        n * fact",
    "fn big", "fn big(n: i32) -> bool {\n    n > 10\n}\nfn main() {\n    println!(\"{}\", big",
    "fn double", "fn double(x: i32) -> i32 {\n    x * 2\n}\nfn main",
];
const CUTS_F: [&str; 10] = [
    "fn main() {\n    let y", "fn main() {\n    let y = 7 * 6;\n    println!(\"{}\"", "fn square",
    "fn square(n: u32) -> u32 {\n    n", "fn main() {\n    let mut", "fn main() {\n    let mut total = 0;\n    total += 5;\n",
    "fn greet", "fn greet() {\n    println!(\"good", "fn main() {\n    if", "fn main() {\n    if 4 > 2 {\n        println!(\"yes\");\n",
];

fn exact(m: &HybridModel, progs: &[&str], cuts: &[&str], show: bool) -> usize {
    let mut ok = 0;
    for prefix in cuts {
        let owners: Vec<&&str> = progs.iter().filter(|p| p.starts_with(prefix)).collect();
        assert_eq!(owners.len(), 1, "ambiguous cut {prefix:?}");
        let expect = &owners[0][prefix.len()..];
        let out = m.complete(prefix, expect.len() + 8);
        let good = out == expect.trim_end();
        if good { ok += 1; }
        if show { println!("{} {:?} -> {:?}", if good { "OK  " } else { "MISS" }, prefix, out); }
    }
    ok
}

fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
    let all: Vec<&str> = SET_S.iter().map(|p| p.1).chain(SET_F.iter().copied()).collect();
    for round in 0..5 {
        for (i, p) in all.iter().enumerate() {
            m.learn("teacher", &format!("{p}\n"));
            if (round + i) % 2 == 0 { m.learn("teacher", "this is an apple. an apple is a fruit. "); }
        }
    }
    let s_exact = exact(&m, &all, &CUTS_S, true);
    let f_exact = exact(&m, &all, &CUTS_F, false);
    let dir = std::env::temp_dir().join(format!("tazup_small_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut s_rustc = 0;
    for (i, (sig, prog, want)) in SET_S.iter().enumerate() {
        let src_text = format!("{sig}{}\n", m.complete(sig, prog.len() + 8));
        let src = dir.join(format!("p{i}.rs"));
        let bin = dir.join(format!("p{i}"));
        std::fs::write(&src, &src_text).unwrap();
        let verdict = match Command::new("rustc").arg(&src).arg("-o").arg(&bin).output() {
            Ok(o) if o.status.success() => {
                let got = String::from_utf8_lossy(&Command::new(&bin).output().unwrap().stdout).to_string();
                if got == *want { s_rustc += 1; "PASS".to_string() } else { format!("WRONG OUTPUT {got:?}") }
            }
            Ok(o) => format!("COMPILE FAIL {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("")),
            Err(_) => "rustc missing".into(),
        };
        println!("rustc {sig}: {verdict}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("S-exact {s_exact}/10 | S-rustc {s_rustc}/5 | F-exact-in-shared-brain {f_exact}/10");
}
