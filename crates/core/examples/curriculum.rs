use tazup_core::{HybridModel, Model};
// Word tokens = maximal word-char runs, so a learned trailing "." does
// not turn a correct answer ("fruit.") into a miss.
fn first(s: &str) -> &str { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("") }
fn words(s: &str) -> Vec<&str> { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect() }
fn main() {
    // (object, category, property, place)
    let items = [
        ("apple","fruit","red","orchard"),("banana","fruit","yellow","jungle"),
        ("carrot","vegetable","orange","garden"),("dog","animal","loyal","park"),
        ("cat","animal","quiet","house"),("eagle","bird","swift","mountain"),
        ("salmon","fish","silver","river"),("oak","tree","tall","forest"),
        ("rose","flower","pink","garden"),("boat","vehicle","wooden","harbor"),
    ];
    let mut naming = Vec::new();
    let mut relations = Vec::new();
    let mut stories = Vec::new();
    let mut reading = Vec::new();
    for (obj, cat, prop, place) in items {
        naming.push(format!("this is a {obj}. a is for {obj}. "));
        relations.push(format!("the {obj} is a {cat}. the {obj} is {prop}. "));
        stories.push(format!("one day the {obj} went to the {place} and was happy. "));
        reading.push(format!("in the {place} people see the {prop} {obj} every morning. "));
    }
    let dense = "the history of the island spans many centuries. traders arrived by ship and built harbors. mountains rise in the interior and rivers run to the sea. ";
    let quiz = |m: &HybridModel| -> usize {
        let mut score = 0;
        for (obj, cat, prop, _place) in items {
            if first(&m.generate(&format!("the {obj} is a "), 80)) == cat { score += 1; }
            if first(&m.generate(&format!("the {obj} is "), 80)) == prop { score += 1; }
        }
        score
    };
    // Arm D developmental
    let mut d = HybridModel::new();
    for s in naming.iter().chain(&relations).chain(&stories).chain(&reading) {
        d.learn("teach", s);
    }
    // Arm R random: same sentences, fixed shuffle (interleave phases reversed)
    let mut all: Vec<&String> = Vec::new();
    for i in (0..10).rev() {
        all.push(&reading[i]); all.push(&stories[i]); all.push(&relations[i]); all.push(&naming[i]);
    }
    let mut r = HybridModel::new();
    for s in all { r.learn("teach", s); }
    println!("immediate: developmental {}/20 random {}/20", quiz(&d), quiz(&r));
    for _ in 0..10 { d.learn("url", dense); r.learn("url", dense); }
    let (ds, rs) = (quiz(&d), quiz(&r));
    println!("after intervening text: developmental {ds}/20 random {rs}/20");
    println!("verdict: {}", if ds >= rs + 3 { "DEVELOPMENTAL WINS" } else if rs >= ds + 3 { "RANDOM WINS" } else { "NO ORDER EFFECT at this scale" });
}
