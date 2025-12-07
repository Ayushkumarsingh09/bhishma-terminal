#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
bash "$ROOT/scripts/wsl-start-binaries.sh"

TOKEN=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"demo@bhishma.local","password":"BhishmaDemo!23"}' \
  | python3 -c 'import sys,json; print(json.load(sys.stdin)["access_token"])')

echo "== company AAPL =="
curl -sf http://127.0.0.1:8080/api/v1/companies/AAPL \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["ticker"], d["quote"]["last_price"], d["summary"][:50])'

echo "== history =="
curl -sf 'http://127.0.0.1:8080/api/v1/companies/AAPL/history?range=1M' \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print("bars", len(d["bars"]))'

echo "== resolve AAPL =="
curl -sf 'http://127.0.0.1:8080/api/v1/symbology/resolve?ticker=AAPL' \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["ticker"], d["exchange_mic"], d["instrument_id"])'

echo "== resolve SHOP ambiguity (expect 409) =="
CODE=$(curl -s -o /tmp/bhishma_shop.json -w '%{http_code}' \
  'http://127.0.0.1:8080/api/v1/symbology/resolve?ticker=SHOP' \
  -H "Authorization: Bearer $TOKEN")
echo "status=$CODE"
python3 -c 'import json; d=json.load(open("/tmp/bhishma_shop.json")); print("candidates", len(d.get("candidates", [])))'
test "$CODE" = "409"

echo "== resolve SHOP+XNAS =="
curl -sf 'http://127.0.0.1:8080/api/v1/symbology/resolve?ticker=SHOP&exchange_mic=XNAS' \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["ticker"], d["exchange_mic"])'

echo "== path quote AAPL =="
curl -sf http://127.0.0.1:8080/api/v1/market/quotes/AAPL \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["ticker"], d["last_price"])'

echo "== watchlist =="
WL=$(curl -sf -X POST http://127.0.0.1:8080/api/v1/watchlists \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d "{\"name\":\"Core-$(date +%s)\"}")
echo "$WL"
WID=$(echo "$WL" | python3 -c 'import sys,json; print(json.load(sys.stdin)["id"])')
curl -sf -X POST "http://127.0.0.1:8080/api/v1/watchlists/$WID/items" \
  -H "Authorization: Bearer $TOKEN" -H 'content-type: application/json' \
  -d '{"ticker":"NVDA"}' >/dev/null
curl -sf "http://127.0.0.1:8080/api/v1/watchlists/$WID" \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["name"], [i["ticker"] for i in d["items"]])'

echo "== news =="
curl -sf 'http://127.0.0.1:8080/api/v1/news?ticker=AAPL' \
  -H "Authorization: Bearer $TOKEN" \
  | python3 -c 'import sys,json; d=json.load(sys.stdin); print(d["data_plane"], "items", len(d["items"]), d["items"][0]["headline"][:48] if d["items"] else "none")'

echo "== websocket quote tick =="
python3 <<PY
import asyncio, json, sys
try:
    import websockets
except ImportError:
    print("websockets not installed — skipping WS smoke")
    sys.exit(0)

async def main():
    uri = f"ws://127.0.0.1:8080/api/v1/market/stream?access_token={'''$TOKEN'''}"
    async with websockets.connect(uri) as ws:
        await ws.send(json.dumps({"op": "subscribe", "tickers": ["AAPL"]}))
        for _ in range(20):
            raw = await asyncio.wait_for(ws.recv(), timeout=5)
            msg = json.loads(raw)
            if msg.get("type") == "quote":
                q = msg["quote"]
                print("tick", q["ticker"], q["last_price"], msg.get("data_plane"))
                return
        raise SystemExit("no quote frame received")

asyncio.run(main())
PY

echo "M2 smoke OK"
