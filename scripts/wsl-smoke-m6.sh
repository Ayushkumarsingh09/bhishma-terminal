#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo test -p bhishma-corpfin
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== deals =="
curl -sf 'http://127.0.0.1:8080/api/v1/deals?status=closed' -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["deals"]), d["deals"][0]["acquirer_ticker"]); assert len(d["deals"])>=1'

echo "== ipo =="
curl -sf 'http://127.0.0.1:8080/api/v1/ipo?status=filed' -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["ipos"]), d["ipos"][0]["expected_ticker"]); assert len(d["ipos"])>=1'

echo "== accretion =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/corpfin/accretion \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"acquirer_net_income":"1000","acquirer_shares":"100","target_net_income":"200","offer_value":"2000","stock_pct":"0.4","acquirer_share_price":"50","synergies":"50","tax_rate":"0.25","debt_interest_rate":"0.05"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("pf_eps", d["result"]["pro_forma_eps"], "accretive", d["result"]["accretive"])'

echo "== lbo =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/corpfin/lbo \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"entry_ebitda":"100","entry_multiple":"10","entry_debt":"600","hold_years":"5","ebitda_growth":"0.05","annual_debt_paydown":"40","exit_multiple":"10"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("moic", d["result"]["moic"], "irr", d["result"]["irr"]); assert float(d["result"]["moic"])>1'

echo "== live gate =="
LTOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"live@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
curl -sf http://127.0.0.1:8080/api/v1/deals -H "Authorization: Bearer $LTOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["deals"])); assert len(d["deals"])==0'
curl -sf http://127.0.0.1:8080/api/v1/ipo -H "Authorization: Bearer $LTOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["ipos"])); assert len(d["ipos"])==0'

echo "m6 smoke OK"
