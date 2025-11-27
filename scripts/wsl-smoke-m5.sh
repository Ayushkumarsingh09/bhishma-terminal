#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== research chat =="
CHAT=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/research/chat \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"message":"AAPL AI risk themes 10-K","ticker":"AAPL"}')
echo "$CHAT" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], d["synthesizer"], "cites", len(d["citations"])); assert len(d["citations"])>=1; assert "AAPL" in d["answer"] or "Apple" in d["answer"] or len(d["citations"])>0; print(d["session_id"])'
SID=$(echo "$CHAT" | python3 -c 'import sys,json; print(json.load(sys.stdin)["session_id"])')

echo "== session detail =="
curl -sf "http://127.0.0.1:8080/api/v1/research/sessions/$SID" -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("msgs", len(d["messages"])); assert len(d["messages"])>=2'

echo "== sse stream =="
STREAM=$(curl -sf -N -X POST http://127.0.0.1:8080/api/v1/research/chat/stream \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -H 'accept: text/event-stream' \
  -d '{"message":"Microsoft cloud backlog","ticker":"MSFT"}')
echo "$STREAM" | head -n 20
echo "$STREAM" | grep -q 'event: meta'
echo "$STREAM" | grep -q 'event: token'
echo "$STREAM" | grep -q 'event: done'

echo "== live gate =="
LTOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"live@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
curl -sf -X POST http://127.0.0.1:8080/api/v1/research/chat \
  -H "Authorization: Bearer $LTOKEN" -H 'content-type: application/json' \
  -d '{"message":"AAPL 10-K risks"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], d["synthesizer"], len(d["citations"])); assert d["synthesizer"]=="live_gate"; assert len(d["citations"])==0'

echo "m5 smoke OK"
