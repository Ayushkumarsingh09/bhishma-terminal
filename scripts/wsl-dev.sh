#!/usr/bin/env bash
# Fast path: build & run Bhishma backend inside WSL (Linux linker works).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ ! -f "$HOME/.cargo/env" ]]; then
  echo "Install Rust first: curl https://sh.rustup.rs -sSf | sh"
  exit 1
fi
# shellcheck disable=SC1091
source "$HOME/.cargo/env"

export DATABASE_URL="${DATABASE_URL:-postgres://bhishma:bhishma@127.0.0.1:5432/bhishma}"
export BHISHMA_JWT_SECRET="${BHISHMA_JWT_SECRET:-dev-only-change-me-bhishma-jwt-secret-32b}"
export BHISHMA_JWT_ISSUER="${BHISHMA_JWT_ISSUER:-bhishma-platform}"
export PLATFORM_BASE_URL="${PLATFORM_BASE_URL:-http://127.0.0.1:8081}"

echo "==> compose infra"
docker compose up -d postgres redis minio

echo "==> waiting for postgres"
for i in $(seq 1 30); do
  if docker compose exec -T postgres pg_isready -U bhishma -d bhishma >/dev/null 2>&1; then
    break
  fi
  sleep 1
done

echo "==> cargo test"
cargo test --workspace

echo "==> start platform (background) + gateway"
cargo build -p bhishma-platform -p bhishma-gateway
pkill -f bhishma-platform || true
pkill -f bhishma-gateway || true
cargo run -p bhishma-platform > /tmp/bhishma-platform.log 2>&1 &
sleep 2
cargo run -p bhishma-gateway > /tmp/bhishma-gateway.log 2>&1 &
sleep 1
curl -sS http://127.0.0.1:8080/healthz || true
echo
echo "Logs: /tmp/bhishma-platform.log /tmp/bhishma-gateway.log"
echo "Login via web: pnpm dev:web (Windows or WSL node)"
