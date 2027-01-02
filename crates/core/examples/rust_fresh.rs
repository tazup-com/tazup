//! Fresh held-out Rust completion set (declared 2027-01-01 before any
//! mechanism work on it; see docs/rust-completion-tests.md "Set F").
//! Same protocol as rust_completion: 5 programs, 5 readings each, each
//! followed by a blank line, interleaved with preschool text. Every cut
//! is asserted to be a prefix of exactly one taught program, so a
//! perfect memorizer can score 10/10.
use tazup_core::{HybridModel, Model};

const PROGS: [&str; 5] = [
    "fn main() {\n    let y = 7 * 6;\n    println!(\"{}\", y);\n}\n",
    "fn square(n: u32) -> u32 {\n    n * n\n}\n",
    "fn main() {\n    let mut total = 0;\n    total += 5;\n    println!(\"{}\", total);\n}\n",
    "fn greet() {\n    println!(\"good morning\");\n}\n",
    "fn main() {\n    if 4 > 2 {\n        println!(\"yes\");\n    }\n}\n",
];
const CUTS: [&str; 10] = [
    "fn main() {\n    let y",
    "fn main() {\n    let y = 7 * 6;\n    println!(\"{}\"",
    "fn square",
    "fn square(n: u32) -> u32 {\n    n",
    "fn main() {\n    let mut",
    "fn main() {\n    let mut total = 0;\n    total += 5;\n",
    "fn greet",
    "fn greet() {\n    println!(\"good",
    "fn main() {\n    if",
    "fn main() {\n    if 4 > 2 {\n        println!(\"yes\");\n",
];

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
    for prefix in CUTS {
        let owners: Vec<&str> = PROGS.iter().copied().filter(|p| p.starts_with(prefix)).collect();
        assert_eq!(owners.len(), 1, "ambiguous cut {prefix:?}");
        let expect = &owners[0][prefix.len()..];
        let out = m.complete(prefix, expect.len() + 8);
        let ok = out == expect.trim_end();
        if ok { exact += 1; }
        println!("{} {:?} -> {:?}", if ok { "OK  " } else { "MISS" }, prefix, out);
    }
    println!("fresh exact {exact}/10 (bar >=8)");
}
