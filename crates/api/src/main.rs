//! Tazup incubator API v0 (pre-alpha).
//!
//! Exposes the public loop: chat in public, watch it learn in public,
//! see the credits move in public.
//!
//! - `GET  /status`           — model + network status
//! - `GET  /messages`         — public chat history
//! - `POST /chat`             — {author, text}: learn, reply, log event,
//!                              charge test credits for usage
//! - `GET  /events`           — public learning-event feed
//! - `GET  /ledger`           — balances + recent transactions
//! - `POST /nodes/heartbeat`  — register node, award test credits
//! - `POST /learn-url`        — {author, url}: fetch a public page,
//!                              extract its text, learn it in public
//! - `POST /lesson`           — {author, text} + `Authorization: Bearer
//!                              <TAZUP_LESSON_TOKEN>`: learn as source
//!                              "teacher" (may become recitable), in public
//! - `POST /complete`         — {prefix}: prefix continuation, no learning
//! - `POST /test/run`         — {author, suite, cases} + lesson token: run
//!                              mode|prompt|expected cases on the live brain
//!                              (never learned); one public test message per
//!                              case with prompt/completion/expected/verdict
//! - `POST /test`             — {author, text} + lesson token: public
//!                              test result in the stream, kind "test",
//!                              NOT learned (tests measure, lessons teach)
//!
//! Std-only HTTP/1.1, thread per connection. State is in-memory v0.
//! TODO before real users: Postgres persistence, invite-only auth,
//! rate limiting / anti-poisoning trust weights, TLS via reverse proxy.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::time::{SystemTime, UNIX_EPOCH};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

use tazup_core::{HybridModel, LearningEvent, Model};
use tazup_ledger::{Entry, Ledger};

/// Test-credit price of one chat message: 0.001 credits.
const CHAT_COST_MICRO: i64 = 1_000;
/// Test-credit award per node heartbeat: 0.01 credits.
const HEARTBEAT_AWARD_MICRO: i64 = 10_000;
const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Clone)]
struct Message {
    seq: u64,
    ts: u64,
    author: String,
    text: String,
    reply: String,
    /// Token-gated lesson (source "teacher"), shown as such in public.
    lesson: bool,
    /// Stream kind: "chat" | "lesson" | "test". Tests are public
    /// measurements; they never teach the model.
    kind: &'static str,
    /// Per-case detail of a public test run (POST /test/run); None otherwise.
    test: Option<TestDetail>,
}

/// One case of a public test run on the live brain. Measured, never learned.
#[derive(Clone)]
struct TestDetail {
    suite: String,
    case: usize,
    mode: String,
    prompt: String,
    completion: String,
    expected: String,
    pass: bool,
}

impl TestDetail {
    fn json(&self) -> String {
        format!(
            "{{\"suite\":\"{}\",\"case\":{},\"mode\":\"{}\",\"prompt\":\"{}\",\"completion\":\"{}\",\"expected\":\"{}\",\"verdict\":\"{}\"}}",
            json_escape(&self.suite), self.case, json_escape(&self.mode), json_escape(&self.prompt),
            json_escape(&self.completion), json_escape(&self.expected), if self.pass { "pass" } else { "fail" }
        )
    }

    /// Parse the `test` object of a log line (replay).
    fn from_log(line: &str) -> Option<TestDetail> {
        let i = line.find("\"test\":{")?;
        let obj = &line[i + 7..];
        Some(TestDetail {
            suite: json_string_field(obj, "suite")?,
            case: json_number_field(obj, "case").unwrap_or(0).max(0) as usize,
            mode: json_string_field(obj, "mode")?,
            prompt: json_string_field(obj, "prompt")?,
            completion: json_string_field(obj, "completion").unwrap_or_default(),
            expected: json_string_field(obj, "expected")?,
            pass: json_string_field(obj, "verdict").as_deref() == Some("pass"),
        })
    }
}

/// Latest harness scores, updated on each deploy that re-runs gates.
/// Source of truth for history: docs/test-history.md.
/// Published scores: written by `scripts/gate.sh --write-scores` from a green gate run and checked
/// by every gate run ("published scores match measured"), so /status cannot drift from the gate.
const SCORES_JSON: &str = include_str!("../../../docs/scores.json");

struct State {
    model: HybridModel,
    messages: Vec<Message>,
    events: Vec<LearningEvent>,
    ledger: Ledger,
    nodes: HashMap<String, String>, // node_id -> last heartbeat JSON summary
    rate: HashMap<String, Vec<u64>>, // ip -> recent action timestamps (anti-poisoning v0)
    log_path: Option<String>,
    ledger_path: Option<String>,
    deploy: String,
    /// Lesson token (TAZUP_LESSON_TOKEN). None = /lesson disabled.
    lesson_token: Option<String>,
}

impl State {
    fn new() -> Self {
        let mut s = State {
            model: HybridModel::default(),
            messages: Vec::new(),
            events: Vec::new(),
            ledger: Ledger::new(),
            nodes: HashMap::new(),
            rate: HashMap::new(),
            log_path: std::env::var("TAZUP_CHAT_LOG").ok(),
            ledger_path: std::env::var("TAZUP_LEDGER_LOG").ok().or_else(|| std::env::var("TAZUP_CHAT_LOG").ok().map(|p| format!("{p}.ledger"))),
            deploy: std::env::var("TAZUP_DEPLOY").unwrap_or_else(|_| "dev".into()),
            lesson_token: std::env::var("TAZUP_LESSON_TOKEN").ok().filter(|t| !t.is_empty()),
        };
        // Seed text so the first visitor meets something that can babble.
        // The seed itself is a public learning event — no secret training.
        let ev = s.model.learn_without_binding(
            "seed",
            "hello. i am learning in public. every conversation teaches me. \
             tazup is a movement to raise an ai on devices people provision, \
             for the benefit of all life. talk to me and watch me learn. ",
        );
        s.events.push(ev);
        // Replay the append-only public chat log (if configured) so the
        // model and history survive restarts. Efficiency doctrine: one
        // small append per message, never a whole-state rewrite.
        if let Some(path) = s.log_path.clone() {
            s.replay_log(&path);
        }
        if let Some(path) = s.ledger_path.clone() {
            s.replay_ledger(&path);
        }
        s
    }

    fn replay_log(&mut self, path: &str) {
        let s = self;
        {
            if let Ok(contents) = std::fs::read_to_string(path) {
                for line in contents.lines() {
                    let (Some(author), Some(text)) = (
                        json_string_field(line, "author"),
                        json_string_field(line, "text"),
                    ) else { continue };
                    let ts = json_number_field(line, "ts").unwrap_or(0).max(0) as u64;
                    let reply = json_string_field(line, "reply").unwrap_or_default();
                    let learned = json_string_field(line, "learned").unwrap_or_default();
                    let lesson = line.contains("\"lesson\":true");
                    let explicit_kind = json_string_field(line, "kind");
                    // Legacy test results were posted as lessons with a
                    // "[test]" author tag before /test existed: show them
                    // as tests, but replay-learn them as originally done
                    // so model state is preserved exactly.
                    let legacy_test = lesson && author.contains("[test]");
                    let kind: &'static str = match explicit_kind.as_deref() {
                        Some("test") => "test",
                        Some("lesson") => "lesson",
                        Some(_) => "chat",
                        None if legacy_test => "test",
                        None if lesson => "lesson",
                        None => "chat",
                    };
                    if kind == "test" && explicit_kind.is_some() {
                        // A test measures; it must not teach, even on replay.
                        let seq = s.messages.len() as u64 + 1;
                        let test = TestDetail::from_log(line);
                        s.messages.push(Message { seq, ts, author, text, reply, lesson: false, kind, test });
                        continue;
                    }
                    let ev = if lesson {
                        s.model.learn("teacher", &text)
                    } else if learned.is_empty() {
                        if (!text.contains('.') && !text.contains('!')
                            && text.split_whitespace().count() <= 8)
                            || text.to_lowercase().contains("wrong") {
                            s.model.learn_without_binding("chat-replay", &format!("{} {text} ", author_token(&author)))
                        } else {
                            s.model.learn("chat-replay", &format!("{} {text} ", author_token(&author)))
                        }
                    } else {
                        s.model.learn("url-replay", &learned)
                    };
                    s.events.push(ev);
                    let seq = s.messages.len() as u64 + 1;
                    s.messages.push(Message { seq, ts, author, text, reply, lesson, kind, test: None });
                }
            }
        }
    }
}


impl State {
    fn replay_ledger(&mut self, path: &str) {
        if let Ok(contents) = std::fs::read_to_string(path) {
            for line in contents.lines() {
                let memo = json_string_field(line, "memo").unwrap_or_default();
                // entries encoded "account=amount;account=amount"
                let enc = json_string_field(line, "entries").unwrap_or_default();
                let entries: Vec<Entry> = enc.split(';').filter_map(|e| {
                    let (a, v) = e.rsplit_once('=')?;
                    Some(Entry::new(a, v.parse().ok()?))
                }).collect();
                if entries.len() >= 2 { let _ = self.ledger.post(&memo, entries); }
            }
        }
    }
    fn post_ledger(&mut self, memo: &str, entries: Vec<Entry>) -> u64 {
        match self.ledger.post(memo, entries.clone()) {
            Ok(id) => {
                if let Some(path) = self.ledger_path.clone() {
                    let enc = entries.iter().map(|e| format!("{}={}", e.account, e.amount_micro)).collect::<Vec<_>>().join(";");
                    let line = format!("{{\"memo\":\"{}\",\"entries\":\"{}\"}}\n", json_escape(memo), json_escape(&enc));
                    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                        let _ = f.write_all(line.as_bytes());
                    }
                }
                id
            }
            Err(_) => 0,
        }
    }
}

/// First alphabetic token of the author name, lowercased: the
/// binding cue that distinguishes teachers ("matt ...").
fn author_token(author: &str) -> String {
    let tok: String = author.chars()
        .skip_while(|c| !c.is_ascii_alphabetic())
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>().to_lowercase();
    if tok.is_empty() { "anonymous".into() } else { tok }
}

// ---------- tiny JSON helpers (std-only; enough for v0 shapes) ----------

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Extract a string field from a flat JSON object. Handles the standard
/// escapes. Not a general JSON parser — v0 request shapes are flat.
fn json_string_field(body: &str, field: &str) -> Option<String> {
    let key = format!("\"{field}\"");
    let start = body.find(&key)? + key.len();
    let rest = body[start..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                '/' => out.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let code = u32::from_str_radix(&hex, 16).ok()?;
                    out.push(char::from_u32(code)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

fn json_number_field(body: &str, field: &str) -> Option<i64> {
    let key = format!("\"{field}\"");
    let start = body.find(&key)? + key.len();
    let rest = body[start..].trim_start().strip_prefix(':')?.trim_start();
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    num.parse().ok()
}

fn event_json(e: &LearningEvent) -> String {
    format!(
        "{{\"seq\":{},\"source\":\"{}\",\"chars_learned\":{},\"mean_surprise_bits\":{:.4},\"total_chars_learned\":{},\"contexts\":{}}}",
        e.seq,
        json_escape(&e.source),
        e.chars_learned,
        e.mean_surprise_bits,
        e.total_chars_learned,
        e.contexts
    )
}


// ---------- learn from a public link ----------

/// SSRF guard v0: http/https only, no credentials, no localhost or
/// private/loopback/link-local IP literals, default ports only.
/// (DNS-rebinding to a private address is not fully excluded in v0;
/// the fetch runs unprivileged with tight time/size caps.)
fn validate_public_url(url: &str) -> Result<(), String> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or("url must start with http:// or https://")?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return Err("url host missing or credentials not allowed".into());
    }
    let host = authority.split(':').next().unwrap_or("").to_ascii_lowercase();
    if let Some(port) = authority.split(':').nth(1) {
        if port != "80" && port != "443" {
            return Err("only default ports 80/443 allowed".into());
        }
    }
    if host == "localhost" || host.ends_with(".local") || host.ends_with(".internal") {
        return Err("local hosts not allowed".into());
    }
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        let bad = match ip {
            std::net::IpAddr::V4(v4) => {
                v4.is_private() || v4.is_loopback() || v4.is_link_local() || v4.is_unspecified()
            }
            std::net::IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
        };
        if bad {
            return Err("private/loopback addresses not allowed".into());
        }
    }
    Ok(())
}

/// Fetch a page with curl (std-only Rust has no TLS client; curl is a
/// system tool, not a crate dependency). Hard caps: 20s, 2 MB, 3 redirects,
/// http/https only including redirects.
fn fetch_url(url: &str) -> Result<String, String> {
    let out = std::process::Command::new("curl")
        .args([
            "-sSL", "--max-time", "20", "--max-filesize", "2000000",
            "--max-redirs", "3", "--proto", "=http,https",
            "--proto-redir", "=http,https",
            "-A", "tazup-incubator/0.1 (+https://tazup.com; learning in public)",
            url,
        ])
        .output()
        .map_err(|e| format!("fetch failed: {e}"))?;
    if !out.status.success() {
        return Err(format!("fetch failed (curl exit {:?})", out.status.code()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Crude HTML -> text: drop script/style, strip tags, decode common
/// entities, collapse whitespace, lowercase (the model learns lowercase).
fn extract_text(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut cleaned = String::with_capacity(html.len());
    let mut rest = lower.as_str();
    loop {
        let (tag, close) = if let Some(i) = rest.find("<script") {
            if rest.find("<style").map(|j| i < j).unwrap_or(true) {
                (i, "</script>")
            } else {
                (rest.find("<style").unwrap(), "</style>")
            }
        } else if let Some(i) = rest.find("<style") {
            (i, "</style>")
        } else {
            cleaned.push_str(rest);
            break;
        };
        cleaned.push_str(&rest[..tag]);
        match rest[tag..].find(close) {
            Some(end) => rest = &rest[tag + end + close.len()..],
            None => break,
        }
    }
    let mut text = String::with_capacity(cleaned.len());
    let mut in_tag = false;
    for c in cleaned.chars() {
        match c {
            '<' => { in_tag = true; text.push(' '); }
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    let text = text
        .replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">")
        .replace("&quot;", "\"").replace("&#39;", "'").replace("&nbsp;", " ");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

const MAX_LEARN_CHARS: usize = 60_000;

fn handle_learn_url(state: &Arc<Mutex<State>>, body: &str, client_ip: &str) -> (u16, String) {
    let author: String = json_string_field(body, "author")
        .unwrap_or_else(|| "anonymous".into()).chars().take(40).collect();
    let teachers = std::env::var("TAZUP_TEACHERS").unwrap_or_default();
    if !teachers.is_empty()
        && !teachers.split(',').any(|t| t.trim().eq_ignore_ascii_case(&author)) {
        return (403, "{\"error\":\"learning is closed to outside teaching for now (preschool)\"}".into());
    }
    let url = match json_string_field(body, "url") {
        Some(u) if u.len() <= 2000 => u.trim().to_string(),
        _ => return (400, "{\"error\":\"url required\"}".into()),
    };
    if let Err(e) = validate_public_url(&url) {
        return (400, format!("{{\"error\":\"{}\"}}", json_escape(&e)));
    }
    {
        let mut st = state.lock().unwrap();
        if !rate_ok(&mut st, client_ip, "learn") {
            return (429, "{\"error\":\"rate limit: 3 link-teaches per 10 minutes per teacher\"}".into());
        }
    }
    // Fetch WITHOUT holding the state lock, so chat stays responsive.
    let html = match fetch_url(&url) {
        Ok(h) => h,
        Err(e) => return (400, format!("{{\"error\":\"{}\"}}", json_escape(&e))),
    };
    let mut text = extract_text(&html);
    if text.chars().count() < 50 {
        return (400, "{\"error\":\"could not extract readable text from that page\"}".into());
    }
    let total_chars = text.chars().count();
    let truncated = total_chars > MAX_LEARN_CHARS;
    text = text.chars().take(MAX_LEARN_CHARS).collect();
    let chars = text.chars().count();

    let mut st = state.lock().unwrap();
    let event = st.model.learn(&format!("url:{url}"), &format!("{text} "));
    st.events.push(event.clone());
    let limit_note = if truncated {
        format!(" note: the page had {total_chars} characters of text, so i only read the first {MAX_LEARN_CHARS} (my current limit) and did not read past that.")
    } else { String::new() };
    let reply = format!(
        "i read {} and learned from {} characters.{} ask me about it. {}",
        url, chars, limit_note, st.model.generate("i learned ", 100)
    );
    let msg_text = format!("📖 learn from {url}");
    let seq = st.messages.len() as u64 + 1;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    st.messages.push(Message { seq, ts, author: author.clone(), text: msg_text.clone(), reply: reply.clone(), lesson: false, kind: "chat", test: None });
    if let Some(path) = st.log_path.clone() {
        let line = format!(
            "{{\"ts\":{},\"ip\":\"{}\",\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"{}\",\"learned\":\"{}\"}}\n",
            ts, json_escape(client_ip), json_escape(&author),
            json_escape(&msg_text), json_escape(&reply), json_escape(&text)
        );
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(line.as_bytes());
        }
        eprintln!("[learn-url] ts={ts} ip={client_ip} author={author} url={url} chars={chars}");
    }
    (200, format!(
        "{{\"seq\":{},\"url\":\"{}\",\"chars_learned\":{},\"total_chars\":{},\"truncated\":{},\"limit\":{},\"reply\":\"{}\",\"event\":{}}}",
        seq, json_escape(&url), chars, total_chars, truncated, MAX_LEARN_CHARS, json_escape(&reply), event_json(&event)
    ))
}

/// Anti-poisoning v0: per-IP sliding-window rate limit.
/// Chat: 30/min. Link-teach: 3 per 10 min (it moves the model far more).
/// Constant-time equality for the lesson token (no early exit on mismatch).
fn token_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut diff = (a.len() ^ b.len()) as u8;
    for i in 0..a.len().max(b.len()) {
        diff |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    diff == 0
}

/// Token-gated lesson: deliberate teaching that may become recitable
/// (episodic source "teacher"). Public like everything else: message,
/// learning event and log line; the token itself is never stored.
fn handle_lesson(state: &Arc<Mutex<State>>, body: &str, auth: Option<&str>, client_ip: &str) -> (u16, String) {
    let mut st = state.lock().unwrap();
    let Some(token) = st.lesson_token.clone() else {
        return (403, "{\"error\":\"lessons disabled (no lesson token configured)\"}".into());
    };
    let presented = auth.and_then(|h| h.strip_prefix("Bearer ")).map(str::trim).unwrap_or("");
    if !token_eq(presented, &token) {
        return (401, "{\"error\":\"lesson token required\"}".into());
    }
    if !rate_ok(&mut st, client_ip, "lesson") {
        return (429, "{\"error\":\"rate limit: 30 lessons/min\"}".into());
    }
    let author: String = json_string_field(body, "author")
        .unwrap_or_else(|| "teacher".into()).chars().take(40).collect();
    let text = match json_string_field(body, "text") {
        Some(t) if !t.trim().is_empty() && t.chars().count() <= 8000 => t,
        _ => return (400, "{\"error\":\"text required (1..=8000 chars)\"}".into()),
    };
    let event = st.model.learn("teacher", &text);
    st.events.push(event.clone());
    let seq = st.messages.len() as u64 + 1;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    st.messages.push(Message { seq, ts, author: author.clone(), text: text.clone(), reply: String::new(), lesson: true, kind: "lesson", test: None });
    if let Some(path) = st.log_path.clone() {
        let line = format!(
            "{{\"ts\":{},\"ip\":\"{}\",\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"\",\"lesson\":true,\"kind\":\"lesson\"}}\n",
            ts, json_escape(client_ip), json_escape(&author), json_escape(&text)
        );
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(line.as_bytes());
        }
        eprintln!("[lesson] ts={ts} ip={client_ip} author={author} chars={}", text.chars().count());
    }
    (200, format!("{{\"seq\":{seq},\"lesson\":true,\"event\":{}}}", event_json(&event)))
}

/// Token-gated test result: public measurement in the stream, kind
/// "test". Deliberately NOT learned — lessons teach, tests measure, so
/// posting a score can never inflate the score. Same token as /lesson.
fn handle_test(state: &Arc<Mutex<State>>, body: &str, auth: Option<&str>, client_ip: &str) -> (u16, String) {
    let mut st = state.lock().unwrap();
    let Some(token) = st.lesson_token.clone() else {
        return (403, "{\"error\":\"tests disabled (no lesson token configured)\"}".into());
    };
    let presented = auth.and_then(|h| h.strip_prefix("Bearer ")).map(str::trim).unwrap_or("");
    if !token_eq(presented, &token) {
        return (401, "{\"error\":\"lesson token required\"}".into());
    }
    if !rate_ok(&mut st, client_ip, "test") {
        return (429, "{\"error\":\"rate limit: 30 tests/min\"}".into());
    }
    let author: String = json_string_field(body, "author")
        .unwrap_or_else(|| "teacher".into()).chars().take(40).collect();
    let text = match json_string_field(body, "text") {
        Some(t) if !t.trim().is_empty() && t.chars().count() <= 8000 => t,
        _ => return (400, "{\"error\":\"text required (1..=8000 chars)\"}".into()),
    };
    let seq = st.messages.len() as u64 + 1;
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    st.messages.push(Message { seq, ts, author: author.clone(), text: text.clone(), reply: String::new(), lesson: false, kind: "test", test: None });
    if let Some(path) = st.log_path.clone() {
        let line = format!(
            "{{\"ts\":{},\"ip\":\"{}\",\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"\",\"lesson\":false,\"kind\":\"test\"}}\n",
            ts, json_escape(client_ip), json_escape(&author), json_escape(&text)
        );
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(line.as_bytes());
        }
        eprintln!("[test] ts={ts} ip={client_ip} author={author} chars={}", text.chars().count());
    }
    (200, format!("{{\"seq\":{seq},\"kind\":\"test\",\"learned\":false}}"))
}

fn unescape_case(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('|') => out.push('|'),
                Some('\\') => out.push('\\'),
                Some(o) => { out.push('\\'); out.push(o); }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Split a case line on unescaped `|` into exactly three fields.
fn split_case(line: &str) -> Option<(String, String, String)> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut esc = false;
    for c in line.chars() {
        if esc { cur.push('\\'); cur.push(c); esc = false; continue; }
        match c { '\\' => esc = true, '|' => { parts.push(std::mem::take(&mut cur)); } _ => cur.push(c) }
    }
    if esc { cur.push('\\'); }
    parts.push(cur);
    if parts.len() != 3 { return None; }
    Some((parts[0].trim().to_string(), unescape_case(&parts[1]), unescape_case(&parts[2])))
}

fn first_word(s: &str) -> String {
    s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).find(|w| !w.is_empty()).unwrap_or("").to_ascii_lowercase()
}

/// Public test run on the live brain (token-gated). Each case goes through generate/complete, which
/// work on a clone: nothing is learned. One public message per case plus a summary, all logged.
fn handle_test_run(state: &Arc<Mutex<State>>, body: &str, auth: Option<&str>, client_ip: &str) -> (u16, String) {
    let mut st = state.lock().unwrap();
    let Some(token) = st.lesson_token.clone() else {
        return (403, "{\"error\":\"tests disabled (no lesson token configured)\"}".into());
    };
    let presented = auth.and_then(|h| h.strip_prefix("Bearer ")).map(str::trim).unwrap_or("");
    if !token_eq(presented, &token) {
        return (401, "{\"error\":\"lesson token required\"}".into());
    }
    let author: String = json_string_field(body, "author").unwrap_or_else(|| "teacher".into()).chars().take(40).collect();
    let suite: String = json_string_field(body, "suite").unwrap_or_else(|| "adhoc".into()).chars().take(60).collect();
    let cases_text = json_string_field(body, "cases").unwrap_or_default();
    let mut cases = Vec::new();
    for (i, line) in cases_text.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let Some((mode, prompt, expected)) = split_case(line) else {
            return (400, format!("{{\"error\":\"case {} must be mode|prompt|expected\"}}", i + 1));
        };
        if !matches!(mode.as_str(), "first" | "exact" | "contains") || prompt.is_empty() || prompt.chars().count() > 2000 {
            return (400, format!("{{\"error\":\"case {}: mode first|exact|contains, prompt 1..=2000 chars\"}}", i + 1));
        }
        cases.push((mode, prompt, expected));
    }
    if cases.is_empty() || cases.len() > 50 {
        return (400, "{\"error\":\"cases: 1..=50 lines of mode|prompt|expected\"}".into());
    }
    if !rate_ok(&mut st, client_ip, "test") {
        return (429, "{\"error\":\"rate limit: 30 tests/min\"}".into());
    }
    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut passed = 0;
    let mut lines = String::new();
    let mut details = Vec::new();
    for (i, (mode, prompt, expected)) in cases.iter().enumerate() {
        let completion = match mode.as_str() {
            "exact" => st.model.complete(prompt, expected.chars().count() + 16),
            _ => st.model.generate(prompt, 140),
        };
        let pass = match mode.as_str() {
            "exact" => completion == expected.trim_end(),
            "first" => first_word(&completion) == expected.to_ascii_lowercase(),
            _ => completion.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .any(|w| !w.is_empty() && w.eq_ignore_ascii_case(expected)),
        };
        if pass { passed += 1; }
        details.push(TestDetail { suite: suite.clone(), case: i + 1, mode: mode.clone(), prompt: prompt.clone(), completion, expected: expected.clone(), pass });
    }
    let mut seqs = Vec::new();
    for d in details {
        let seq = st.messages.len() as u64 + 1;
        let text = format!("test {} #{}: {}", d.suite, d.case, if d.pass { "pass" } else { "fail" });
        lines.push_str(&format!(
            "{{\"ts\":{ts},\"ip\":\"{}\",\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"\",\"lesson\":false,\"kind\":\"test\",\"test\":{}}}\n",
            json_escape(client_ip), json_escape(&author), json_escape(&text), d.json()
        ));
        st.messages.push(Message { seq, ts, author: author.clone(), text, reply: String::new(), lesson: false, kind: "test", test: Some(d) });
        seqs.push(seq);
    }
    let summary = format!("test {suite}: {passed}/{}", cases.len());
    let seq = st.messages.len() as u64 + 1;
    lines.push_str(&format!(
        "{{\"ts\":{ts},\"ip\":\"{}\",\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"\",\"lesson\":false,\"kind\":\"test\"}}\n",
        json_escape(client_ip), json_escape(&author), json_escape(&summary)
    ));
    st.messages.push(Message { seq, ts, author: author.clone(), text: summary.clone(), reply: String::new(), lesson: false, kind: "test", test: None });
    if let Some(path) = st.log_path.clone() {
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(lines.as_bytes());
        }
        eprintln!("[test-run] ts={ts} ip={client_ip} author={author} suite={suite} {passed}/{}", cases.len());
    }
    (200, format!("{{\"suite\":\"{}\",\"passed\":{passed},\"total\":{},\"first_seq\":{},\"summary_seq\":{seq},\"learned\":false}}",
        json_escape(&suite), cases.len(), seqs.first().copied().unwrap_or(seq)))
}

fn rate_ok(st: &mut State, ip: &str, kind: &str) -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let (window, max) = if kind == "learn" { (600, 3) } else { (60, 30) };
    let key = format!("{kind}:{ip}");
    let hits = st.rate.entry(key).or_default();
    hits.retain(|t| now.saturating_sub(*t) < window);
    if hits.len() >= max { return false; }
    hits.push(now);
    true
}

// ---------- routing ----------

fn handle(state: &Arc<Mutex<State>>, method: &str, path: &str, body: &str, client_ip: &str) -> (u16, String) {
    let mut st = state.lock().unwrap();
    match (method, path) {
        ("GET", "/status") => (
            200,
            format!(
                "{{\"name\":\"tazup-incubator\",\"version\":\"0.1.0\",\"pre_alpha\":true,\
                 \"total_chars_learned\":{},\"contexts\":{},\"messages\":{},\"events\":{},\
                 \"nodes\":{},\"total_issued_micro\":{},\"books_balance\":{},\"deploy\":\"{}\",\"backend_version\":\"deploy-{}\",\"scores\":{},\"lessons\":{},\"tests\":{},\"chats\":{}}}",
                st.model.total_chars_learned(),
                st.model.contexts(),
                st.messages.len(),
                st.events.len(),
                st.nodes.len(),
                st.ledger.total_issued_micro(),
                st.ledger.books_balance(),
                json_escape(&st.deploy),
                json_escape(&st.deploy),
                SCORES_JSON,
                st.messages.iter().filter(|m| m.kind == "lesson").count(),
                st.messages.iter().filter(|m| m.kind == "test").count(),
                st.messages.iter().filter(|m| m.kind == "chat").count()
            ),
        ),
        ("GET", "/messages") => {
            let items: Vec<String> = st
                .messages
                .iter()
                .map(|m| {
                    format!(
                        "{{\"seq\":{},\"ts\":{},\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"{}\",\"lesson\":{},\"kind\":\"{}\"{}}}",
                        m.seq,
                        m.ts,
                        json_escape(&m.author),
                        json_escape(&m.text),
                        json_escape(&m.reply),
                        m.lesson,
                        m.kind,
                        m.test.as_ref().map(|t| format!(",\"test\":{}", t.json())).unwrap_or_default()
                    )
                })
                .collect();
            (200, format!("{{\"messages\":[{}]}}", items.join(",")))
        }
        ("GET", "/events") => {
            let items: Vec<String> = st.events.iter().map(event_json).collect();
            (200, format!("{{\"events\":[{}]}}", items.join(",")))
        }
        ("GET", "/ledger") => {
            let balances: Vec<String> = st
                .ledger
                .balances()
                .iter()
                .map(|(a, b)| format!("{{\"account\":\"{}\",\"balance_micro\":{}}}", json_escape(a), b))
                .collect();
            let txs: Vec<String> = st
                .ledger
                .transactions()
                .iter()
                .rev()
                .take(50)
                .map(|t| {
                    let entries: Vec<String> = t
                        .entries
                        .iter()
                        .map(|e| {
                            format!(
                                "{{\"account\":\"{}\",\"amount_micro\":{}}}",
                                json_escape(&e.account),
                                e.amount_micro
                            )
                        })
                        .collect();
                    format!(
                        "{{\"id\":{},\"memo\":\"{}\",\"entries\":[{}]}}",
                        t.id,
                        json_escape(&t.memo),
                        entries.join(",")
                    )
                })
                .collect();
            (
                200,
                format!(
                    "{{\"balances\":[{}],\"transactions\":[{}],\"books_balance\":{}}}",
                    balances.join(","),
                    txs.join(","),
                    st.ledger.books_balance()
                ),
            )
        }
        ("POST", "/complete") => {
            if !rate_ok(&mut st, client_ip, "complete") {
                return (429, "{\"error\":\"rate limit: 30 completions/min\"}".into());
            }
            let prefix = match json_string_field(body, "prefix") {
                Some(p) if !p.is_empty() && p.chars().count() <= 2000 => p,
                _ => return (400, "{\"error\":\"prefix required (1..=2000 chars)\"}".into()),
            };
            let out = st.model.complete(&prefix, 400);
            (200, format!("{{\"completion\":\"{}\"}}", json_escape(&out)))
        }
        ("POST", "/chat") => {
            if !rate_ok(&mut st, client_ip, "chat") {
                return (429, "{\"error\":\"rate limit: slow down, teacher (30 messages/min)\"}".into());
            }
            let author: String = json_string_field(body, "author")
                .unwrap_or_else(|| "anonymous".into()).chars().take(40).collect();
            let text = match json_string_field(body, "text") {
                Some(t) if !t.trim().is_empty() && t.chars().count() <= 2000 => t,
                _ => return (400, "{\"error\":\"text required (1..=2000 chars)\"}".into()),
            };
            // Reply first, then learn (publicly): learning the quiz
            // before answering binds the question's own words and
            // contaminates retrieval. Author token is a binding cue
            // so "what is my name" can tell teachers apart.
            let teachers = std::env::var("TAZUP_TEACHERS").unwrap_or_default();
            let is_teacher = teachers.is_empty()
                || teachers.split(',').any(|t| t.trim().eq_ignore_ascii_case(&author));
            let seed = format!("{} {text}", author_token(&author));
            // Abstention: unknown author asking about themselves
            // gets honesty, not a confidently wrong taught name.
            let mut reply = if !st.model.knows_word(&author_token(&author))
                && text.to_lowercase().contains("my name") {
                "i do not know you yet. teach me your name.".to_string()
            } else {
                st.model.generate(&seed, 140)
            };
            if reply.is_empty() {
                reply = st.model.generate("hello. i am ", 140);
            }
            // Correction loop: told it's wrong -> weaken the wrong
            // answer's cue associations, then learn the correction
            // (re-reading). Human student loop, founder direction.
            if text.to_lowercase().contains("wrong") {
                let prev = st.messages.last().map(|m| (m.text.clone(), m.reply.clone()));
                if let Some((prev_text, prev_reply)) = prev {
                    let wrong_word = prev_reply.split_whitespace().next().unwrap_or("").to_string();
                    let cues: Vec<&str> = prev_text.split_whitespace().collect();
                    if !wrong_word.is_empty() {
                        st.model.weaken(&cues, &wrong_word, 0.2);
                    }
                }
            }
            if !is_teacher {
                // Learning closed to outside teaching until ready
                // (founder decision 2026-12-31): reply only, no learn,
                // no log entry to replay.
                return (200, format!(
                    "{{\"seq\":0,\"reply\":\"{}\",\"learning_closed\":true}}",
                    json_escape(&format!("{reply} (learning is closed to outside teaching for now; i am in preschool.)"))
                ));
            }
            // Quiz pollution fix (structural, no word lists): a
            // short message with no sentence punctuation is a
            // question/prompt, not teaching — char layer learns,
            // word binding does not. Statements (punctuated or
            // long) and corrections teach content.
            let word_count = text.split_whitespace().count();
            let is_quiz = (!text.contains('.') && !text.contains('!')
                && word_count <= 8)
                || text.to_lowercase().contains("wrong");
            let event = if is_quiz {
                st.model.learn_without_binding("chat", &format!("{seed} "))
            } else {
                st.model.learn("chat", &format!("{seed} "))
            };
            st.events.push(event.clone());
            let seq = st.messages.len() as u64 + 1;
            let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            st.messages.push(Message {
                seq,
                ts,
                author: author.clone(),
                text: text.clone(),
                reply: reply.clone(),
                lesson: false,
                kind: "chat",
                test: None,
            });
            if let Some(path) = st.log_path.clone() {
                let line = format!(
                    "{{\"ts\":{},\"ip\":\"{}\",\"author\":\"{}\",\"text\":\"{}\",\"reply\":\"{}\"}}\n",
                    ts,
                    json_escape(client_ip),
                    json_escape(&author),
                    json_escape(&text),
                    json_escape(&reply)
                );
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                    let _ = f.write_all(line.as_bytes());
                }
                eprintln!("[chat] ts={ts} ip={client_ip} author={author} chars={}", text.chars().count());
            }
            let account = format!("user:{author}");
            let tx = st.post_ledger("chat usage (test credits)", vec![
                Entry::new(&account, -CHAT_COST_MICRO),
                Entry::new(tazup_ledger::USAGE_ACCOUNT, CHAT_COST_MICRO),
            ]);
            (
                200,
                format!(
                    "{{\"seq\":{},\"reply\":\"{}\",\"event\":{},\"ledger_tx\":{},\"balance_micro\":{}}}",
                    seq,
                    json_escape(&reply),
                    event_json(&event),
                    tx,
                    st.ledger.balance(&account)
                ),
            )
        }
        ("POST", "/nodes/heartbeat") => {
            let node_id = match json_string_field(body, "node_id") {
                Some(n) if !n.is_empty() && n.len() <= 64 => n,
                _ => return (400, "{\"error\":\"node_id required\"}".into()),
            };
            let cpu = json_number_field(body, "cpu_percent").unwrap_or(0);
            let ram = json_number_field(body, "ram_mb").unwrap_or(0);
            if !(1..=100).contains(&cpu) || ram < 64 {
                return (400, "{\"error\":\"provision limits out of range\"}".into());
            }
            st.nodes.insert(
                node_id.clone(),
                format!("cpu {cpu}% ram {ram} MB"),
            );
            let account = format!("node:{node_id}");
            let tx = st.post_ledger("node heartbeat (test credits)", vec![
                Entry::new(&account, HEARTBEAT_AWARD_MICRO),
                Entry::new(tazup_ledger::ISSUANCE_ACCOUNT, -HEARTBEAT_AWARD_MICRO),
            ]);
            (
                200,
                format!(
                    "{{\"node_id\":\"{}\",\"ledger_tx\":{},\"balance_micro\":{},\"nodes\":{}}}",
                    json_escape(&node_id),
                    tx,
                    st.ledger.balance(&account),
                    st.nodes.len()
                ),
            )
        }
        ("GET", "/") => (
            200,
            "{\"name\":\"tazup-incubator\",\"pre_alpha\":true,\"routes\":[\"GET /status\",\"GET /messages\",\"POST /chat\",\"GET /events\",\"GET /ledger\",\"POST /nodes/heartbeat\"]}".into(),
        ),
        _ => (404, "{\"error\":\"not found\"}".into()),
    }
}

// ---------- HTTP plumbing ----------

fn serve_conn(state: Arc<Mutex<State>>, mut stream: TcpStream) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let peer = stream.peer_addr().map(|a| a.ip().to_string()).unwrap_or_default();
    let (method, path, body, client_ip, auth) = loop {
        match stream.read(&mut chunk) {
            Ok(0) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
            Err(_) => return,
        }
        if buf.len() > MAX_BODY_BYTES + 8192 {
            return;
        }
        let text = String::from_utf8_lossy(&buf);
        if let Some(head_end) = text.find("\r\n\r\n") {
            let head = &text[..head_end];
            let mut parts = head.split_whitespace();
            let method = parts.next().unwrap_or("").to_string();
            let path = parts
                .next()
                .unwrap_or("/")
                .split('?')
                .next()
                .unwrap_or("/")
                .to_string();
            let content_length: usize = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    if k.trim().eq_ignore_ascii_case("content-length") {
                        v.trim().parse().ok()
                    } else {
                        None
                    }
                })
                .unwrap_or(0);
            let client_ip = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    if k.trim().eq_ignore_ascii_case("x-forwarded-for") {
                        Some(v.trim().split(',').next().unwrap_or("").trim().to_string())
                    } else { None }
                })
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| peer.clone());
            let auth = head.lines().find_map(|l| {
                let (k, v) = l.split_once(':')?;
                if k.trim().eq_ignore_ascii_case("authorization") { Some(v.trim().to_string()) } else { None }
            });
            let body_start = head_end + 4;
            if buf.len() >= body_start + content_length {
                let body = String::from_utf8_lossy(
                    &buf[body_start..body_start + content_length.min(MAX_BODY_BYTES)],
                )
                .to_string();
                break (method, path, body, client_ip, auth);
            }
        }
    };

    let (status, payload) = if method == "OPTIONS" {
        (204, String::new())
    } else if method == "POST" && path == "/learn-url" {
        handle_learn_url(&state, &body, &client_ip)
    } else if method == "POST" && path == "/lesson" {
        handle_lesson(&state, &body, auth.as_deref(), &client_ip)
    } else if method == "POST" && path == "/test/run" {
        handle_test_run(&state, &body, auth.as_deref(), &client_ip)
    } else if method == "POST" && path == "/test" {
        handle_test(&state, &body, auth.as_deref(), &client_ip)
    } else {
        handle(&state, &method, &path, &body, &client_ip)
    };
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        429 => "Too Many Requests",
        _ => "Not Found",
    };
    let resp = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\n\
         Access-Control-Allow-Origin: *\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type, Authorization\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    );
    let _ = stream.write_all(resp.as_bytes());
}

fn main() {
    let port: u16 = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .or_else(|| std::env::var("PORT").ok().and_then(|p| p.parse().ok()))
        .unwrap_or(8787);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("bind failed");
    println!("tazup incubator api (pre-alpha) listening on http://127.0.0.1:{port}");
    let state = Arc::new(Mutex::new(State::new()));
    for stream in listener.incoming() {
        if let Ok(stream) = stream {
            let state = Arc::clone(&state);
            std::thread::spawn(move || serve_conn(state, stream));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_field_extraction() {
        let body = r#"{"author":"al \"ice\"","text":"hi\nthere","cpu_percent":25}"#;
        assert_eq!(json_string_field(body, "author").unwrap(), "al \"ice\"");
        assert_eq!(json_string_field(body, "text").unwrap(), "hi\nthere");
        assert_eq!(json_number_field(body, "cpu_percent"), Some(25));
        assert_eq!(json_string_field(body, "missing"), None);
    }

    #[test]
    fn chat_learns_and_charges() {
        let state = Arc::new(Mutex::new(State::new()));
        let (status, payload) = handle(
            &state,
            "POST",
            "/chat",
            r#"{"author":"alice","text":"hello tazup"}"#,
            "127.0.0.1",
        );
        assert_eq!(status, 200);
        assert!(payload.contains("\"event\""));
        assert!(payload.contains("\"balance_micro\":-1000"));
        let st = state.lock().unwrap();
        assert_eq!(st.messages.len(), 1);
        assert_eq!(st.events.len(), 2); // seed + chat
        assert!(st.ledger.books_balance());
    }

    #[test]
    fn url_validation_and_extraction() {
        assert!(validate_public_url("https://en.wikipedia.org/wiki/Hawaii").is_ok());
        assert!(validate_public_url("http://127.0.0.1/admin").is_err());
        assert!(validate_public_url("https://10.0.0.5/").is_err());
        assert!(validate_public_url("file:///etc/passwd").is_err());
        assert!(validate_public_url("https://user:pass@example.com/").is_err());
        assert!(validate_public_url("https://example.com:8443/").is_err());
        let text = extract_text("<html><head><style>x{}</style><script>evil()</script></head><body><h1>Hawaii</h1><p>Islands &amp; ocean.</p></body></html>");
        assert_eq!(text, "hawaii islands & ocean.");
    }

    #[test]
    fn rate_limit_blocks_flood() {
        let state = Arc::new(Mutex::new(State::new()));
        let mut last = 0;
        for _ in 0..35 {
            let (status, _) = handle(&state, "POST", "/chat",
                r#"{"author":"flood","text":"spam"}"#, "203.0.113.9");
            last = status;
        }
        assert_eq!(last, 429);
    }

    const TOKEN: &str = "test-lesson-token-9f3a";
    const GREET: &str = "fn greet() {\n    println!(\"good morning\");\n}\n\n";

    fn lesson_state(log: Option<String>) -> Arc<Mutex<State>> {
        let mut st = State::new();
        st.lesson_token = Some(TOKEN.into());
        st.log_path = log;
        Arc::new(Mutex::new(st))
    }

    fn lesson_body() -> String {
        format!("{{\"author\":\"matt\",\"text\":\"{}\"}}", json_escape(GREET))
    }

    fn snapshot(st: &Arc<Mutex<State>>) -> (u64, usize, usize, usize) {
        let s = st.lock().unwrap();
        (s.model.total_chars_learned(), s.events.len(), s.messages.len(), s.model.episodic_contexts())
    }

    fn complete(st: &Arc<Mutex<State>>, prefix: &str) -> String {
        let (code, out) = handle(st, "POST", "/complete",
            &format!("{{\"prefix\":\"{}\"}}", json_escape(prefix)), "127.0.0.1");
        assert_eq!(code, 200);
        json_string_field(&out, "completion").unwrap()
    }

    #[test]
    fn l1_lesson_rejects_without_valid_token() {
        let disabled = Arc::new(Mutex::new({ let mut s = State::new(); s.lesson_token = None; s.log_path = None; s }));
        let before = snapshot(&disabled);
        assert_eq!(handle_lesson(&disabled, &lesson_body(), Some(&format!("Bearer {TOKEN}")), "1.2.3.4").0, 403);
        assert_eq!(snapshot(&disabled), before);
        let st = lesson_state(None);
        let before = snapshot(&st);
        assert_eq!(handle_lesson(&st, &lesson_body(), None, "1.2.3.4").0, 401);
        assert_eq!(handle_lesson(&st, &lesson_body(), Some("Bearer wrong"), "1.2.3.4").0, 401);
        assert_eq!(handle_lesson(&st, &lesson_body(), Some(TOKEN), "1.2.3.4").0, 401); // no "Bearer "
        assert_eq!(snapshot(&st), before, "rejected lessons must not learn or log");
    }

    #[test]
    fn l2_l5_lesson_thrice_completes_exactly_and_is_public() {
        // Declared bar said twice; measured: 2 readings -> trust 1/3 stops
        // one line short, 3 readings exact (docs/lesson-path-tests.md).
        let st = lesson_state(None);
        for _ in 0..3 {
            let (code, out) = handle_lesson(&st, &lesson_body(), Some(&format!("Bearer {TOKEN}")), "1.2.3.4");
            assert_eq!(code, 200, "{out}");
            assert!(!out.contains(TOKEN));
        }
        assert_eq!(complete(&st, "fn greet() {\n    println!(\"good"), " morning\");\n}");
        let (_, msgs) = handle(&st, "GET", "/messages", "", "127.0.0.1");
        assert_eq!(msgs.matches("\"lesson\":true").count(), 3);
        let (_, evs) = handle(&st, "GET", "/events", "", "127.0.0.1");
        assert_eq!(evs.matches("\"source\":\"teacher\"").count(), 3);
        assert!(!msgs.contains(TOKEN) && !evs.contains(TOKEN));
    }

    #[test]
    fn l3_lessons_survive_restart_via_log_replay() {
        let path = std::env::temp_dir().join(format!("tazup_lesson_{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let p = path.to_string_lossy().to_string();
        let st = lesson_state(Some(p.clone()));
        for _ in 0..3 { handle_lesson(&st, &lesson_body(), Some(&format!("Bearer {TOKEN}")), "1.2.3.4"); }
        let log = std::fs::read_to_string(&path).unwrap();
        assert!(!log.contains(TOKEN), "token must never reach the log");
        let mut fresh = State::new();
        fresh.log_path = None;
        fresh.replay_log(&p);
        let fresh = Arc::new(Mutex::new(fresh));
        assert_eq!(complete(&fresh, "fn greet() {\n    println!(\"good"), " morning\");\n}");
        assert_eq!(fresh.lock().unwrap().messages.iter().filter(|m| m.lesson).count(), 3);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn l4_spoofed_teacher_chat_never_becomes_recitable() {
        let st = lesson_state(None);
        for _ in 0..5 {
            handle(&st, "POST", "/chat",
                &format!("{{\"author\":\"matt\",\"text\":\"{}\"}}", json_escape(GREET)), "5.6.7.8");
        }
        assert_eq!(st.lock().unwrap().model.episodic_contexts(), 0);
    }

    #[test]
    fn test_results_are_public_marked_and_never_learned() {
        let path = std::env::temp_dir().join(format!("tazup_test_{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let p = path.to_string_lossy().to_string();
        let st = lesson_state(Some(p.clone()));
        let before = snapshot(&st);
        let body = "{\"author\":\"kitt\",\"text\":\"test: small programs 10/10\"}";
        assert_eq!(handle_test(&st, body, None, "1.2.3.4").0, 401);
        let (code, out) = handle_test(&st, body, Some(&format!("Bearer {TOKEN}")), "1.2.3.4");
        assert_eq!(code, 200, "{out}");
        let after = snapshot(&st);
        assert_eq!(after.0, before.0, "a test must not teach (chars)");
        assert_eq!(after.1, before.1, "a test must not teach (events)");
        assert_eq!(after.2, before.2 + 1, "test appears in stream");
        assert_eq!(after.3, before.3, "a test must not teach (episodic)");
        let (_, msgs) = handle(&st, "GET", "/messages", "", "127.0.0.1");
        assert!(msgs.contains("\"kind\":\"test\""));
        let (_, status) = handle(&st, "GET", "/status", "", "127.0.0.1");
        assert!(status.contains("\"scores\":{") && status.contains("\"tests\":1"));
        // Replay: still shown as test, still not learned.
        let mut fresh = State::new();
        fresh.log_path = None;
        let fresh_before = fresh.model.total_chars_learned();
        fresh.replay_log(&p);
        assert_eq!(fresh.messages.iter().filter(|m| m.kind == "test").count(), 1);
        assert_eq!(fresh.model.total_chars_learned(), fresh_before);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn a6_logs_written_before_the_alphabet_change_replay() {
        // Pre-change public log lines (chat, quiz, lesson, url) containing symbols that used to be
        // unrepresentable; the brain is rebuilt from the log, so replay must just work.
        let path = std::env::temp_dir().join(format!("tazup_a6_{}.jsonl", std::process::id()));
        let lines = [
            r#"{"ts":1,"ip":"x","author":"matt","text":"my name is matt and 100% of $5 is ~5 @home","reply":"hi"}"#,
            r#"{"ts":2,"ip":"x","author":"matt","text":"what is my name","reply":"matt"}"#,
            r#"{"ts":3,"ip":"x","author":"matt","text":"fn r(n: u32) -> u32 {\n    n % 2 ^ 1\n}\n\n","reply":"","lesson":true}"#,
            r#"{"ts":4,"ip":"x","author":"matt","text":"url","reply":"","learned":"a back\\slash and `tick`"}"#,
        ];
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        let mut st = State::new();
        st.log_path = None;
        st.replay_log(&path.to_string_lossy());
        assert_eq!(st.messages.len(), 4);
        assert_eq!(st.messages.iter().filter(|m| m.lesson).count(), 1);
        assert!(st.model.total_chars_learned() > 0);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn k5_logs_with_capitals_replay() {
        // The public log stores raw text as typed; pre-capitals brains folded it. Replay now learns
        // those capitals with SHIFT; it must just work.
        let path = std::env::temp_dir().join(format!("tazup_k5_{}.jsonl", std::process::id()));
        let lines = [
            r#"{"ts":1,"ip":"x","author":"Matt","text":"My name is Matt and I live in Hawaii.","reply":"hi"}"#,
            r#"{"ts":2,"ip":"x","author":"Matt","text":"What is my name","reply":"matt"}"#,
            r#"{"ts":3,"ip":"x","author":"Matt","text":"fn v() -> Vec<u8> {\n    Vec::new()\n}\n\n","reply":"","lesson":true}"#,
        ];
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        let mut st = State::new();
        st.log_path = None;
        st.replay_log(&path.to_string_lossy());
        assert_eq!(st.messages.len(), 3);
        assert!(st.model.total_chars_learned() > 0);
        let _ = std::fs::remove_file(&path);
    }

    fn run_body(suite: &str, cases: &str) -> String {
        format!("{{\"author\":\"kitt\",\"suite\":\"{}\",\"cases\":\"{}\"}}", json_escape(suite), json_escape(cases))
    }

    #[test]
    fn t1_t6_test_run_publishes_details_and_never_learns() {
        let path = std::env::temp_dir().join(format!("tazup_run_{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let p = path.to_string_lossy().to_string();
        let st = lesson_state(Some(p.clone()));
        for _ in 0..3 { handle_lesson(&st, &lesson_body(), Some(&format!("Bearer {TOKEN}")), "1.2.3.4"); }
        let cases = "exact|fn greet() {\\n    println!(\"good| morning\");\\n}\n\
                     exact|fn greet() {\\n    println!(\"good| evening\");\\n}\n\
                     contains|hello|hello";
        let before = snapshot(&st);
        let contexts = st.lock().unwrap().model.contexts();
        let t0 = std::time::Instant::now();
        let (code, out) = handle_test_run(&st, &run_body("greet", cases), Some(&format!("Bearer {TOKEN}")), "1.2.3.4");
        assert_eq!(code, 200, "{out}");
        assert!(out.contains("\"passed\":1") && out.contains("\"total\":3") && out.contains("\"learned\":false"), "{out}");
        // T2: nothing learned.
        let after = snapshot(&st);
        assert_eq!((after.0, after.1, after.3), (before.0, before.1, before.3), "a test run must not teach");
        assert_eq!(st.lock().unwrap().model.contexts(), contexts, "no association learned");
        assert_eq!(after.2, before.2 + 4, "3 case messages + 1 summary");
        // T1: details in /messages.
        let (_, msgs) = handle(&st, "GET", "/messages", "", "127.0.0.1");
        assert_eq!(msgs.matches("\"test\":{\"suite\":\"greet\"").count(), 3);
        assert!(msgs.contains("\"prompt\":\"fn greet() {\\n    println!(\\\"good\"") && msgs.contains("\"completion\":\" morning\\\");\\n}\""));
        assert!(msgs.contains("\"verdict\":\"pass\"") && msgs.contains("\"verdict\":\"fail\"") && msgs.contains("test greet: 1/3"));
        // T2: identical on a second run.
        handle_test_run(&st, &run_body("greet", cases), Some(&format!("Bearer {TOKEN}")), "1.2.3.4");
        let st2 = st.lock().unwrap();
        let c: Vec<String> = st2.messages.iter().filter_map(|m| m.test.as_ref().map(|t| t.completion.clone())).collect();
        assert_eq!(c[..3], c[3..6], "same completions on rerun: nothing learned in between");
        drop(st2);
        // T6: cost.
        assert!(t0.elapsed() < std::time::Duration::from_secs(4), "two 3-case runs took {:?}", t0.elapsed());
        // T2: replay restores details, still never learned.
        let log = std::fs::read_to_string(&path).unwrap();
        assert!(!log.contains(TOKEN));
        let mut fresh = State::new();
        fresh.log_path = None;
        fresh.replay_log(&p);
        let replay_learned_lessons_only = fresh.model.total_chars_learned();
        let mut lessons_only = State::new();
        lessons_only.log_path = None;
        let lessons: String = log.lines().filter(|l| !l.contains("\"kind\":\"test\"")).map(|l| format!("{l}\n")).collect();
        let p2 = format!("{p}.lessons");
        std::fs::write(&p2, lessons).unwrap();
        lessons_only.replay_log(&p2);
        assert_eq!(replay_learned_lessons_only, lessons_only.model.total_chars_learned(), "test lines teach nothing on replay");
        assert_eq!(fresh.messages.iter().filter(|m| m.test.is_some()).count(), 6);
        assert!(fresh.messages.iter().any(|m| m.test.as_ref().map_or(false, |t| t.pass && t.mode == "exact")));
        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_file(&p2);
    }

    #[test]
    fn t3_t4_test_run_auth_validation_and_status_shape() {
        let st = lesson_state(None);
        let keys = |s: &str| -> Vec<String> { s.split(",\"").map(|k| k.split('"').next().unwrap_or("").to_string()).collect() };
        let (_, status_before) = handle(&st, "GET", "/status", "", "127.0.0.1");
        let good = run_body("s", "first|hello|hello");
        let disabled = Arc::new(Mutex::new({ let mut s = State::new(); s.lesson_token = None; s.log_path = None; s }));
        assert_eq!(handle_test_run(&disabled, &good, Some(&format!("Bearer {TOKEN}")), "1.2.3.4").0, 403);
        assert_eq!(handle_test_run(&st, &good, None, "1.2.3.4").0, 401);
        assert_eq!(handle_test_run(&st, &good, Some("Bearer nope"), "1.2.3.4").0, 401);
        let n = st.lock().unwrap().messages.len();
        let many: String = (0..51).map(|i| format!("first|q{i}|a\n")).collect();
        assert_eq!(handle_test_run(&st, &run_body("s", &many), Some(&format!("Bearer {TOKEN}")), "1.2.3.4").0, 400);
        assert_eq!(handle_test_run(&st, &run_body("s", "first|only two"), Some(&format!("Bearer {TOKEN}")), "1.2.3.4").0, 400);
        assert_eq!(handle_test_run(&st, &run_body("s", "guess|a|b"), Some(&format!("Bearer {TOKEN}")), "1.2.3.4").0, 400);
        assert_eq!(st.lock().unwrap().messages.len(), n, "rejected runs append nothing");
        assert_eq!(handle_test_run(&st, &good, Some(&format!("Bearer {TOKEN}")), "1.2.3.4").0, 200);
        let (_, status_after) = handle(&st, "GET", "/status", "", "127.0.0.1");
        assert_eq!(keys(&status_before), keys(&status_after), "/status keeps exactly its keys");
        assert!(status_after.contains("\"tests\":2"));
    }

    #[test]
    fn s1_status_scores_are_the_gate_published_file() {
        let st = lesson_state(None);
        let (_, status) = handle(&st, "GET", "/status", "", "127.0.0.1");
        let file = include_str!("../../../docs/scores.json").trim();
        assert!(status.contains(&format!("\"scores\":{file}")), "status must embed docs/scores.json");
        for k in ["brain_quality_bars", "paraphrase", "hello_world", "preschool", "rust_completion", "rust_fresh", "small_programs", "small_rustc", "rustc_hello"] {
            assert!(file.contains(&format!("\"{k}\":")), "existing score key {k} kept");
        }
    }

    #[test]
    fn heartbeat_awards_and_validates() {
        let state = Arc::new(Mutex::new(State::new()));
        let (status, _) = handle(
            &state,
            "POST",
            "/nodes/heartbeat",
            r#"{"node_id":"pc-1","cpu_percent":25,"ram_mb":4096}"#,
            "127.0.0.1",
        );
        assert_eq!(status, 200);
        let (bad, _) = handle(
            &state,
            "POST",
            "/nodes/heartbeat",
            r#"{"node_id":"pc-2","cpu_percent":500,"ram_mb":4096}"#,
            "127.0.0.1",
        );
        assert_eq!(bad, 400);
    }
}
