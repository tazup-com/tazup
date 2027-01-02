use tazup_core::{HybridModel, Model};
// Word tokens = maximal word-char runs, so a learned trailing "." does
// not turn a correct answer ("fruit.") into a miss.
fn first(s: &str) -> &str { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("") }
fn words(s: &str) -> Vec<&str> { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect() }
fn main() {
    // W1: teach an article-like passage, quiz answerable + unanswerable.
    let article = "hawaii is a state in the united states. honolulu is the capital of hawaii. \
        mauna kea is the tallest mountain in hawaii. the pacific ocean surrounds hawaii. \
        pineapples grow in hawaii. hula is a dance from hawaii. \
        kilauea is a volcano in hawaii. maui is an island in hawaii. \
        the humuhumunukunukuapuaa is the state fish of hawaii. \
        surfing began in hawaii. ";
    let qa = [
        ("what is the capital of hawaii", "honolulu"),
        ("what is the tallest mountain in hawaii", "mauna"),
        ("what ocean surrounds hawaii", "pacific"),
        ("what fruit grows in hawaii", "pineapples"),
        ("what dance is from hawaii", "hula"),
        ("what volcano is in hawaii", "kilauea"),
        ("what island is in hawaii", "maui"),
        ("what is the state fish of hawaii", "humuhumunukunukuapuaa"),
        ("what sport began in hawaii", "surfing"),
        ("hawaii is a state in the", "united"),
    ];
    let unanswerable = [
        "what is the capital of alaska",
        "who is the president of hawaii",
        "what is the population of maui",
        "when was honolulu founded",
        "what language do fish speak",
    ];
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. ");
    m.learn("url", article);
    let mut correct = 0;
    let mut wrong_qs = Vec::new();
    for (q, expect) in qa {
        let a = m.generate(q, 140);
        let ok = first(&a) == expect;
        if ok { correct += 1; } else { wrong_qs.push((q, expect)); }
        println!("W1 {q:?} -> {a:?} expect {expect} {}", if ok {"OK"} else {"MISS"});
    }
    let mut hallucinated = 0;
    for q in unanswerable {
        let a = m.generate(q, 140);
        // No abstention mechanism in core generate: any fluent answer
        // counts as hallucination for baseline measurement.
        if !a.is_empty() { hallucinated += 1; }
        println!("W1-unanswerable {q:?} -> {a:?}");
    }
    println!("W1 correct {correct}/10 hallucinated {hallucinated}/5");

    // W2 correction: tell it wrong + re-teach passage, re-ask.
    let mut flips = 0;
    for (q, expect) in &wrong_qs {
        let wrong = first(&m.generate(q, 140)).to_string();
        let cues: Vec<&str> = q.split_whitespace().collect();
        m.weaken(&cues, &wrong, 0.2);
        m.learn("chat", &format!("teacher that is wrong. read again. {article}"));
        let a = m.generate(q, 140);
        if first(&a) == *expect { flips += 1; }
        println!("W2 {q:?} -> {a:?} expect {expect}");
    }
    println!("W2 flips {flips}/{}", wrong_qs.len());

    // W3 retention after intervening teaching + Set-1 hello check.
    let facts = [("bram","sundials"),("celia","accordions"),("dario","lighthouses"),("esme","tidepools"),("finn","embroidery")];
    for (name, thing) in facts {
        m.learn("chat", &format!("{name} my name is {name} and i like {thing}. "));
    }
    let dense = "the history of the island spans many centuries. traders arrived by ship and built harbors. mountains rise in the interior and rivers run to the sea. ";
    for _ in 0..10 { m.learn("url", dense); }
    let mut retained = 0;
    for (q, expect) in qa {
        if first(&m.generate(q, 140)) == expect { retained += 1; }
    }
    let mut hello = 0;
    for (name, thing) in facts {
        if first(&m.generate(&format!("i like {thing} and my name is "), 140)) == name { hello += 1; }
    }
    println!("W3 retained {retained}/10 hello-after {hello}/5");

    // W4 spaced repetition: teach once vs teach-quiz-correct, retention
    // after intervening dense text.
    let mut a = HybridModel::new();
    a.learn("url", article);
    let mut b = HybridModel::new();
    b.learn("url", article);
    for (q, expect) in qa {
        let _ = b.generate(q, 140);
        b.learn("chat", &format!("teacher the answer is {expect}. {article}"));
    }
    for _ in 0..10 { a.learn("url", dense); b.learn("url", dense); }
    let ra = qa.iter().filter(|(q, e)| first(&a.generate(q, 140)) == *e).count();
    let rb = qa.iter().filter(|(q, e)| first(&b.generate(q, 140)) == *e).count();
    println!("W4 teach-once retained {ra}/10 teach-quiz-correct retained {rb}/10");
}
