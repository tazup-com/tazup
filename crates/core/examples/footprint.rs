//! Episodic footprint probe: varied lesson text, report contexts/char,
//! estimated bytes/char, learn cost, and generate cost.
use tazup_core::{HybridModel, Model};
fn main() {
    let text = "the history of the island spans many centuries. traders arrived by ship and built harbors along the coast. mountains rise in the interior and rivers run to the sea. people farm the valleys and fish the waters. ";
    let ws: Vec<&str> = text.split(' ').collect();
    let mut lesson = String::new();
    for i in 0..4000 { lesson.push_str(&format!("person{} says {} ", i % 997, ws[i % ws.len()])); }
    for (label, src, reps) in [("varied lesson x1", "teacher", 1), ("varied lesson x2", "teacher", 2), ("varied chat x2", "chat", 2)] {
        let mut m = HybridModel::new();
        let t = std::time::Instant::now();
        for _ in 0..reps { m.learn(src, &lesson); }
        let n = m.total_chars_learned() as f64;
        let us = t.elapsed().as_micros() as f64 / n;
        let t2 = std::time::Instant::now();
        for _ in 0..20 { let _ = m.generate("tell me about the island", 100); }
        let gen_ms = t2.elapsed().as_secs_f64() * 1000.0 / 20.0;
        let ctx = m.episodic_contexts() as f64;
        // entry ~ key 8 + Vec header 24 + heap 16 + table overhead ~16
        println!("{label}: chars {n} contexts {ctx} ({:.3}/char, ~{:.0} B/char + 4 MiB filter) learn {us:.1} us/char, generate {gen_ms:.1} ms/reply", ctx / n, ctx * 64.0 / n);
    }
}
