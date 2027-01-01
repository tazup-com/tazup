use tazup_core::{HybridModel, Model};
fn first(s: &str) -> &str { s.split_whitespace().next().unwrap_or("") }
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
        let ok = a.split_whitespace().any(|w| w == expect);
        if ok { score += 1; }
        println!("{q:?} -> {a:?} expect-contains {expect} {}", if ok {"OK"} else {"MISS"});
    }
    println!("preschool {score}/6 (contains-answer scoring)");
}
