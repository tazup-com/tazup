//! Alphabet gap harness (docs/alphabet-tests.md). Fizzbuzz needs `%`, which the 63-symbol
//! alphabet cannot represent. Teach Set S + Set F + fizzbuzz together (Set F protocol, 5 readings),
//! then: exact completion from "fn fizz" and two mid cuts through `%`, and rustc compile + run of
//! the generated program against the expected output (1..15 with fizz/buzz/fizzbuzz).
use tazup_core::{HybridModel, Model};
use std::process::Command;

const FIZZ: &str = "fn fizz(n: u32) {\n    for i in 1..=n {\n        if i % 15 == 0 {\n            println!(\"fizzbuzz\");\n        } else if i % 3 == 0 {\n            println!(\"fizz\");\n        } else if i % 5 == 0 {\n            println!(\"buzz\");\n        } else {\n            println!(\"{}\", i);\n        }\n    }\n}\nfn main() {\n    fizz(15);\n}\n";
const OTHERS: [&str; 10] = [
    "fn max(a: i32, b: i32) -> i32 {\n    if a > b {\n        a\n    } else {\n        b\n    }\n}\nfn main() {\n    println!(\"{}\", max(4, 9));\n}\n",
    "fn total(n: u32) -> u32 {\n    let mut s = 0;\n    for i in 1..=n {\n        s += i;\n    }\n    s\n}\nfn main() {\n    println!(\"{}\", total(4));\n}\n",
    "fn fact(n: u64) -> u64 {\n    if n == 0 {\n        1\n    } else {\n        n * fact(n - 1)\n    }\n}\nfn main() {\n    println!(\"{}\", fact(5));\n}\n",
    "fn big(n: i32) -> bool {\n    n > 10\n}\nfn main() {\n    println!(\"{}\", big(12));\n}\n",
    "fn double(x: i32) -> i32 {\n    x * 2\n}\nfn main() {\n    println!(\"{}\", double(21));\n}\n",
    "fn main() {\n    let y = 7 * 6;\n    println!(\"{}\", y);\n}\n",
    "fn square(n: u32) -> u32 {\n    n * n\n}\n",
    "fn main() {\n    let mut total = 0;\n    total += 5;\n    println!(\"{}\", total);\n}\n",
    "fn greet() {\n    println!(\"good morning\");\n}\n",
    "fn main() {\n    if 4 > 2 {\n        println!(\"yes\");\n    }\n}\n",
];
const CUTS: [&str; 3] = [
    "fn fizz",
    "fn fizz(n: u32) {\n    for i in 1..=n {\n        if i %",
    "fn fizz(n: u32) {\n    for i in 1..=n {\n        if i % 15 == 0 {\n            println!(\"fizzbuzz\");\n        } else if i % 3",
];

fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
    let all: Vec<&str> = std::iter::once(FIZZ).chain(OTHERS.iter().copied()).collect();
    for round in 0..5 {
        for (i, p) in all.iter().enumerate() {
            m.learn("teacher", &format!("{p}\n"));
            if (round + i) % 2 == 0 { m.learn("teacher", "this is an apple. an apple is a fruit. "); }
        }
    }
    let mut exact = 0;
    for c in CUTS {
        let expect = &FIZZ[c.len()..];
        let out = m.complete(c, expect.len() + 8);
        let ok = out == expect.trim_end();
        if ok { exact += 1; }
        println!("{} {:?} -> {:?}", if ok { "OK  " } else { "MISS" }, c, &out[..out.len().min(70)]);
    }
    let src_text = format!("fn fizz{}\n", m.complete("fn fizz", FIZZ.len() + 8));
    let want: String = (1..=15).map(|i| if i % 15 == 0 { "fizzbuzz\n".to_string() } else if i % 3 == 0 { "fizz\n".into() } else if i % 5 == 0 { "buzz\n".into() } else { format!("{i}\n") }).collect();
    let dir = std::env::temp_dir().join(format!("tazup_alpha_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(dir.join("f.rs"), &src_text).unwrap();
    let verdict = match Command::new("rustc").arg(dir.join("f.rs")).arg("-o").arg(dir.join("f")).output() {
        Ok(o) if o.status.success() => {
            let got = String::from_utf8_lossy(&Command::new(dir.join("f")).output().unwrap().stdout).to_string();
            if got == want { "PASS".to_string() } else { format!("WRONG OUTPUT {:?}", &got[..got.len().min(40)]) }
        }
        Ok(o) => format!("COMPILE FAIL {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("")),
        Err(_) => "rustc missing".into(),
    };
    let _ = std::fs::remove_dir_all(&dir);
    println!("fizz rustc: {verdict}");
    println!("alphabet exact {exact}/3 | fizz rustc {}", if verdict == "PASS" { 1 } else { 0 });
}
