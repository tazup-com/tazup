//! Cue-gating robustness (lane 2b; bars in docs/cue-gating-tests.md). Answers must not hinge on
//! word-count coincidences between question words and the seed. Matrix: 2 fact sets (tuning,
//! held-out) x 3 seeds (short, original, original x3) x 6 identity phrasings, each asked of all 20
//! teachers, first word must be the name. Protocol otherwise = brain_quality (with i am <name>).
use tazup_core::{HybridModel, Model};
include!("common/caps_mode.rs");
fn first(s: &str) -> String { s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("").to_ascii_lowercase() }
const SEED: &str = "hello. i am learning in public. every conversation teaches me. tazup is a movement to raise an ai on devices people provision, for the benefit of all life. talk to me and watch me learn. ";
fn main() {
    let tuning: [(&str, &str, &str); 20] = [
        ("bram","sundials","bergen"),("celia","accordions","paris"),("dario","lighthouses","naples"),
        ("esme","tidepools","cornwall"),("finn","embroidery","dublin"),("greta","falconry","salzburg"),
        ("hamid","cartography","cairo"),("iris","stargazing","reykjavik"),("jonas","origami","kyoto"),
        ("kira","pottery","santafe"),("lucas","astronomy","atacama"),("mabel","sailing","auckland"),
        ("nico","gardening","provence"),("opal","photography","marrakech"),("pavel","baking","prague"),
        ("rhea","hiking","banff"),("silas","chess","budapest"),("tamsin","knitting","edinburgh"),
        ("umar","rowing","oxford"),("vera","birdwatching","tasmania"),
    ];
    let heldout: [(&str, &str, &str); 20] = [
        ("alder","kites","lisbon"),("bexley","harpsichords","oslo"),("corin","mosaics","lima"),
        ("delia","beekeeping","hanoi"),("emrys","fencing","quito"),("farah","glassblowing","riga"),
        ("garrick","sculling","tbilisi"),("hollis","weaving","perth"),("ilse","canoeing","nairobi"),
        ("jory","calligraphy","tallinn"),("keziah","ceramics","bogota"),("linus","fretwork","seville"),
        ("marit","spelunking","hobart"),("nevin","taxidermy","valletta"),("orla","bookbinding","leipzig"),
        ("perrin","juggling","cusco"),("quinta","marquetry","ghent"),("rowan","skating","windhoek"),
        ("saoirse","lutherie","bergamo"),("teodor","hurling","dunedin"),
    ];
    let dense = "the history of the island spans many centuries. traders arrived by ship and built harbors along the coast. mountains rise in the interior and rivers run to the sea. people farm the valleys and fish the waters. ";
    let seeds = [("short", SEED[..64].to_string()), ("orig", SEED.to_string()), ("orig3", SEED.repeat(3))];
    let labels = ["who am i", "tell me my name", "do you know my name", "what is my name", "thing-is-what", "person-called"];
    let mut worst = [20usize; 6];
    for (set_name, facts) in [("tuning", tuning), ("heldout", heldout)] {
        for (seed_name, seed) in &seeds {
            let mut m = HybridModel::new();
            let proper: std::collections::HashSet<String> = facts.iter().flat_map(|f| [f.0.to_string(), f.2.to_string()]).collect();
            m.learn("seed", &t(seed, &proper));
            for (i, (name, thing, place)) in facts.iter().enumerate() {
                m.learn("chat", &t(&format!("{name} my name is {name} and i like {thing} and i live in {place}. i am {name}. "), &proper));
                // Realistic preschool stream (founder ruling, option a): function words recur across episodes.
                m.learn("chat", &t(include_str!("preschool_stream.txt").lines().nth(i).unwrap_or(""), &proper));
                if i % 4 == 3 { m.learn("url", &t(dense, &proper)); }
                if i % 5 == 4 { m.learn("chat", &t("someone hello everyone this is fun today. ", &proper)); }
            }
            let mut row = Vec::new();
            for (k, label) in labels.iter().enumerate() {
                let ok = facts.iter().filter(|(name, thing, _)| {
                    let p = match k {
                        4 => format!("{thing} is what i like and my name is "),
                        5 => format!("the person who likes {thing} is called "),
                        _ => format!("{name} {label}"),
                    };
                    first(&m.generate(&t(&p, &proper), 60)) == *name
                }).count();
                worst[k] = worst[k].min(ok);
                row.push(format!("{label}={ok}"));
            }
            println!("{set_name:8} {seed_name:6} {}", row.join(" "));
        }
    }
    println!("WORST per phrasing: {}", labels.iter().zip(worst).map(|(l, w)| format!("{l}={w}/20")).collect::<Vec<_>>().join(" "));
}
