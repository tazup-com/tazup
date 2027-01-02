//! Mirrors core unit test hybrid_hello_world (with the preschool stream) and prints per-prompt
//! scores, so its four prompts can be baselined and barred (docs/preschool-stream-tests.md).
use tazup_core::{HybridModel, Model};
fn fw(s: &str) -> &str { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("") }
fn main() {
    let facts = [("sela","bananas"),("tomas","volcanoes"),("priya","calligraphy"),("jonas","telescopes"),("mira","origami"),("kofi","drums"),("lena","glaciers"),("omar","saffron"),("ines","harbors"),("pavel","meteorites"),("noor","textiles"),("felix","astrolabes"),("alma","porcelain"),("rune","fjords"),("tara","monsoons"),("ivan","observatories"),("zoya","madrigals"),("hugo","canyons"),("elif","lighthouses"),("mateo","vineyards")];
    let stream: Vec<&str> = include_str!("data/preschool_stream.txt").lines().collect();
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. tazup is a movement to raise an ai on devices people provision, for the benefit of all life. talk to me and watch me learn. ");
    for (i, (name, thing)) in facts.iter().enumerate() {
        m.learn("teach", &format!("hello. my name is {name}. i am {name} and i like {thing}. nice to meet you. "));
        m.learn("chat", stream[i]);
    }
    let (mut h, mut a, mut b, mut r) = (0, 0, 0, 0);
    for (name, thing) in facts {
        if fw(&m.generate(&format!("i like {thing} and my name is "), 16)) == name { h += 1; }
        if fw(&m.generate(&format!("{thing} is what i like and my name is "), 16)) == name { a += 1; }
        if fw(&m.generate(&format!("the person who likes {thing} is called "), 16)) == name { b += 1; }
        if fw(&m.generate(&format!("i am {name} and i like "), 16)) == thing { r += 1; }
    }
    println!("unit hello {h}/20 what-i-like {a}/20 person-called {b}/20 reverse {r}/20");
}
