#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
# shellcheck disable=SC1091
source "$HOME/.cargo/env"

export DATABASE_URL="${DATABASE_URL:-postgres://bhishma:bhishma@127.0.0.1:5432/bhishma}"
export BHISHMA_JWT_SECRET="${BHISHMA_JWT_SECRET:-dev-only-change-me-bhishma-jwt-secret-32b}"
export BHISHMA_JWT_ISSUER="${BHISHMA_JWT_ISSUER:-bhishma-platform}"
export PLATFORM_LISTEN_ADDR="${PLATFORM_LISTEN_ADDR:-0.0.0.0:8081}"
export GATEWAY_LISTEN_ADDR="${GATEWAY_LISTEN_ADDR:-0.0.0.0:8080}"
export PLATFORM_BASE_URL="${PLATFORM_BASE_URL:-http://127.0.0.1:8081}"
export RUST_LOG="${RUST_LOG:-info,sqlx=warn}"

"$ROOT/scripts/wsl-setup-postgres.sh"

cargo build -p bhishma-platform -p bhishma-gateway

pkill -f '[b]hishma-platform' || true
pkill -f '[b]hishma-gateway' || true

cargo run -p bhishma-platform > /tmp/bhishma-platform.log 2>&1 &
sleep 2
cargo run -p bhishma-gateway > /tmp/bhishma-gateway.log 2>&1 &
sleep 2

curl -sf http://127.0.0.1:8080/healthz
echo
TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')
curl -sf http://127.0.0.1:8080/api/v1/dashboard/overview -H "Authorization: Bearer $TOKEN" | python3 -m json.tool | head -40
echo
echo "Stack up. Logs: /tmp/bhishma-platform.log /tmp/bhishma-gateway.log"
