use tazup_core::{HybridModel, Model};
// Word tokens = maximal word-char runs, so a learned trailing "." does
// not turn a correct answer ("fruit.") into a miss.
fn first(s: &str) -> &str { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("") }
fn words(s: &str) -> Vec<&str> { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect() }
fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. tazup is a movement to raise an ai on devices people provision, for the benefit of all life. talk to me and watch me learn. ");
    // Dirty history: dense repeated chatter + book text
    let dirty = "hello everyone this is fun. matt what is my name. the island of hawaii is beautiful. \
        people talk about games and halo and surfing and school and island life. \
        lorem ipsum dolor sit amet consectetur adipiscing elit. hello hello hello. ";
    for _ in 0..30 { m.learn("chat", dirty); }
    // Clean preschool lessons, taught once each
    let lessons = [
        "this is an apple. an apple is a fruit. apples are red. a is for apple. ",
        "this is a banana. a banana is a fruit. bananas are yellow. b is for banana. ",
        "this is a dog. a dog is an animal. dogs bark. d is for dog. ",
        "this is a cat. a cat is an animal. cats meow. c is for cat. ",
        "matt likes halo. matt lives in hawaii. ",
    ];
    for l in lessons { m.learn("teacher", l); }
    let qa = [
        ("what is an apple", "fruit"),
        ("what color are bananas", "yellow"),
        ("what is a dog", "animal"),
        ("what sound do cats make", "meow"),
        ("where does matt live", "hawaii"),
        ("what does matt like", "halo"),
    ];
    let mut score = 0;
    for (q, expect) in qa {
        let a = m.generate(q, 100);
        // First-answer scoring (Kitt 2027-01-01): the expected word must
        // be in the reply's first clause (up to the first '.' or newline),
        // not anywhere in a ramble.
        let first_answer = a.split(|c| c == '.' || c == '\n').next().unwrap_or("");
        let ok = words(first_answer).iter().any(|w| *w == expect);
        if ok { score += 1; }
        println!("{q:?} -> {a:?} expect-contains {expect} {}", if ok {"OK"} else {"MISS"});
    }
    println!("preschool {score}/6 (first-answer scoring)");
}
