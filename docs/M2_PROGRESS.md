# M2 Implementation Progress

**Updated:** 2026-08-01  
**Status:** Company + watchlists + demo quote stream runnable

## Delivered

| Item | Status |
|------|--------|
| Company profile API (`GET /companies/{id}`) | Done + smoke |
| OHLC history API (`GET /companies/{id}/history`) | Done + smoke |
| Company list + `/terminal/companies/[ticker]` UI + chart | Done |
| Watchlists CRUD + items + quote join | Done + smoke |
| Watchlist UI page + “Add to watchlist” on profile | Done |
| Nav / command palette / dashboard ticker → company | Done |
| Symbology resolve (`exchange_mic`, CIK, 409 candidates) | Done + smoke |
| `GET /market/quotes/{symbol}` | Done + smoke |
| Streaming WebSocket quotes (demo jitter) | Done + smoke |
| Gateway WS proxy (`/api/v1/market/stream`) | Done |
| Web `useQuoteStream` on dashboard + watchlists | Done |
| Sandbox adapter (delayed demo + optional HTTP) | Done |
| Sandbox tenant `sandbox@bhishma.local` | Done |
| Markets page (plane-aware quotes + stream) | Done |
| News shell (`GET /news` + UI) | Done |
| Live entitlements gate (`market.quotes.live`) | Done |
| Live HTTP adapter (no demo fallback) | Done |
| Live tenant `live@bhishma.local` (gated) | Done |

## Verified

- `pnpm --filter @bhishma/web test`
- API (gateway `:8080`): company, history, resolve, path quote, watchlist, WS tick
- DEMO labeling retained on stream frames and UI

## Try it

```text
http://localhost:3000
demo@bhishma.local / BhishmaDemo!23

Dashboard / Watchlists — prices tick with “simulated ticks”
Companies → AAPL → chart + Add to watchlist
Resolve SHOP without MIC → 409 candidates
```

## Fast local path

```bash
# WSL
scripts/wsl-start-binaries.sh
# or full smoke (install websockets for WS check):
#   pip install websockets
scripts/wsl-smoke-m2.sh

# Windows
pnpm --filter @bhishma/web dev
```

## Stream protocol

- URL: `ws://localhost:8080/api/v1/market/stream?access_token=<jwt>`
- Client: `{"op":"subscribe","tickers":["AAPL","NVDA"]}`
- Server: `{"type":"quote","data_plane":"demo","quote":{...}}` (ephemeral jitter, not written to DB)
