use tazup_core::{HybridModel, Model};
fn main() {
    let mut m = HybridModel::new();
    m.learn("seed", "hello. i am learning in public. every conversation teaches me. tazup is a movement to raise an ai on devices people provision, for the benefit of all life. talk to me and watch me learn. ");
    // dense unrelated text (link-teach-like)
    let dense = "hawaii is a state in the western united states. the islands are volcanic and the ocean is warm. honolulu is the capital and largest city. people visit the beaches and the mountains. the name hawaii comes from the native language. ";
    for _ in 0..20 { m.learn("url", dense); }
    let people = [("matt","halo"),("kai","surfing"),("noa","skateboards"),("emma","painting"),("liam","soccer")];
    for (name, thing) in people {
        m.learn("chat", &format!("{name} my name is {name} and i like {thing}. "));
    }
    // chatter
    for _ in 0..10 { m.learn("chat", "matt hello everyone this is fun. kai lol brainrot. noa what is this. "); }
    for (name, thing) in people {
        println!("QA {name}: {:?} expect {name}", m.generate(&format!("{name} what is my name"), 140));
        println!("LIKE {name}: {:?} expect {thing}", m.generate(&format!("{name} what do i like"), 140));
        println!("CUE {thing}: {:?} expect {name}", m.generate(&format!("i like {thing} and my name is "), 140));
    }
}
