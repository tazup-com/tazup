use tazup_core::{HybridModel, Model};
include!("common/caps_mode.rs");
// Word tokens = maximal word-char runs, so a learned trailing "." does
// not turn a correct answer ("fruit.") into a miss.
fn first(s: &str) -> String { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("").to_ascii_lowercase() }
fn words(s: &str) -> Vec<&str> { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect() }
fn main() {
    // Held-out fact set (declared 2027-01-01, docs/place-slot-tests.md): same
    // protocol as brain_quality, invented names/things/places never used in tuning.
    let facts = [
        ("alder","kites","lisbon"),("bexley","harpsichords","oslo"),("corin","mosaics","lima"),
        ("delia","beekeeping","hanoi"),("emrys","fencing","quito"),("farah","glassblowing","riga"),
        ("garrick","sculling","tbilisi"),("hollis","weaving","perth"),("ilse","canoeing","nairobi"),
        ("jory","calligraphy","tallinn"),("keziah","ceramics","bogota"),("linus","fretwork","seville"),
        ("marit","spelunking","hobart"),("nevin","taxidermy","valletta"),("orla","bookbinding","leipzig"),
        ("perrin","juggling","cusco"),("quinta","marquetry","ghent"),("rowan","skating","windhoek"),
        ("saoirse","lutherie","bergamo"),("teodor","hurling","dunedin"),
    ];
    let mut m = HybridModel::new();
            let proper: std::collections::HashSet<String> = facts.iter().flat_map(|f| [f.0.to_string(), f.2.to_string()]).collect();
    m.learn("seed", &t("hello. i am learning in public. every conversation teaches me. tazup is a movement to raise an ai on devices people provision, for the benefit of all life. talk to me and watch me learn. ", &proper));
    let dense = "the history of the island spans many centuries. traders arrived by ship and built harbors along the coast. mountains rise in the interior and rivers run to the sea. people farm the valleys and fish the waters. ";
    for (i, (name, thing, place)) in facts.iter().enumerate() {
        // Founder ruling 2027-01-02 (issue #4, option 1): the fact also teaches the
        // "i am <name>" form, so "who am i" has taught evidence.
        m.learn("chat", &t(&format!("{name} my name is {name} and i like {thing} and i live in {place}. i am {name}. "), &proper));
        // Realistic preschool stream (founder ruling, option a): function words recur across episodes.
        m.learn("chat", &t(include_str!("preschool_stream.txt").lines().nth(i).unwrap_or(""), &proper));
        if i % 4 == 3 { m.learn("url", &t(dense, &proper)); }
        if i % 5 == 4 { m.learn("chat", &t("someone hello everyone this is fun today. ", &proper)); }
    }
    let names: Vec<&str> = facts.iter().map(|f| f.0).collect();
    let things: Vec<&str> = facts.iter().map(|f| f.1).collect();
    let places: Vec<&str> = facts.iter().map(|f| f.2).collect();
    let mut score = [0usize; 10];
    for (i, (name, thing, place)) in facts.iter().enumerate() {
        if first(&m.generate(&t(&format!("i like {thing} and my name is "), &proper), 140)) == *name { score[0] += 1; }
        if first(&m.generate(&t(&format!("my name is {name} and i like "), &proper), 140)) == *thing { score[1] += 1; }
        if first(&m.generate(&t(&format!("my name is {name} and i live in "), &proper), 140)) == *place { score[2] += 1; }
        if first(&m.generate(&t(&format!("{name} what is my name"), &proper), 140)) == *name { score[3] += 1; }
        if first(&m.generate(&t(&format!("{name} what do i like"), &proper), 140)) == *thing { score[4] += 1; }
        if first(&m.generate(&t(&format!("{name} where do i live"), &proper), 140)) == *place { score[5] += 1; }
        let q = ["who am i", "tell me my name", "do you know my name"][i % 3];
        if first(&m.generate(&t(&format!("{name} {q}"), &proper), 140)) == *name { score[6] += 1; }
        let a1 = m.generate(&t(&format!("{name} what do i like"), &proper), 140);
        let a2 = m.generate(&t(&format!("{name} what is my name"), &proper), 140);
        if !names.contains(&first(&a1).as_str()) && !things.contains(&first(&a2).as_str()) && !places.contains(&first(&a2).as_str()) { score[7] += 1; }
    }
    for unknown in ["zqx", "wobble", "nobody", "stranger", "ghost"] {
        // API-level abstention: unknown author -> honest unknown.
        if !m.knows_word(unknown) { score[8] += 1; }
    }
    let prompts = ["tell me a story", "what is the ocean", "how are you today", "describe a mountain", "what do birds do", "tell me about the moon", "what is a river", "describe the morning", "what do people eat", "tell me about trees"];
    for p in prompts {
        let a = m.generate(&t(p, &proper), 300);
        let words: Vec<&str> = words(&a);
        let mut ok = words.len() >= 3 && words.len() <= 40;
        for w in words.windows(3) { if w[0] == w[1] && w[1] == w[2] { ok = false; } }
        for w in words.windows(6) { if w[..3] == w[3..] { ok = false; } }
        if ok { score[9] += 1; } else { println!("fluency fail {p:?} -> {a:?}"); }
    }
    let bars = [18,18,15,18,15,15,15,18,4,10];
    let labels = ["hello","reverse","place","qa-name","qa-thing","qa-place","paraphrase-qa","discrimination","negative","fluency"];
    for i in 0..10 {
        println!("{}: {}/{} bar {} {}", labels[i], score[i], if i == 8 {5} else if i == 9 {10} else {20}, bars[i], if score[i] >= bars[i] {"PASS"} else {"FAIL"});
    }
}
