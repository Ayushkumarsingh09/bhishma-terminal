#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo test -p bhishma-risk -p bhishma-corpfin -p bhishma-derivatives
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

PID=$(curl -sf http://127.0.0.1:8080/api/v1/portfolios -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["portfolios"][0]["id"])')

echo "== performance =="
curl -sf "http://127.0.0.1:8080/api/v1/portfolios/$PID/performance" -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("obs", d["observations"], "ret", d["total_return"]); assert d["observations"]>=5'

echo "== rebalance =="
curl -sf -X POST "http://127.0.0.1:8080/api/v1/portfolios/$PID/rebalance" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' -d '{}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("trades", len(d["result"]["trades"])); assert len(d["result"]["trades"])>=1'

echo "== transcripts =="
curl -sf 'http://127.0.0.1:8080/api/v1/research/transcripts?ticker=AAPL' -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(len(d["transcripts"])); assert len(d["transcripts"])>=1'

echo "== verify =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/research/verify \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ticker":"AAPL","claimed_last_price":"198.450000"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("verified", d["verified"]); assert d["verified"] is True'

echo "== fairness inputs =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/corpfin/fairness-inputs \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"acquirer_ticker":"MSFT","target_ticker":"ATVI","accretion":{"acquirer_net_income":"1000","acquirer_shares":"100","target_net_income":"200","offer_value":"2000","stock_pct":"0.4","acquirer_share_price":"50","synergies":"50","tax_rate":"0.25","debt_interest_rate":"0.05"}}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["result"]["acquirer_ticker"], len(d["result"]["notes"]))'

echo "== pptx report =="
RID=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/reports \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ticker":"AAPL","report_type":"company_brief_pptx"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); assert d["status"]=="completed"; print(d["id"])')
curl -sf "http://127.0.0.1:8080/api/v1/reports/$RID/download" -H "Authorization: Bearer $TOKEN" -o /tmp/brief.pptx
python3 -c 'import pathlib; b=pathlib.Path("/tmp/brief.pptx").read_bytes(); assert b[:2]==b"PK"; print("pptx_bytes", len(b))'

echo "== api key auth =="
ATOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"admin@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
SECRET=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/admin/api-keys \
  -H "Authorization: Bearer $ATOKEN" -H 'content-type: application/json' \
  -d '{"name":"complete-smoke","scopes":["read"]}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["secret"])')
curl -sf http://127.0.0.1:8080/api/v1/auth/me -H "Authorization: Bearer $SECRET" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("api_key_user", d["email"]); assert d["email"]=="admin@bhishma.local"'

echo "== implied vol =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/options/iv \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"spot":"100","strike":"100","time_years":"1","rate":"0.05","dividend_yield":"0","option_price":"10.45058357","option_type":"call"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("iv", d["result"]["implied_volatility"]); assert float(d["result"]["implied_volatility"])>0.1'

echo "== macro =="
curl -sf http://127.0.0.1:8080/api/v1/macro/series -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(len(d["series"])); assert len(d["series"])>=3'

echo "completion smoke OK"
