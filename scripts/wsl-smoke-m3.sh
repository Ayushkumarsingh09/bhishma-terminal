#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

echo "== live gate (expect empty quotes) =="
LIVE=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"live@bhishma.local","password":"BhishmaDemo!23"}')
echo "$LIVE" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["user"]["email"], d["user"]["data_plane"])'
LTOKEN=$(echo "$LIVE" | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
curl -sf http://127.0.0.1:8080/api/v1/market/quotes -H "Authorization: Bearer $LTOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], "n=", len(d["quotes"])); assert len(d["quotes"])==0; print(d["notice"][:80])'

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== filings list =="
curl -sf 'http://127.0.0.1:8080/api/v1/filings?ticker=AAPL' -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], len(d["filings"]), d["filings"][0]["form_type"] if d["filings"] else "none")'

echo "== edgar ingest AAPL (network) =="
set +e
INGEST=$(curl -s -X POST http://127.0.0.1:8080/api/v1/admin/filings/ingest \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ticker":"AAPL","limit":3}')
CODE=$?
set -e
if [ $CODE -eq 0 ]; then
  echo "$INGEST" | python3 -c 'import sys,json; d=json.load(sys.stdin); print("upserted", d.get("upserted"), d.get("cik"))' || echo "$INGEST"
else
  echo "EDGAR ingest skipped/failed (network or SEC UA) — metadata seed still OK"
fi

echo "== statements AAPL =="
curl -sf http://127.0.0.1:8080/api/v1/companies/AAPL/statements -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["ticker"], "facts", len(d["facts"]))'

echo "== screen Technology =="
curl -sf 'http://127.0.0.1:8080/api/v1/screen?sector=Technology&min_revenue=100000' -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("hits", len(d["results"]), [r["ticker"] for r in d["results"]])'

echo "== dcf =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/valuation/dcf \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"fcf":["100","100"],"wacc":"0.10","terminal_growth":"0.02","net_debt":"50","shares":"10"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["result"]["value_per_share"], d["result"]["enterprise_value"])'

echo "== sensitivity =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/valuation/dcf/sensitivity \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"base":{"fcf":["100"],"wacc":"0.10","terminal_growth":"0.02","net_debt":"0","shares":"10"},"waccs":["0.09","0.10"],"growths":["0.01","0.02"]}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("cells", len(d["result"]["cells"]))'

echo "== comps =="
curl -sf -X POST http://127.0.0.1:8080/api/v1/valuation/comps \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '[{"ticker":"A","enterprise_value":"200","revenue":"100","ebitda":"50","net_income":"20","equity_value":"180"},{"ticker":"B","enterprise_value":"300","revenue":"100","ebitda":"60","net_income":"30","equity_value":"250"}]' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("median_ev_rev", d["result"]["median_ev_revenue"])'

echo "== statements xlsx =="
curl -sf http://127.0.0.1:8080/api/v1/companies/AAPL/statements/export.xlsx \
  -H "Authorization: Bearer $TOKEN" -o /tmp/aapl-statements.xlsx
python3 -c 'import os; print("xlsx_bytes", os.path.getsize("/tmp/aapl-statements.xlsx"))'
test -f data/object-store/filings/demo/0000320193/submissions-recent.json && echo "object_store_local OK" || echo "object_store_local pending (ingest may have failed earlier)"

echo "m3 smoke OK"
