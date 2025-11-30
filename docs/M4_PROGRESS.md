# M4 Implementation Progress

**Updated:** 2026-08-01  
**Status:** Portfolio & risk shell runnable (holdings, VaR, stress)

## Delivered

| Item | Status |
|------|--------|
| `bhishma-risk` historical VaR + stress engines (decimal strings) | Done + unit tests |
| `portfolios` / `portfolio_holdings` schema + demo “Core Equity” seed | Done |
| `GET/POST /api/v1/portfolios` | Done |
| `GET /api/v1/portfolios/{id}` (marked book) | Done |
| `POST /api/v1/portfolios/{id}/holdings` | Done |
| `POST .../risk/var` + `.../risk/stress` | Done |
| `/terminal/portfolios` UI + nav | Done |
| OpenAPI stubs for portfolio routes | Done |
| `scripts/wsl-smoke-m4.sh` | Done |

## Plane rules

- **Demo / sandbox:** marks from seed quotes; VaR uses synthetic daily returns derived from `change_pct` (clearly labeled).
- **Live:** holdings persist; marks/VaR/stress **refuse** silent demo fallbacks.

## Backlog

- Position-level risk contribution (optional deeper analytics)
- ~~Return history / performance / rebalance~~ → done in completion pass (`docs/COMPLETION.md`)
