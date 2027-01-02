//! K1 (docs/capitals-design.md): programs that need capitals (Vec, String, Option/Some/None,
//! Result/Ok), taught with Set S + Set F + fizz in one brain (Set F protocol, 5 readings).
//! Exact completion on 10 unambiguous cuts, and rustc compile + run of each program generated
//! from its signature prefix.
use tazup_core::{HybridModel, Model};
use std::process::Command;

const CAPS: [(&str, &str, &str); 5] = [
    ("fn evens", "fn evens(n: u32) -> Vec<u32> {\n    let mut v = Vec::new();\n    for i in 0..n {\n        if i % 2 == 0 {\n            v.push(i);\n        }\n    }\n    v\n}\nfn main() {\n    println!(\"{:?}\", evens(7));\n}\n", "[0, 2, 4, 6]\n"),
    ("fn shout", "fn shout(s: &str) -> String {\n    let mut t = String::from(s);\n    t.push('!');\n    t\n}\nfn main() {\n    println!(\"{}\", shout(\"hey\"));\n}\n", "hey!\n"),
    ("fn first_even", "fn first_even(v: &[i32]) -> Option<i32> {\n    for x in v {\n        if x % 2 == 0 {\n            return Some(*x);\n        }\n    }\n    None\n}\nfn main() {\n    println!(\"{:?}\", first_even(&[3, 5, 8, 9]));\n}\n", "Some(8)\n"),
    ("fn half", "fn half(n: i32) -> Result<i32, String> {\n    if n % 2 == 0 {\n        Ok(n / 2)\n    } else {\n        Err(String::from(\"odd\"))\n    }\n}\nfn main() {\n    println!(\"{:?}\", half(10));\n}\n", "Ok(5)\n"),
    ("fn lengths", "fn lengths(words: Vec<&str>) -> Vec<usize> {\n    words.iter().map(|w| w.len()).collect()\n}\nfn main() {\n    println!(\"{:?}\", lengths(vec![\"a\", \"tazup\"]));\n}\n", "[1, 5]\n"),
];
const OTHERS: [&str; 11] = [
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
    "fn fizz(n: u32) {\n    for i in 1..=n {\n        if i % 15 == 0 {\n            println!(\"fizzbuzz\");\n        } else if i % 3 == 0 {\n            println!(\"fizz\");\n        } else if i % 5 == 0 {\n            println!(\"buzz\");\n        } else {\n            println!(\"{}\", i);\n        }\n    }\n}\nfn main() {\n    fizz(15);\n}\n",
];
const CUTS: [&str; 10] = [
    "fn evens", "fn evens(n: u32) -> Vec<u32> {\n    let mut v =",
    "fn shout", "fn shout(s: &str) -> String {\n    let mut t =",
    "fn first_even", "fn first_even(v: &[i32]) -> Option<i32> {\n    for x in v {\n        if x % 2 == 0 {\n            return",
    "fn half", "fn half(n: i32) -> Result<i32, String> {\n    if n % 2 == 0 {\n       ",
    "fn lengths", "fn lengths(words: Vec<&str>) -> Vec<usize> {\n    words.iter().map(|w| w.len()).collect()\n}\nfn main() {\n    println!(\"{:?}\", lengths(",
];

fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
    let all: Vec<&str> = CAPS.iter().map(|c| c.1).chain(OTHERS.iter().copied()).collect();
    for round in 0..5 {
        for (i, p) in all.iter().enumerate() {
            m.learn("teacher", &format!("{p}\n"));
            if (round + i) % 2 == 0 { m.learn("teacher", "this is an apple. an apple is a fruit. "); }
        }
    }
    let mut exact = 0;
    for c in CUTS {
        let owners: Vec<&&str> = all.iter().filter(|p| p.starts_with(c)).collect();
        assert_eq!(owners.len(), 1, "ambiguous cut {c:?}");
        let expect = &owners[0][c.len()..];
        let out = m.complete(c, expect.len() + 8);
        let ok = out == expect.trim_end();
        if ok { exact += 1; }
        println!("{} {:?} -> {:?}", if ok { "OK  " } else { "MISS" }, c, &out[..out.len().min(60)]);
    }
    let dir = std::env::temp_dir().join(format!("tazup_caps_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut rustc_ok = 0;
    for (i, (sig, prog, want)) in CAPS.iter().enumerate() {
        let src = format!("{sig}{}\n", m.complete(sig, prog.len() + 8));
        let (s, b) = (dir.join(format!("c{i}.rs")), dir.join(format!("c{i}")));
        std::fs::write(&s, &src).unwrap();
        let v = match Command::new("rustc").arg(&s).arg("-o").arg(&b).output() {
            Ok(o) if o.status.success() => {
                let got = String::from_utf8_lossy(&Command::new(&b).output().unwrap().stdout).to_string();
                if got == *want { rustc_ok += 1; "PASS".to_string() } else { format!("WRONG {got:?}") }
            }
            Ok(o) => format!("COMPILE FAIL {}", String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("")),
            Err(_) => "rustc missing".into(),
        };
        println!("rustc {sig}: {v}");
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!("capitals exact {exact}/10 | capitals rustc {rustc_ok}/5");
}
