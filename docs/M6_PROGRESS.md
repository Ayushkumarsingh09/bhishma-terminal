# M6 Implementation Progress

**Updated:** 2026-08-01  
**Status:** M&A / IPO / corpfin shell runnable

## Delivered

| Item | Status |
|------|--------|
| `bhishma-corpfin` accretion/dilution + simplified LBO | Done + unit tests |
| `deals` table + demo precedents | Done |
| `ipo_pipeline` table + demo calendar | Done |
| `GET /api/v1/deals` (+ status/sector filters) | Done |
| `GET /api/v1/ipo` (+ status filter) | Done |
| `POST /api/v1/corpfin/accretion` | Done |
| `POST /api/v1/corpfin/lbo` | Done |
| Live plane empty-list gate for deals/IPO | Done |
| `/terminal/deals`, `/ipo`, `/corpfin` UI + nav | Done |
| OpenAPI stubs + `scripts/wsl-smoke-m6.sh` | Done |

## Plane rules

- **Demo / sandbox:** curated deal + IPO stubs with clear notices.
- **Live:** empty lists (no silent fake M&A/IPO wire).
- Engines are plane-agnostic math; labeled as model estimates, **not** fairness opinions.

## Backlog

- Full covenant engine (beyond yearly schedule)
- Deeper precedent comps analytics
- ~~LBO schedule + fairness inputs pack~~ → done in completion pass
