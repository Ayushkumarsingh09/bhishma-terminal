# Bhishma — Module → Service → Route Ownership

**Document ID:** BHISHMA-DOC-06  
**Version:** 1.0.0  
**Status:** Binding (supersedes generic CRUD templates in `02`)  
**Effective:** 2026-08-01  
**Resolves:** Architecture Review C-04, C-06, C-07, C-08, R-02, S-01

---

## 1. Deployable Topology by Phase

### M1–M3 (locked): Modular monolith

| Deployable | Language | Responsibility |
|------------|----------|----------------|
| `apps/web` | Next.js 15 | Institutional UI (RSC + client islands) |
| `services/gateway` | Rust (Axum) | **Edge only:** TLS termination (prod), JWT validation, rate limit, request ID, route to platform |
| `services/platform` | Rust (Axum) | Auth/session integration, RBAC, audit, admin, feature flags, demo tenant |
| `services/market` | Rust (Axum) | Symbology, quotes, watchlists, WS fan-out, market normalization |
| `services/fundamentals` | Rust (Axum) | Companies, filings ingest hooks, statements, screening read models (M3) |
| `apps/workers` | Rust | Async jobs: ingest, exports, indexers (expand over milestones) |
| Data | — | PostgreSQL, Redis, MinIO (object storage). ES/CH/Kafka **deferred** until justified |

Optional thin aggregation: Next.js server components / route handlers act as BFF for dashboard fan-in. No separate `apps/api` service required in M1–M3.

### M4+ (extract when justified)

Extract independent services when a bounded context has distinct scale, team, or failure domain: `portfolio`, `risk`, `ai`, `reporting`, `notifications`, `search` (Elasticsearch), analytics→ClickHouse, Kafka event bus.

---

## 2. Packages vs Services (C-07)

| Layer | May contain | Must not contain |
|-------|-------------|------------------|
| `packages/*` | Pure domain math, shared types, UI primitives, chart wrappers, proto/OpenAPI types | DB access, HTTP servers, vendor SDK IO, secrets |
| `services/*` | Adapters, repositories, HTTP/gRPC/WS, messaging, cache | Duplicated formula logic that belongs in packages |

Financial engines (`valuation`, `risk`, `analytics` math) live in **packages** first; services orchestrate IO around them.

---

## 3. Gateway Rules (C-04, C-05)

`services/gateway` is **not** a domain service.

**Allowed:** routing, authn validation (JWT via JWKS from platform/auth), rate limiting, CORS, request ID, proxy timeouts, WAF headers.

**Forbidden:** business tables, Kafka outbox for domain events, `/api/v1/gateway/entities` CRUD, ownership of companies/quotes/portfolios.

Identity authority: **`services/platform`** (auth module). Gateway validates tokens; platform issues/rotates them and owns users/roles.

**Trust pattern (locked):**

1. Client → Gateway with `Authorization: Bearer <access_jwt>`  
2. Gateway validates signature/exp/issuer against platform JWKS  
3. Gateway forwards `X-Bhishma-User-Id`, `X-Bhishma-Org-Id`, `X-Bhishma-Roles`, `X-Request-Id` over internal network  
4. Platform/market/fundamentals **re-validate** JWT *or* verify internal mTLS + signed identity headers (M1: re-validate JWT; M7: mTLS)

---

## 4. REST Path Taxonomy (C-06)

Canonical public API shape:

```text
/api/v1/{bounded_context}/{resource}[/{id}][/{action}]
```

Examples:

| Method | Path | Owner deployable |
|--------|------|------------------|
| GET | `/api/v1/dashboard/overview` | platform (aggregates) + market/fundamentals |
| GET | `/api/v1/market/quotes/{symbol}` | market |
| GET | `/api/v1/market/watchlists` | market |
| WS | `/ws/v1/market/quotes` | market (via gateway upgrade) |
| GET | `/api/v1/companies/{id}` | fundamentals |
| GET | `/api/v1/companies/{id}/statements` | fundamentals (M3) |
| POST | `/api/v1/valuation/dcf` | fundamentals or valuation extract (M3+) |
| GET | `/api/v1/auth/me` | platform |
| GET | `/api/v1/admin/users` | platform |

**Non-goals:** Generic `/entities`, `/snapshots`, `/versions` resource bags per service.

gRPC: internal service-to-service only under `bhishma.{context}.v1`. Browser clients use REST/WS.

GraphQL: **deferred** (M7+). Not in M1–M6 scope.

---

## 5. Module Ownership Matrix

Legend: **Shell** = nav/route placeholder behind flag; **MVP** = usable institutional path; **GA** = hardened; **—** = out of milestone.

| Product module | Primary agent | M1–M3 deployable | M1 | M2 | M3 | M4 | M5 | M6 | M7 |
|----------------|---------------|------------------|----|----|----|----|----|----|-----|
| Security / Auth | 10, 2 | platform | MVP | GA | GA | GA | GA | GA | GA |
| Admin | 10, 2 | platform | Shell | Shell | Shell | Shell | Shell | Shell | MVP |
| Dashboard | 3, 2 | platform + market | MVP (demo) | MVP | GA | GA | GA | GA | GA |
| Global Search | 2, 3 | platform→fundamentals | Shell (PG) | MVP | MVP | MVP | MVP | MVP | GA (ES) |
| Market Data | 6 | market | Shell | MVP | GA | GA | GA | GA | GA |
| Company Profile | 2, 3 | fundamentals | Shell | MVP | GA | GA | GA | GA | GA |
| Visualization / Charts | 3, 6 | web + packages/charts | Shell | MVP | GA | GA | GA | GA | GA |
| Watchlists | 6, 3 | market | — | MVP | GA | GA | GA | GA | GA |
| News | 2, 6 | fundamentals/news | — | Shell | MVP | MVP | GA | GA | GA |
| Alerts | 2, 7 | platform + workers | — | Shell | Shell | MVP | MVP | MVP | GA |
| SEC Filings | 2, 8 | fundamentals | — | — | MVP | GA | GA | GA | GA |
| Financial Statements | 5, 2 | fundamentals | — | — | MVP | GA | GA | GA | GA |
| Screening | 2, 5 | fundamentals | — | — | MVP | GA | GA | GA | GA |
| Valuation | 5 | packages + fundamentals | — | — | MVP | GA | GA | GA | GA |
| Portfolio | 5, 2 | portfolio extract | — | — | — | MVP | GA | GA | GA |
| Risk | 5 | risk extract / packages | — | — | — | MVP | GA | GA | GA |
| Research & AI | 4 | ai extract / workers | — | — | — | — | MVP | GA | GA |
| Earnings Analysis | 4, 5 | ai + fundamentals | — | — | — | — | MVP | GA | GA |
| M&A | 5, 2 | fundamentals/deals | — | — | — | — | — | MVP | GA |
| IPO | 5, 2 | fundamentals/deals | — | — | — | — | — | MVP | GA |
| Reports | 2, 7 | reporting worker | — | — | Shell | Shell | Shell | Shell | MVP |
| API Platform (keys) | 10, 2 | platform | Shell | Shell | Shell | Shell | Shell | Shell | MVP |
| Options | 5, 6 | market | — | — | — | — | — | — | Shell/M8 |
| Fixed Income | 5, 6 | market | — | — | — | — | — | — | Shell/M8 |
| Macro | 6, 2 | market/fundamentals | — | Shell | Shell | MVP | MVP | MVP | GA |

---

## 6. Agent ↔ Module RACI (summary)

- **Financial Engineer (5):** accountable for Valuation, Risk, Portfolio math, Statements ratios, M&A/IPO models.  
- **Market Data Engineer (6):** accountable for quotes, symbology, WS, watchlists, options/FI feeds later.  
- **AI Engineer (4):** accountable for copilot, RAG, citations, MCP AuthZ with Security.  
- **Frontend (3):** accountable for UX consistency across all modules.  
- **Backend (2):** accountable for API consistency and service orchestration.  
- **Database (8):** accountable for schemas/migrations/RLS.  
- **Security (10):** accountable for RBAC, audit, secrets across all.  
- **DevOps (7):** accountable for deployability continuously.  
- **QA (9):** accountable for coverage improvement every milestone.  
- **Performance (12):** accountable for budgets at GA of each milestone.  
- **Docs (11):** accountable for sync on every merge.  
- **Principal (1):** accountable for conflicts and milestone exit.

---

## 7. Change Control

Ownership changes require Principal Architect approval + ADR if deployable topology changes.
