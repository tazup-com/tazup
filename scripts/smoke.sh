#!/usr/bin/env bash
# End-to-end smoke test: chat -> learning event -> ledger entry,
# plus agent provision -> heartbeat -> award -> leave.
# Usage: scripts/smoke.sh [port]
set -euo pipefail
cd "$(dirname "$0")/.."
PORT="${1:-8791}"
API="http://127.0.0.1:$PORT"
export PATH="$HOME/.cargo/bin:$PATH"

cargo build -q -p tazup-api -p tazup-agent
./target/debug/tazup-api "$PORT" &
API_PID=$!
trap 'kill $API_PID 2>/dev/null || true' EXIT
sleep 1

echo "== status =="
curl -sf "$API/status"; echo
echo "== chat (learns publicly, charges test credits) =="
curl -sf -X POST "$API/chat" -H 'Content-Type: application/json' \
  -d '{"author":"smoke","text":"hello tazup, the universe is learning"}'; echo
echo "== chat again (surprise should fall) =="
curl -sf -X POST "$API/chat" -H 'Content-Type: application/json' \
  -d '{"author":"smoke","text":"hello tazup, the universe is learning"}'; echo
echo "== learning events =="
curl -sf "$API/events"; echo
echo "== agent: consent required =="
TMP="$(mktemp -d)"
if ./target/debug/tazup-agent init --config-dir "$TMP" --node-id smoke-pc \
     --cpu-percent 25 --ram-mb 4096 --storage-gb 50 --bandwidth-mbps 20 2>/dev/null; then
  echo "FAIL: provisioned without consent"; exit 1
else
  echo "ok: refused without --i-consent"
fi
echo "== agent: provision + heartbeat + leave =="
./target/debug/tazup-agent init --config-dir "$TMP" --node-id smoke-pc \
  --cpu-percent 25 --ram-mb 4096 --storage-gb 50 --bandwidth-mbps 20 --i-consent
./target/debug/tazup-agent heartbeat --config-dir "$TMP" --api "$API"
./target/debug/tazup-agent leave --config-dir "$TMP"
echo "== ledger (books must balance) =="
curl -sf "$API/ledger"; echo
curl -sf "$API/status" | grep -q '"books_balance":true' \
  && echo "SMOKE OK: chat -> learning event -> ledger, books balance" \
  || { echo "FAIL: books do not balance"; exit 1; }
rm -rf "$TMP"
