use tazup_core::{HybridModel, Model};
fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut m = HybridModel::new();
    let t = std::time::Instant::now();
    let ev = m.learn("bench", &text[..191_726.min(text.len())]);
    println!("learned {} chars in {:?}, surprise {:.3}, contexts {}", ev.chars_learned, t.elapsed(), ev.mean_surprise_bits, ev.contexts);
    let t = std::time::Instant::now();
    println!("gen: {:?} in {:?}", m.generate("i like bananas and my name is ", 140), t.elapsed());
}
