#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo test -p bhishma-derivatives
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== options chain =="
curl -sf 'http://127.0.0.1:8080/api/v1/options/chain?ticker=AAPL' -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["options"])); assert len(d["options"])>=4'

echo "== black-scholes =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/options/bs \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"spot":"100","strike":"100","time_years":"1","rate":"0.05","dividend_yield":"0","volatility":"0.2","option_type":"call"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("price", d["result"]["price"], "delta", d["result"]["delta"]); assert float(d["result"]["price"])>0'

echo "== bonds =="
curl -sf http://127.0.0.1:8080/api/v1/fixed-income/bonds -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(len(d["bonds"]), d["bonds"][0]["isin"]); assert len(d["bonds"])>=3'

echo "== duration =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/fixed-income/duration \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"face":"100","coupon_rate":"0.05","yield_rate":"0.05","years_to_maturity":"5","frequency":"2"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("mac", d["result"]["macaulay_duration"], "px", d["result"]["dirty_price"])'

echo "== private markets =="
curl -sf http://127.0.0.1:8080/api/v1/private-markets/companies -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("cos", len(d["companies"])); assert len(d["companies"])>=1'
curl -sf http://127.0.0.1:8080/api/v1/private-markets/deals -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("deals", len(d["deals"])); assert len(d["deals"])>=1'

echo "== live gate =="
LTOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"live@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
curl -sf 'http://127.0.0.1:8080/api/v1/options/chain?ticker=AAPL' -H "Authorization: Bearer $LTOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); assert len(d["options"])==0; print("live options empty OK")'
curl -sf http://127.0.0.1:8080/api/v1/private-markets/companies -H "Authorization: Bearer $LTOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); assert len(d["companies"])==0; print("live private empty OK")'

echo "m8 smoke OK"
