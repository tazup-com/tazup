// Shared by brain_quality, brain_quality_fresh and cue_gating (K2, docs/capitals-design.md).
// With TAZUP_CAPS set, every taught sentence and every question is capitalised the way people
// write: sentence starts, the pronoun "I", and the proper nouns (names and places). Answers are
// then compared case-insensitively: the question is whether binding finds the right WORD.
fn caps_on() -> bool { std::env::var("TAZUP_CAPS").is_ok() }
fn t(s: &str, proper: &std::collections::HashSet<String>) -> String {
    if !caps_on() { return s.to_string(); }
    let mut out = String::new();
    let mut start = true;
    for (k, w) in s.split(' ').enumerate() {
        if k > 0 { out.push(' '); }
        let bare = w.trim_end_matches(|c: char| !c.is_ascii_alphanumeric());
        if !w.is_empty() && (start || bare == "i" || proper.contains(bare)) {
            let mut c = w.chars();
            out.extend(c.next().map(|f| f.to_ascii_uppercase()));
            out.extend(c);
        } else {
            out.push_str(w);
        }
        if !w.is_empty() { start = w.ends_with('.') || w.ends_with('?') || w.ends_with('!'); }
    }
    out
}
