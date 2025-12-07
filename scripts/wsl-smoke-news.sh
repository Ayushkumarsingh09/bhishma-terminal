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

echo "== news all =="
curl -sf http://127.0.0.1:8080/api/v1/news \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["items"]), d["notice"][:70])'

echo "== news AAPL =="
curl -sf 'http://127.0.0.1:8080/api/v1/news?ticker=AAPL' \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print([i["headline"][:40] for i in d["items"]])'

echo "news smoke OK"
