# M7 Implementation Progress

**Updated:** 2026-08-01  
**Status:** Reports + admin + K8s staging shell runnable

## Delivered

| Item | Status |
|------|--------|
| Report jobs + company brief PDF (object store) | Done |
| `GET/POST /api/v1/reports`, download | Done |
| Admin users / roles / feature-flag patch | Done |
| API keys create / list / revoke | Done |
| Seed `admin@bhishma.local` (Admin role) | Done |
| `/terminal/reports` + `/terminal/admin` UI | Done |
| `deploy/k8s/*` + `docs/STAGING_DEPLOY.md` | Done |
| OpenAPI stubs + `scripts/wsl-smoke-m7.sh` | Done |

## Logins

| Email | Password | Notes |
|-------|----------|-------|
| `demo@bhishma.local` | `BhishmaDemo!23` | Analyst — reports OK, admin 403 |
| `admin@bhishma.local` | `BhishmaDemo!23` | Admin — flags + API keys |

## Backlog

- Elasticsearch search upgrade
- Kafka backbone / SOC2 evidence pack
- ~~PPTX + API-key Bearer auth~~ → done in completion pass
