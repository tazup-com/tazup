//! Hello-world test (see hello-world/SPEC.md): teach 20 invented
//! name+thing facts once, quiz cued completions. Bar: >=15/20.
use tazup_core::{ContextualCharModel, Model};

fn main() {
    let facts = [
        ("zorp","bananas"),("quib","surfing"),("nala","volcanoes"),("trex","ukuleles"),
        ("mip","rainbows"),("sova","turtles"),("kex","pineapples"),("luma","stars"),
        ("brin","waves"),("ost","mangoes"),("yara","coral"),("dov","sailing"),
        ("pim","hiking"),("sela","dolphins"),("gort","coconuts"),("ina","sunsets"),
        ("vax","fishing"),("holm","gardens"),("tika","dancing"),("ru","canoes"),
    ];
    let mut m = ContextualCharModel::default();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. \
        tazup is a movement to raise an ai on devices people provision, \
        for the benefit of all life. talk to me and watch me learn. ");
    for (name, thing) in facts {
        m.learn("teach", &format!("hello. my name is {name}. i am {name} and i like {thing}. nice to meet you. "));
    }
    let mut correct = 0;
    for (name, thing) in facts {
        let prompt = format!("i like {thing} and my name is ");
        let out = m.generate(&prompt, 12);
        let ok = out.to_lowercase().starts_with(name);
        if ok { correct += 1; }
        println!("quiz: {prompt:?} -> {out:?} expect {name} {}", if ok {"OK"} else {"MISS"});
    }
    // Uncued (the literal hello world, single-teacher form):
    let out = m.generate("my name is ", 12);
    println!("uncued: \"my name is \" -> {out:?}");
    println!("SCORE {correct}/20 (bar >=15)");
}
