//! Held-out inflection harness (docs/inflection-backoff-tests.md), written with the bars, before
//! any brain change. Same protocol as `preschool`: dense dirty history that mentions the people,
//! then clean lessons taught once, in which each verb appears only in its -s form. The questions
//! ask with the base form. Different people, verbs and answers from preschool, so preschool is
//! not the only evidence.
use tazup_core::{HybridModel, Model};
fn words(s: &str) -> Vec<&str> { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect() }
fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. tazup is a movement to raise an ai on devices people provision, for the benefit of all life. talk to me and watch me learn. ");
    let dirty = "good morning everyone. sara what time is it. tom is at school today. \
        people talk about sports and music and food and weather. \
        lorem ipsum dolor sit amet consectetur adipiscing elit. good morning good morning. ";
    for _ in 0..30 { m.learn("chat", dirty); }
    let lessons = [
        "sara plays chess. sara reads books. ",
        "tom drinks tea. tom visits paris. ",
    ];
    for l in lessons { m.learn("teacher", l); }
    let qa = [
        ("what does sara play", "chess"),
        ("what does sara read", "books"),
        ("what does tom drink", "tea"),
        ("what does tom visit", "paris"),
    ];
    let mut score = 0;
    for (q, expect) in qa {
        let a = m.generate(q, 100);
        let first_answer = a.split(|c| c == '.' || c == '\n').next().unwrap_or("");
        let ok = words(first_answer).iter().any(|w| *w == expect);
        if ok { score += 1; }
        println!("{q:?} -> {a:?} expect-contains {expect} {}", if ok {"OK"} else {"MISS"});
    }
    println!("inflection held-out {score}/4 (first-answer scoring)");
}
