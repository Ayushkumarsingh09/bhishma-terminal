#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
sed -i 's/\r$//' "$0" 2>/dev/null || true
cargo test -p bhishma-market --lib
cargo build -p bhishma-platform -p bhishma-gateway
