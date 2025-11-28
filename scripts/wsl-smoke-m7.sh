#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
cargo test -p bhishma-platform report_pdf:: --lib
cargo build -p bhishma-platform -p bhishma-gateway
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== report PDF =="
RID=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/reports \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ticker":"AAPL","report_type":"company_brief"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["status"], d["byte_size"]); assert d["status"]=="completed"; print(d["id"])' | tail -n1)
curl -sf "http://127.0.0.1:8080/api/v1/reports/$RID/download" -H "Authorization: Bearer $TOKEN" -o /tmp/bhishma-brief.pdf
python3 -c 'import pathlib; b=pathlib.Path("/tmp/bhishma-brief.pdf").read_bytes(); assert b.startswith(b"%PDF"); print("pdf_bytes", len(b))'

echo "== demo admin denied =="
CODE=$(curl -s -o /tmp/admin-deny.json -w '%{http_code}' \
  http://127.0.0.1:8080/api/v1/admin/users -H "Authorization: Bearer $TOKEN")
echo "demo_admin_http=$CODE"
test "$CODE" = "403"

echo "== admin login =="
ATOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"admin@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); assert "Admin" in d["user"]["roles"]; print(d["access_token"])')

curl -sf http://127.0.0.1:8080/api/v1/admin/users -H "Authorization: Bearer $ATOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("users", len(d)); assert len(d)>=2'

curl -sf -X PATCH http://127.0.0.1:8080/api/v1/admin/feature-flags \
  -H "Authorization: Bearer $ATOKEN" -H 'content-type: application/json' \
  -d '{"key":"reports_pdf","enabled":true}' \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("flag", d["key"], d["enabled"])'

KEY=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/admin/api-keys \
  -H "Authorization: Bearer $ATOKEN" -H 'content-type: application/json' \
  -d '{"name":"smoke-key","scopes":["read"]}')
echo "$KEY" | python3 -c 'import sys,json; d=json.load(sys.stdin); print("prefix", d["key_prefix"]); assert d["secret"].startswith("bhishma_sk_"); print(d["id"])'
KID=$(echo "$KEY" | python3 -c 'import sys,json; print(json.load(sys.stdin)["id"])')
curl -sf -X POST "http://127.0.0.1:8080/api/v1/admin/api-keys/$KID/revoke" \
  -H "Authorization: Bearer $ATOKEN" | python3 -c 'import sys,json; print(json.load(sys.stdin))'

test -f "$ROOT/deploy/k8s/platform.yaml" && echo "k8s manifests OK"
test -f "$ROOT/docs/STAGING_DEPLOY.md" && echo "staging docs OK"

echo "m7 smoke OK"
