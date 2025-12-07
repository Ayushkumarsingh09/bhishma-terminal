#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
bash "$ROOT/scripts/wsl-build-sandbox.sh"
bash "$ROOT/scripts/wsl-start-binaries.sh"

echo "== sandbox login =="
RESP=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"sandbox@bhishma.local","password":"BhishmaDemo!23"}')
echo "$RESP" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["user"]["email"], d["user"]["data_plane"])'
TOKEN=$(echo "$RESP" | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== sandbox quotes =="
curl -sf http://127.0.0.1:8080/api/v1/market/quotes \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], d["source"], "n=", len(d["quotes"])); print(d["notice"][:90])'

echo "sandbox smoke OK"
