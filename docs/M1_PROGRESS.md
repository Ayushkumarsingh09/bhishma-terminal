# M1 Implementation Progress

**Updated:** 2026-08-01  
**Status:** Core M1 runnable via WSL (Postgres + Rust binaries + web)

## Delivered

| Epic | Item | Status |
|------|------|--------|
| BH-E010 | Monorepo (Cargo workspace + pnpm) | Done |
| BH-E011 | Compose file + WSL Postgres path | Done |
| BH-E012 | Login + JWT + RBAC + `/auth/me` | Done + tested |
| BH-E013 | Audit log on login/logout/deny | Done + tested |
| BH-E013b | Admin `GET /api/v1/audit` | Done + tested |
| BH-E014 | Institutional web shell + command palette | Done |
| BH-E015 | Demo dashboard overview | Done + smoke |
| BH-E016 | Demo seed + `bhishma-market` port/adapter | Done |
| BH-E017 | PG-backed search | Done |
| BH-E018 | Feature flags + `data_plane` | Done |
| BH-E019 | Prometheus `/metrics` | Done + tested |
| BH-E020 | OpenAPI + runbooks | Done |
| M2 prep | `GET /api/v1/market/quotes` (demo plane) | Done + smoke |

## Verified

- `pnpm --filter @bhishma/web test` — pass (5 tests)
- `cargo test --workspace` (WSL) — pass
- `cargo test -p bhishma-platform -- --ignored` with `DATABASE_URL` — pass (3)
- Live smoke (WSL binaries):
  - `GET /healthz` platform + gateway OK
  - login `demo@bhishma.local` → `data_plane=demo`
  - dashboard returns indices/gainers with DEMO notice
  - market quote `AAPL` → `198.450000`

## Fast local path (recommended on this machine)

```bash
# WSL
scripts/wsl-setup-postgres.sh
# build once
cd /mnt/d/Cursor/Finance/Bhishma\ Terminal && cargo build -p bhishma-platform -p bhishma-gateway
scripts/wsl-start-binaries.sh

# Windows
pnpm dev:web
# http://localhost:3000
# demo@bhishma.local / BhishmaDemo!23
```

## Notes

- Windows host lacks MSVC/MinGW linker; **build Rust in WSL**.
- Docker Hub pulls were flaky; **native Postgres in WSL** unblocks M1.
- Docker Compose remains the canonical path when registry access works.
