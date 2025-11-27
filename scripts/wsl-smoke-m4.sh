#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo test -p bhishma-risk
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== portfolios list =="
PID=$(curl -sf http://127.0.0.1:8080/api/v1/portfolios -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["portfolios"])); assert len(d["portfolios"])>=1; print(d["portfolios"][0]["id"])' | tail -n1)
echo "portfolio_id=$PID"

echo "== portfolio detail =="
curl -sf "http://127.0.0.1:8080/api/v1/portfolios/$PID" -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["name"], "holdings", len(d["holdings"]), "mv", d["total_market_value"]); assert len(d["holdings"])>=1'

echo "== upsert holding =="
curl -sf -X POST "http://127.0.0.1:8080/api/v1/portfolios/$PID/holdings" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ticker":"MSFT","quantity":"10","cost_basis":"390"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("ok", d.get("ok"))'

echo "== var =="
curl -sf -X POST "http://127.0.0.1:8080/api/v1/portfolios/$PID/risk/var" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"confidence":"0.95"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], d["result"]["var_abs"], "obs", d["result"]["observations"]); assert d["result"]["observations"]>0'

echo "== stress =="
curl -sf -X POST "http://127.0.0.1:8080/api/v1/portfolios/$PID/risk/stress" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("rows", len(d["result"]["rows"]), d["result"]["rows"][0]["scenario"])'

echo "== live gate (expect VaR 400) =="
LTOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"live@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
CODE=$(curl -s -o /tmp/live-var.json -w '%{http_code}' -X POST \
  "http://127.0.0.1:8080/api/v1/portfolios/$PID/risk/var" \
  -H "Authorization: Bearer $LTOKEN" -H 'content-type: application/json' \
  -d '{"confidence":"0.95"}')
# live user may not own demo portfolio → 404; create then expect 400 on VaR
if [ "$CODE" = "404" ]; then
  LP=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/portfolios \
    -H "Authorization: Bearer $LTOKEN" -H 'content-type: application/json' \
    -d '{"name":"Live Book"}' | python3 -c 'import sys,json; print(json.load(sys.stdin)["id"])')
  CODE=$(curl -s -o /tmp/live-var.json -w '%{http_code}' -X POST \
    "http://127.0.0.1:8080/api/v1/portfolios/$LP/risk/var" \
    -H "Authorization: Bearer $LTOKEN" -H 'content-type: application/json' \
    -d '{"confidence":"0.95"}')
fi
echo "live_var_http=$CODE"
python3 -c 'import json; d=json.load(open("/tmp/live-var.json")); print(d.get("detail") or d)'
test "$CODE" = "400"

echo "m4 smoke OK"
