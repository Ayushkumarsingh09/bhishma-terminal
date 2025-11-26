#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

pkill -f '[b]hishma-platform' 2>/dev/null || true
pkill -f '[b]hishma-gateway' 2>/dev/null || true
sleep 1

test -x target/debug/bhishma-platform
test -x target/debug/bhishma-gateway

export DATABASE_URL="${DATABASE_URL:-postgres://bhishma:bhishma@127.0.0.1:5432/bhishma}"
export BHISHMA_JWT_SECRET="${BHISHMA_JWT_SECRET:-dev-only-change-me-bhishma-jwt-secret-32b}"
export BHISHMA_JWT_ISSUER="${BHISHMA_JWT_ISSUER:-bhishma-platform}"
export PLATFORM_LISTEN_ADDR="${PLATFORM_LISTEN_ADDR:-0.0.0.0:8081}"
export GATEWAY_LISTEN_ADDR="${GATEWAY_LISTEN_ADDR:-0.0.0.0:8080}"
export PLATFORM_BASE_URL="${PLATFORM_BASE_URL:-http://127.0.0.1:8081}"
export RUST_LOG="${RUST_LOG:-info,sqlx=warn}"

sudo service postgresql start >/dev/null 2>&1 || true

nohup ./target/debug/bhishma-platform > /tmp/bhishma-platform.log 2>&1 &
echo "platform pid $!"
sleep 2
nohup ./target/debug/bhishma-gateway > /tmp/bhishma-gateway.log 2>&1 &
echo "gateway pid $!"
sleep 2

echo "== platform health =="
curl -sf http://127.0.0.1:8081/healthz
echo
echo "== gateway health =="
curl -sf http://127.0.0.1:8080/healthz
echo
echo "== login =="
RESP=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}')
echo "$RESP" | python3 -c 'import sys,json; d=json.load(sys.stdin); print("user", d["user"]["email"], "plane", d["user"]["data_plane"]); open("/tmp/bhishma.token","w").write(d["access_token"])'
TOKEN=$(cat /tmp/bhishma.token)
echo "== dashboard =="
curl -sf http://127.0.0.1:8080/api/v1/dashboard/overview -H "Authorization: Bearer $TOKEN" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["notice"]); print("indices", len(d["indices"]), "gainers", len(d["top_gainers"]))'
echo "== market quote AAPL =="
curl -sf "http://127.0.0.1:8080/api/v1/market/quotes?ticker=AAPL" -H "Authorization: Bearer $TOKEN" | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], d["quotes"][0]["ticker"], d["quotes"][0]["last_price"])'
echo "OK"
