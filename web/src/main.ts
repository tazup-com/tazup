// Tazup website v0: static-first, talks to the Rust incubator API.
// API base: ?api=https://... query param, else local incubator default.
const params = new URLSearchParams(location.search);
const API = params.get("api") ?? "http://127.0.0.1:8787";

interface Status {
  total_chars_learned: number;
  contexts: number;
  messages: number;
  events: number;
  nodes: number;
  total_issued_micro: number;
  books_balance: boolean;
}
interface Message { seq: number; author: string; text: string; reply: string }
interface LearningEvent {
  seq: number; source: string; chars_learned: number;
  mean_surprise_bits: number; total_chars_learned: number; contexts: number;
}
interface Balance { account: string; balance_micro: number }

const $ = (id: string) => document.getElementById(id)!;
const esc = (s: string) =>
  s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]!));
const credits = (micro: number) => (micro / 1_000_000).toFixed(6).replace(/0+$/, "").replace(/\.$/, ".0");

async function getJson<T>(path: string): Promise<T> {
  const r = await fetch(`${API}${path}`);
  if (!r.ok) throw new Error(`${path}: ${r.status}`);
  return (await r.json()) as T;
}

async function refresh(): Promise<void> {
  try {
    const [status, msgs, evs, ledger] = await Promise.all([
      getJson<Status>("/status"),
      getJson<{ messages: Message[] }>("/messages"),
      getJson<{ events: LearningEvent[] }>("/events"),
      getJson<{ balances: Balance[]; books_balance: boolean }>("/ledger"),
    ]);
    $("status-body").innerHTML =
      `<p>Characters learned: <strong>${status.total_chars_learned.toLocaleString()}</strong> · ` +
      `contexts known: <strong>${status.contexts.toLocaleString()}</strong> · ` +
      `public messages: <strong>${status.messages}</strong> · nodes seen: <strong>${status.nodes}</strong></p>`;
    $("messages").innerHTML = msgs.messages
      .map((m) =>
        `<div class="msg"><span class="author">${esc(m.author)}</span> ${esc(m.text)}` +
        `<div class="reply"><span class="author">tazup</span> ${esc(m.reply)}</div></div>`)
      .join("") || "<p>No public conversations yet. Be the first teacher.</p>";
    $("events-body").innerHTML =
      "<table><tr><th>#</th><th>source</th><th>chars</th><th>surprise (bits/char)</th><th>total learned</th></tr>" +
      evs.events.slice(-20).reverse().map((e) =>
        `<tr><td>${e.seq}</td><td>${esc(e.source)}</td><td>${e.chars_learned}</td>` +
        `<td>${e.mean_surprise_bits.toFixed(3)}</td><td>${e.total_chars_learned.toLocaleString()}</td></tr>`).join("") +
      "</table>";
    $("ledger-body").innerHTML =
      `<p>Books balance: <strong>${ledger.books_balance ? "yes" : "NO — bug"}</strong> · ` +
      `total issued: <strong>${credits(status.total_issued_micro)} test credits</strong></p>` +
      "<table><tr><th>account</th><th>balance (credits)</th></tr>" +
      ledger.balances.map((b) =>
        `<tr><td>${esc(b.account)}</td><td>${credits(b.balance_micro)}</td></tr>`).join("") +
      "</table>";
  } catch {
    $("status-body").innerHTML =
      `<p>Incubator API not reachable at <code>${esc(API)}</code>. ` +
      `Start it with <code>cargo run -p tazup-api</code>, or pass <code>?api=</code>.</p>`;
  }
}

$("chat-form").addEventListener("submit", async (ev) => {
  ev.preventDefault();
  const author = ($("author") as HTMLInputElement).value.trim() || "anonymous";
  const textEl = $("text") as HTMLInputElement;
  const text = textEl.value.trim();
  if (!text) return;
  textEl.value = "";
  await fetch(`${API}/chat`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ author, text }),
  });
  await refresh();
});

void refresh();
setInterval(() => void refresh(), 5000);
