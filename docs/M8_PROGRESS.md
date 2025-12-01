# M8 Implementation Progress

**Updated:** 2026-08-01  
**Status:** Options / FI / private markets depth shell runnable

## Delivered

| Item | Status |
|------|--------|
| `bhishma-derivatives` Black-Scholes + bond duration | Done + unit tests |
| Demo options chain seed + `GET /options/chain` | Done |
| `POST /options/bs` | Done |
| Demo bonds + `GET /fixed-income/bonds` | Done |
| `POST /fixed-income/duration` | Done |
| Private companies/deals seed + APIs | Done |
| Live plane empty-list gates | Done |
| `/terminal/options`, `/fixed-income`, `/private-markets` | Done |
| OpenAPI stubs + `scripts/wsl-smoke-m8.sh` | Done |

## Plane rules

- Demo/sandbox: synthetic options/FI/private stubs with clear notices.
- Live: empty lists (no silent fake vendor depth).
- Engines are plane-agnostic math models.

## Backlog

- Live OPRA / FI / FRED vendor adapters (requires licenses)
- Full vol surface grid / FI OEMS
- Licensed private markets coverage
- ~~Implied vol + macro shell~~ → done in completion pass
