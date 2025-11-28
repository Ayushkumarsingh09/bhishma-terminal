# Bhishma — System Architecture

**Document ID:** BHISHMA-DOC-02  
**Version:** 1.1.0  
**Last Updated:** 2026-08-01

## Canonical Overrides (Binding — 2026-08-01)

> **Read first.** These overrides supersede conflicting template text later in this file (generic per-service CRUD, gateway-as-domain-service, “Dependencies: gateway (auth)” on every service, ADRs 0016–0060 boilerplate).

1. **SoT hierarchy:** `00_ENGINEERING_OPERATING_MODEL.md` → `docs/adr/*` → `06_MODULE_SERVICE_OWNERSHIP.md` → this file.  
2. **M1–M3 topology:** Modular monolith per **ADR-0001** — deployables: `gateway` (edge only), `platform`, `market`, `fundamentals`, `apps/web`, `apps/workers` + PostgreSQL, Redis, MinIO.  
3. **Gateway:** No business tables, no `/api/v1/gateway/entities` domain CRUD. See §API Gateway below and `06`.  
4. **Auth trust:** **ADR-0002** — platform issues tokens; gateway validates; services re-validate JWT in M1–M3.  
5. **API shape:** `/api/v1/{bounded_context}/{resource}` — not generic `/entities|/snapshots` bags.  
6. **Packages vs services:** packages = pure domain; services = IO (`06` §2).  
7. **Data planes:** `07_DATA_PLANES_AND_SOURCES.md`.  
8. **Kafka / Elasticsearch / ClickHouse:** deferred until ADR-0005 triggers (still part of target architecture).  
9. **AI runtime:** Python worker at M5 per **ADR-0003**.  
10. **Object storage:** MinIO/S3 from M1 per **ADR-0004**.

## Executive Summary

Bhishma follows **Clean Architecture** and **DDD** with a monorepo (`apps/`, `packages/`, `services/`). **Target** architecture uses independently deployable Rust services behind an API gateway; **M1–M3 delivery** uses a modular monolith (ADR-0001) that preserves module boundaries for later extraction. Next.js 15 powers the institutional UI.

## Technology Stack

### Frontend

Next.js 15, React 19, TypeScript (strict), TailwindCSS, shadcn/ui, TanStack Query, Zustand, TradingView Lightweight Charts, AG Grid (enterprise-style patterns), Framer Motion.

### Backend

Rust (Axum), Tokio, tonic (gRPC), SQLx, redis crate, rdkafka, reqwest, tracing.

### Data

PostgreSQL (OLTP), Redis (cache/sessions), ClickHouse (analytics/time-series), Elasticsearch (search), pgvector (embeddings).

### Messaging & Streaming

Apache Kafka for domain events and market data fan-out.

### AI

OpenAI + pluggable local LLM; LangGraph orchestration; RAG with pgvector; MCP tool servers.

### Infrastructure

Docker, Docker Compose (local), Kubernetes manifests, GitHub Actions, Prometheus, Grafana, Loki, OpenTelemetry.

## Repository Layout

```text

Bhishma/

├── apps/

│   ├── web/          # Next.js institutional UI

│   ├── api/          # BFF optional aggregation layer

│   └── workers/      # async consumers, schedulers

├── packages/

│   ├── ui/ charts/ analytics/ valuation/ risk/ ai/ marketdata/ auth/ common/

├── services/         # Rust microservices (one folder each)

├── infra/            # k8s, terraform-ready, observability

├── docs/             # product & architecture specifications

├── sdk/              # TS/Rust client SDKs

├── scripts/ deploy/ tests/

└── docker-compose.yml

```

## Clean Architecture Layers

1. **Domain** — entities, value objects, domain services (no IO).

2. **Application** — use cases, DTO mapping, transaction boundaries.

3. **Infrastructure** — DB, cache, messaging, external APIs.

4. **Interface** — HTTP/gRPC/WS handlers, presenters.

## Microservices Catalog

### Service: `gateway`

**Purpose:** Own `gateway` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/gateway/*` — OpenAPI 3.1.

**gRPC:** `bhishma.gateway.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.gateway.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:gateway:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `gateway` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `gateway`

- **GET** `/api/v1/gateway/entities` — operation `gateway.entities.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/entities` — operation `gateway.entities.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/entities` — operation `gateway.entities.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/entities` — operation `gateway.entities.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/entities` — operation `gateway.entities.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/snapshots` — operation `gateway.snapshots.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/snapshots` — operation `gateway.snapshots.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/snapshots` — operation `gateway.snapshots.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/snapshots` — operation `gateway.snapshots.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/snapshots` — operation `gateway.snapshots.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/exports` — operation `gateway.exports.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/exports` — operation `gateway.exports.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/exports` — operation `gateway.exports.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/exports` — operation `gateway.exports.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/exports` — operation `gateway.exports.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/batch` — operation `gateway.batch.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/batch` — operation `gateway.batch.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/batch` — operation `gateway.batch.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/batch` — operation `gateway.batch.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/batch` — operation `gateway.batch.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/search` — operation `gateway.search.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/search` — operation `gateway.search.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/search` — operation `gateway.search.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/search` — operation `gateway.search.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/search` — operation `gateway.search.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/metrics` — operation `gateway.metrics.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/metrics` — operation `gateway.metrics.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/metrics` — operation `gateway.metrics.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/metrics` — operation `gateway.metrics.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/metrics` — operation `gateway.metrics.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/health` — operation `gateway.health.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/health` — operation `gateway.health.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/health` — operation `gateway.health.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/health` — operation `gateway.health.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/health` — operation `gateway.health.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/config` — operation `gateway.config.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/config` — operation `gateway.config.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/config` — operation `gateway.config.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/config` — operation `gateway.config.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/config` — operation `gateway.config.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/subscriptions` — operation `gateway.subscriptions.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/subscriptions` — operation `gateway.subscriptions.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/subscriptions` — operation `gateway.subscriptions.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/subscriptions` — operation `gateway.subscriptions.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/subscriptions` — operation `gateway.subscriptions.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/audit` — operation `gateway.audit.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/audit` — operation `gateway.audit.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/audit` — operation `gateway.audit.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/audit` — operation `gateway.audit.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/audit` — operation `gateway.audit.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/gateway/versions` — operation `gateway.versions.get`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/gateway/versions` — operation `gateway.versions.post`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/gateway/versions` — operation `gateway.versions.put`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/gateway/versions` — operation `gateway.versions.patch`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/gateway/versions` — operation `gateway.versions.delete`; auth scope `gateway:read` or `gateway:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `gateway.gateway_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `gateway.gateway_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `auth`

**Purpose:** Own `auth` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/auth/*` — OpenAPI 3.1.

**gRPC:** `bhishma.auth.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.auth.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:auth:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `auth` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `auth`

- **GET** `/api/v1/auth/entities` — operation `auth.entities.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/entities` — operation `auth.entities.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/entities` — operation `auth.entities.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/entities` — operation `auth.entities.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/entities` — operation `auth.entities.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/snapshots` — operation `auth.snapshots.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/snapshots` — operation `auth.snapshots.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/snapshots` — operation `auth.snapshots.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/snapshots` — operation `auth.snapshots.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/snapshots` — operation `auth.snapshots.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/exports` — operation `auth.exports.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/exports` — operation `auth.exports.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/exports` — operation `auth.exports.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/exports` — operation `auth.exports.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/exports` — operation `auth.exports.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/batch` — operation `auth.batch.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/batch` — operation `auth.batch.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/batch` — operation `auth.batch.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/batch` — operation `auth.batch.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/batch` — operation `auth.batch.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/search` — operation `auth.search.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/search` — operation `auth.search.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/search` — operation `auth.search.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/search` — operation `auth.search.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/search` — operation `auth.search.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/metrics` — operation `auth.metrics.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/metrics` — operation `auth.metrics.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/metrics` — operation `auth.metrics.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/metrics` — operation `auth.metrics.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/metrics` — operation `auth.metrics.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/health` — operation `auth.health.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/health` — operation `auth.health.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/health` — operation `auth.health.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/health` — operation `auth.health.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/health` — operation `auth.health.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/config` — operation `auth.config.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/config` — operation `auth.config.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/config` — operation `auth.config.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/config` — operation `auth.config.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/config` — operation `auth.config.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/subscriptions` — operation `auth.subscriptions.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/subscriptions` — operation `auth.subscriptions.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/subscriptions` — operation `auth.subscriptions.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/subscriptions` — operation `auth.subscriptions.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/subscriptions` — operation `auth.subscriptions.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/audit` — operation `auth.audit.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/audit` — operation `auth.audit.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/audit` — operation `auth.audit.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/audit` — operation `auth.audit.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/audit` — operation `auth.audit.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/auth/versions` — operation `auth.versions.get`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/auth/versions` — operation `auth.versions.post`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/auth/versions` — operation `auth.versions.put`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/auth/versions` — operation `auth.versions.patch`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/auth/versions` — operation `auth.versions.delete`; auth scope `auth:read` or `auth:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `auth.auth_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `auth.auth_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `marketdata`

**Purpose:** Own `marketdata` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/marketdata/*` — OpenAPI 3.1.

**gRPC:** `bhishma.marketdata.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.marketdata.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:marketdata:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `marketdata` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `marketdata`

- **GET** `/api/v1/marketdata/entities` — operation `marketdata.entities.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/entities` — operation `marketdata.entities.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/entities` — operation `marketdata.entities.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/entities` — operation `marketdata.entities.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/entities` — operation `marketdata.entities.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/snapshots` — operation `marketdata.snapshots.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/snapshots` — operation `marketdata.snapshots.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/snapshots` — operation `marketdata.snapshots.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/snapshots` — operation `marketdata.snapshots.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/snapshots` — operation `marketdata.snapshots.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/exports` — operation `marketdata.exports.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/exports` — operation `marketdata.exports.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/exports` — operation `marketdata.exports.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/exports` — operation `marketdata.exports.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/exports` — operation `marketdata.exports.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/batch` — operation `marketdata.batch.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/batch` — operation `marketdata.batch.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/batch` — operation `marketdata.batch.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/batch` — operation `marketdata.batch.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/batch` — operation `marketdata.batch.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/search` — operation `marketdata.search.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/search` — operation `marketdata.search.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/search` — operation `marketdata.search.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/search` — operation `marketdata.search.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/search` — operation `marketdata.search.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/metrics` — operation `marketdata.metrics.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/metrics` — operation `marketdata.metrics.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/metrics` — operation `marketdata.metrics.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/metrics` — operation `marketdata.metrics.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/metrics` — operation `marketdata.metrics.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/health` — operation `marketdata.health.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/health` — operation `marketdata.health.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/health` — operation `marketdata.health.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/health` — operation `marketdata.health.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/health` — operation `marketdata.health.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/config` — operation `marketdata.config.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/config` — operation `marketdata.config.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/config` — operation `marketdata.config.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/config` — operation `marketdata.config.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/config` — operation `marketdata.config.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/subscriptions` — operation `marketdata.subscriptions.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/subscriptions` — operation `marketdata.subscriptions.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/subscriptions` — operation `marketdata.subscriptions.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/subscriptions` — operation `marketdata.subscriptions.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/subscriptions` — operation `marketdata.subscriptions.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/audit` — operation `marketdata.audit.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/audit` — operation `marketdata.audit.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/audit` — operation `marketdata.audit.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/audit` — operation `marketdata.audit.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/audit` — operation `marketdata.audit.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/marketdata/versions` — operation `marketdata.versions.get`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/marketdata/versions` — operation `marketdata.versions.post`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/marketdata/versions` — operation `marketdata.versions.put`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/marketdata/versions` — operation `marketdata.versions.patch`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/marketdata/versions` — operation `marketdata.versions.delete`; auth scope `marketdata:read` or `marketdata:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `marketdata.marketdata_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `marketdata.marketdata_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `company`

**Purpose:** Own `company` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/company/*` — OpenAPI 3.1.

**gRPC:** `bhishma.company.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.company.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:company:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `company` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `company`

- **GET** `/api/v1/company/entities` — operation `company.entities.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/entities` — operation `company.entities.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/entities` — operation `company.entities.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/entities` — operation `company.entities.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/entities` — operation `company.entities.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/snapshots` — operation `company.snapshots.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/snapshots` — operation `company.snapshots.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/snapshots` — operation `company.snapshots.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/snapshots` — operation `company.snapshots.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/snapshots` — operation `company.snapshots.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/exports` — operation `company.exports.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/exports` — operation `company.exports.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/exports` — operation `company.exports.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/exports` — operation `company.exports.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/exports` — operation `company.exports.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/batch` — operation `company.batch.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/batch` — operation `company.batch.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/batch` — operation `company.batch.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/batch` — operation `company.batch.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/batch` — operation `company.batch.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/search` — operation `company.search.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/search` — operation `company.search.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/search` — operation `company.search.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/search` — operation `company.search.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/search` — operation `company.search.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/metrics` — operation `company.metrics.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/metrics` — operation `company.metrics.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/metrics` — operation `company.metrics.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/metrics` — operation `company.metrics.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/metrics` — operation `company.metrics.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/health` — operation `company.health.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/health` — operation `company.health.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/health` — operation `company.health.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/health` — operation `company.health.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/health` — operation `company.health.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/config` — operation `company.config.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/config` — operation `company.config.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/config` — operation `company.config.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/config` — operation `company.config.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/config` — operation `company.config.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/subscriptions` — operation `company.subscriptions.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/subscriptions` — operation `company.subscriptions.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/subscriptions` — operation `company.subscriptions.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/subscriptions` — operation `company.subscriptions.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/subscriptions` — operation `company.subscriptions.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/audit` — operation `company.audit.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/audit` — operation `company.audit.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/audit` — operation `company.audit.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/audit` — operation `company.audit.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/audit` — operation `company.audit.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/company/versions` — operation `company.versions.get`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/company/versions` — operation `company.versions.post`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/company/versions` — operation `company.versions.put`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/company/versions` — operation `company.versions.patch`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/company/versions` — operation `company.versions.delete`; auth scope `company:read` or `company:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `company.company_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `company.company_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `filings`

**Purpose:** Own `filings` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/filings/*` — OpenAPI 3.1.

**gRPC:** `bhishma.filings.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.filings.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:filings:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `filings` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `filings`

- **GET** `/api/v1/filings/entities` — operation `filings.entities.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/entities` — operation `filings.entities.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/entities` — operation `filings.entities.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/entities` — operation `filings.entities.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/entities` — operation `filings.entities.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/snapshots` — operation `filings.snapshots.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/snapshots` — operation `filings.snapshots.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/snapshots` — operation `filings.snapshots.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/snapshots` — operation `filings.snapshots.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/snapshots` — operation `filings.snapshots.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/exports` — operation `filings.exports.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/exports` — operation `filings.exports.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/exports` — operation `filings.exports.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/exports` — operation `filings.exports.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/exports` — operation `filings.exports.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/batch` — operation `filings.batch.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/batch` — operation `filings.batch.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/batch` — operation `filings.batch.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/batch` — operation `filings.batch.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/batch` — operation `filings.batch.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/search` — operation `filings.search.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/search` — operation `filings.search.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/search` — operation `filings.search.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/search` — operation `filings.search.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/search` — operation `filings.search.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/metrics` — operation `filings.metrics.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/metrics` — operation `filings.metrics.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/metrics` — operation `filings.metrics.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/metrics` — operation `filings.metrics.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/metrics` — operation `filings.metrics.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/health` — operation `filings.health.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/health` — operation `filings.health.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/health` — operation `filings.health.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/health` — operation `filings.health.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/health` — operation `filings.health.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/config` — operation `filings.config.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/config` — operation `filings.config.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/config` — operation `filings.config.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/config` — operation `filings.config.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/config` — operation `filings.config.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/subscriptions` — operation `filings.subscriptions.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/subscriptions` — operation `filings.subscriptions.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/subscriptions` — operation `filings.subscriptions.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/subscriptions` — operation `filings.subscriptions.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/subscriptions` — operation `filings.subscriptions.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/audit` — operation `filings.audit.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/audit` — operation `filings.audit.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/audit` — operation `filings.audit.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/audit` — operation `filings.audit.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/audit` — operation `filings.audit.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/filings/versions` — operation `filings.versions.get`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/filings/versions` — operation `filings.versions.post`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/filings/versions` — operation `filings.versions.put`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/filings/versions` — operation `filings.versions.patch`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/filings/versions` — operation `filings.versions.delete`; auth scope `filings:read` or `filings:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `filings.filings_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `filings.filings_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `pricing`

**Purpose:** Own `pricing` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/pricing/*` — OpenAPI 3.1.

**gRPC:** `bhishma.pricing.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.pricing.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:pricing:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `pricing` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `pricing`

- **GET** `/api/v1/pricing/entities` — operation `pricing.entities.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/entities` — operation `pricing.entities.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/entities` — operation `pricing.entities.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/entities` — operation `pricing.entities.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/entities` — operation `pricing.entities.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/snapshots` — operation `pricing.snapshots.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/snapshots` — operation `pricing.snapshots.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/snapshots` — operation `pricing.snapshots.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/snapshots` — operation `pricing.snapshots.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/snapshots` — operation `pricing.snapshots.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/exports` — operation `pricing.exports.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/exports` — operation `pricing.exports.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/exports` — operation `pricing.exports.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/exports` — operation `pricing.exports.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/exports` — operation `pricing.exports.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/batch` — operation `pricing.batch.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/batch` — operation `pricing.batch.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/batch` — operation `pricing.batch.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/batch` — operation `pricing.batch.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/batch` — operation `pricing.batch.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/search` — operation `pricing.search.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/search` — operation `pricing.search.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/search` — operation `pricing.search.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/search` — operation `pricing.search.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/search` — operation `pricing.search.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/metrics` — operation `pricing.metrics.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/metrics` — operation `pricing.metrics.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/metrics` — operation `pricing.metrics.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/metrics` — operation `pricing.metrics.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/metrics` — operation `pricing.metrics.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/health` — operation `pricing.health.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/health` — operation `pricing.health.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/health` — operation `pricing.health.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/health` — operation `pricing.health.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/health` — operation `pricing.health.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/config` — operation `pricing.config.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/config` — operation `pricing.config.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/config` — operation `pricing.config.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/config` — operation `pricing.config.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/config` — operation `pricing.config.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/subscriptions` — operation `pricing.subscriptions.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/subscriptions` — operation `pricing.subscriptions.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/subscriptions` — operation `pricing.subscriptions.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/subscriptions` — operation `pricing.subscriptions.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/subscriptions` — operation `pricing.subscriptions.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/audit` — operation `pricing.audit.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/audit` — operation `pricing.audit.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/audit` — operation `pricing.audit.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/audit` — operation `pricing.audit.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/audit` — operation `pricing.audit.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/pricing/versions` — operation `pricing.versions.get`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/pricing/versions` — operation `pricing.versions.post`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/pricing/versions` — operation `pricing.versions.put`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/pricing/versions` — operation `pricing.versions.patch`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/pricing/versions` — operation `pricing.versions.delete`; auth scope `pricing:read` or `pricing:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `pricing.pricing_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `pricing.pricing_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `news`

**Purpose:** Own `news` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/news/*` — OpenAPI 3.1.

**gRPC:** `bhishma.news.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.news.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:news:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `news` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `news`

- **GET** `/api/v1/news/entities` — operation `news.entities.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/entities` — operation `news.entities.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/entities` — operation `news.entities.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/entities` — operation `news.entities.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/entities` — operation `news.entities.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/snapshots` — operation `news.snapshots.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/snapshots` — operation `news.snapshots.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/snapshots` — operation `news.snapshots.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/snapshots` — operation `news.snapshots.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/snapshots` — operation `news.snapshots.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/exports` — operation `news.exports.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/exports` — operation `news.exports.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/exports` — operation `news.exports.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/exports` — operation `news.exports.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/exports` — operation `news.exports.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/batch` — operation `news.batch.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/batch` — operation `news.batch.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/batch` — operation `news.batch.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/batch` — operation `news.batch.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/batch` — operation `news.batch.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/search` — operation `news.search.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/search` — operation `news.search.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/search` — operation `news.search.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/search` — operation `news.search.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/search` — operation `news.search.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/metrics` — operation `news.metrics.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/metrics` — operation `news.metrics.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/metrics` — operation `news.metrics.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/metrics` — operation `news.metrics.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/metrics` — operation `news.metrics.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/health` — operation `news.health.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/health` — operation `news.health.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/health` — operation `news.health.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/health` — operation `news.health.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/health` — operation `news.health.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/config` — operation `news.config.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/config` — operation `news.config.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/config` — operation `news.config.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/config` — operation `news.config.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/config` — operation `news.config.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/subscriptions` — operation `news.subscriptions.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/subscriptions` — operation `news.subscriptions.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/subscriptions` — operation `news.subscriptions.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/subscriptions` — operation `news.subscriptions.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/subscriptions` — operation `news.subscriptions.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/audit` — operation `news.audit.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/audit` — operation `news.audit.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/audit` — operation `news.audit.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/audit` — operation `news.audit.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/audit` — operation `news.audit.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/news/versions` — operation `news.versions.get`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/news/versions` — operation `news.versions.post`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/news/versions` — operation `news.versions.put`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/news/versions` — operation `news.versions.patch`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/news/versions` — operation `news.versions.delete`; auth scope `news:read` or `news:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `news.news_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `news.news_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `valuation`

**Purpose:** Own `valuation` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/valuation/*` — OpenAPI 3.1.

**gRPC:** `bhishma.valuation.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.valuation.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:valuation:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `valuation` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `valuation`

- **GET** `/api/v1/valuation/entities` — operation `valuation.entities.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/entities` — operation `valuation.entities.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/entities` — operation `valuation.entities.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/entities` — operation `valuation.entities.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/entities` — operation `valuation.entities.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/snapshots` — operation `valuation.snapshots.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/snapshots` — operation `valuation.snapshots.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/snapshots` — operation `valuation.snapshots.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/snapshots` — operation `valuation.snapshots.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/snapshots` — operation `valuation.snapshots.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/exports` — operation `valuation.exports.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/exports` — operation `valuation.exports.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/exports` — operation `valuation.exports.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/exports` — operation `valuation.exports.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/exports` — operation `valuation.exports.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/batch` — operation `valuation.batch.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/batch` — operation `valuation.batch.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/batch` — operation `valuation.batch.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/batch` — operation `valuation.batch.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/batch` — operation `valuation.batch.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/search` — operation `valuation.search.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/search` — operation `valuation.search.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/search` — operation `valuation.search.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/search` — operation `valuation.search.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/search` — operation `valuation.search.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/metrics` — operation `valuation.metrics.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/metrics` — operation `valuation.metrics.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/metrics` — operation `valuation.metrics.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/metrics` — operation `valuation.metrics.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/metrics` — operation `valuation.metrics.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/health` — operation `valuation.health.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/health` — operation `valuation.health.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/health` — operation `valuation.health.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/health` — operation `valuation.health.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/health` — operation `valuation.health.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/config` — operation `valuation.config.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/config` — operation `valuation.config.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/config` — operation `valuation.config.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/config` — operation `valuation.config.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/config` — operation `valuation.config.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/subscriptions` — operation `valuation.subscriptions.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/subscriptions` — operation `valuation.subscriptions.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/subscriptions` — operation `valuation.subscriptions.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/subscriptions` — operation `valuation.subscriptions.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/subscriptions` — operation `valuation.subscriptions.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/audit` — operation `valuation.audit.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/audit` — operation `valuation.audit.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/audit` — operation `valuation.audit.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/audit` — operation `valuation.audit.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/audit` — operation `valuation.audit.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/valuation/versions` — operation `valuation.versions.get`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/valuation/versions` — operation `valuation.versions.post`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/valuation/versions` — operation `valuation.versions.put`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/valuation/versions` — operation `valuation.versions.patch`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/valuation/versions` — operation `valuation.versions.delete`; auth scope `valuation:read` or `valuation:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `valuation.valuation_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `valuation.valuation_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `screening`

**Purpose:** Own `screening` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/screening/*` — OpenAPI 3.1.

**gRPC:** `bhishma.screening.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.screening.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:screening:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `screening` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `screening`

- **GET** `/api/v1/screening/entities` — operation `screening.entities.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/entities` — operation `screening.entities.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/entities` — operation `screening.entities.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/entities` — operation `screening.entities.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/entities` — operation `screening.entities.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/snapshots` — operation `screening.snapshots.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/snapshots` — operation `screening.snapshots.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/snapshots` — operation `screening.snapshots.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/snapshots` — operation `screening.snapshots.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/snapshots` — operation `screening.snapshots.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/exports` — operation `screening.exports.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/exports` — operation `screening.exports.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/exports` — operation `screening.exports.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/exports` — operation `screening.exports.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/exports` — operation `screening.exports.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/batch` — operation `screening.batch.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/batch` — operation `screening.batch.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/batch` — operation `screening.batch.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/batch` — operation `screening.batch.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/batch` — operation `screening.batch.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/search` — operation `screening.search.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/search` — operation `screening.search.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/search` — operation `screening.search.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/search` — operation `screening.search.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/search` — operation `screening.search.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/metrics` — operation `screening.metrics.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/metrics` — operation `screening.metrics.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/metrics` — operation `screening.metrics.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/metrics` — operation `screening.metrics.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/metrics` — operation `screening.metrics.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/health` — operation `screening.health.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/health` — operation `screening.health.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/health` — operation `screening.health.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/health` — operation `screening.health.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/health` — operation `screening.health.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/config` — operation `screening.config.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/config` — operation `screening.config.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/config` — operation `screening.config.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/config` — operation `screening.config.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/config` — operation `screening.config.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/subscriptions` — operation `screening.subscriptions.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/subscriptions` — operation `screening.subscriptions.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/subscriptions` — operation `screening.subscriptions.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/subscriptions` — operation `screening.subscriptions.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/subscriptions` — operation `screening.subscriptions.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/audit` — operation `screening.audit.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/audit` — operation `screening.audit.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/audit` — operation `screening.audit.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/audit` — operation `screening.audit.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/audit` — operation `screening.audit.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/screening/versions` — operation `screening.versions.get`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/screening/versions` — operation `screening.versions.post`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/screening/versions` — operation `screening.versions.put`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/screening/versions` — operation `screening.versions.patch`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/screening/versions` — operation `screening.versions.delete`; auth scope `screening:read` or `screening:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `screening.screening_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `screening.screening_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `portfolio`

**Purpose:** Own `portfolio` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/portfolio/*` — OpenAPI 3.1.

**gRPC:** `bhishma.portfolio.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.portfolio.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:portfolio:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `portfolio` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `portfolio`

- **GET** `/api/v1/portfolio/entities` — operation `portfolio.entities.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/entities` — operation `portfolio.entities.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/entities` — operation `portfolio.entities.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/entities` — operation `portfolio.entities.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/entities` — operation `portfolio.entities.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/snapshots` — operation `portfolio.snapshots.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/snapshots` — operation `portfolio.snapshots.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/snapshots` — operation `portfolio.snapshots.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/snapshots` — operation `portfolio.snapshots.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/snapshots` — operation `portfolio.snapshots.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/exports` — operation `portfolio.exports.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/exports` — operation `portfolio.exports.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/exports` — operation `portfolio.exports.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/exports` — operation `portfolio.exports.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/exports` — operation `portfolio.exports.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/batch` — operation `portfolio.batch.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/batch` — operation `portfolio.batch.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/batch` — operation `portfolio.batch.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/batch` — operation `portfolio.batch.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/batch` — operation `portfolio.batch.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/search` — operation `portfolio.search.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/search` — operation `portfolio.search.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/search` — operation `portfolio.search.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/search` — operation `portfolio.search.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/search` — operation `portfolio.search.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/metrics` — operation `portfolio.metrics.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/metrics` — operation `portfolio.metrics.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/metrics` — operation `portfolio.metrics.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/metrics` — operation `portfolio.metrics.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/metrics` — operation `portfolio.metrics.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/health` — operation `portfolio.health.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/health` — operation `portfolio.health.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/health` — operation `portfolio.health.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/health` — operation `portfolio.health.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/health` — operation `portfolio.health.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/config` — operation `portfolio.config.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/config` — operation `portfolio.config.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/config` — operation `portfolio.config.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/config` — operation `portfolio.config.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/config` — operation `portfolio.config.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/subscriptions` — operation `portfolio.subscriptions.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/subscriptions` — operation `portfolio.subscriptions.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/subscriptions` — operation `portfolio.subscriptions.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/subscriptions` — operation `portfolio.subscriptions.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/subscriptions` — operation `portfolio.subscriptions.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/audit` — operation `portfolio.audit.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/audit` — operation `portfolio.audit.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/audit` — operation `portfolio.audit.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/audit` — operation `portfolio.audit.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/audit` — operation `portfolio.audit.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/portfolio/versions` — operation `portfolio.versions.get`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/portfolio/versions` — operation `portfolio.versions.post`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/portfolio/versions` — operation `portfolio.versions.put`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/portfolio/versions` — operation `portfolio.versions.patch`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/portfolio/versions` — operation `portfolio.versions.delete`; auth scope `portfolio:read` or `portfolio:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `portfolio.portfolio_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `portfolio.portfolio_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `watchlists`

**Purpose:** Own `watchlists` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/watchlists/*` — OpenAPI 3.1.

**gRPC:** `bhishma.watchlists.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.watchlists.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:watchlists:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `watchlists` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `watchlists`

- **GET** `/api/v1/watchlists/entities` — operation `watchlists.entities.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/entities` — operation `watchlists.entities.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/entities` — operation `watchlists.entities.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/entities` — operation `watchlists.entities.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/entities` — operation `watchlists.entities.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/snapshots` — operation `watchlists.snapshots.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/snapshots` — operation `watchlists.snapshots.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/snapshots` — operation `watchlists.snapshots.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/snapshots` — operation `watchlists.snapshots.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/snapshots` — operation `watchlists.snapshots.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/exports` — operation `watchlists.exports.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/exports` — operation `watchlists.exports.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/exports` — operation `watchlists.exports.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/exports` — operation `watchlists.exports.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/exports` — operation `watchlists.exports.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/batch` — operation `watchlists.batch.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/batch` — operation `watchlists.batch.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/batch` — operation `watchlists.batch.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/batch` — operation `watchlists.batch.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/batch` — operation `watchlists.batch.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/search` — operation `watchlists.search.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/search` — operation `watchlists.search.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/search` — operation `watchlists.search.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/search` — operation `watchlists.search.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/search` — operation `watchlists.search.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/metrics` — operation `watchlists.metrics.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/metrics` — operation `watchlists.metrics.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/metrics` — operation `watchlists.metrics.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/metrics` — operation `watchlists.metrics.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/metrics` — operation `watchlists.metrics.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/health` — operation `watchlists.health.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/health` — operation `watchlists.health.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/health` — operation `watchlists.health.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/health` — operation `watchlists.health.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/health` — operation `watchlists.health.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/config` — operation `watchlists.config.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/config` — operation `watchlists.config.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/config` — operation `watchlists.config.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/config` — operation `watchlists.config.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/config` — operation `watchlists.config.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/subscriptions` — operation `watchlists.subscriptions.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/subscriptions` — operation `watchlists.subscriptions.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/subscriptions` — operation `watchlists.subscriptions.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/subscriptions` — operation `watchlists.subscriptions.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/subscriptions` — operation `watchlists.subscriptions.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/audit` — operation `watchlists.audit.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/audit` — operation `watchlists.audit.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/audit` — operation `watchlists.audit.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/audit` — operation `watchlists.audit.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/audit` — operation `watchlists.audit.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/watchlists/versions` — operation `watchlists.versions.get`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/watchlists/versions` — operation `watchlists.versions.post`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/watchlists/versions` — operation `watchlists.versions.put`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/watchlists/versions` — operation `watchlists.versions.patch`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/watchlists/versions` — operation `watchlists.versions.delete`; auth scope `watchlists:read` or `watchlists:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `watchlists.watchlists_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `watchlists.watchlists_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `search`

**Purpose:** Own `search` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/search/*` — OpenAPI 3.1.

**gRPC:** `bhishma.search.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.search.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:search:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `search` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `search`

- **GET** `/api/v1/search/entities` — operation `search.entities.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/entities` — operation `search.entities.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/entities` — operation `search.entities.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/entities` — operation `search.entities.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/entities` — operation `search.entities.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/snapshots` — operation `search.snapshots.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/snapshots` — operation `search.snapshots.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/snapshots` — operation `search.snapshots.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/snapshots` — operation `search.snapshots.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/snapshots` — operation `search.snapshots.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/exports` — operation `search.exports.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/exports` — operation `search.exports.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/exports` — operation `search.exports.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/exports` — operation `search.exports.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/exports` — operation `search.exports.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/batch` — operation `search.batch.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/batch` — operation `search.batch.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/batch` — operation `search.batch.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/batch` — operation `search.batch.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/batch` — operation `search.batch.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/search` — operation `search.search.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/search` — operation `search.search.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/search` — operation `search.search.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/search` — operation `search.search.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/search` — operation `search.search.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/metrics` — operation `search.metrics.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/metrics` — operation `search.metrics.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/metrics` — operation `search.metrics.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/metrics` — operation `search.metrics.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/metrics` — operation `search.metrics.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/health` — operation `search.health.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/health` — operation `search.health.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/health` — operation `search.health.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/health` — operation `search.health.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/health` — operation `search.health.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/config` — operation `search.config.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/config` — operation `search.config.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/config` — operation `search.config.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/config` — operation `search.config.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/config` — operation `search.config.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/subscriptions` — operation `search.subscriptions.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/subscriptions` — operation `search.subscriptions.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/subscriptions` — operation `search.subscriptions.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/subscriptions` — operation `search.subscriptions.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/subscriptions` — operation `search.subscriptions.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/audit` — operation `search.audit.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/audit` — operation `search.audit.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/audit` — operation `search.audit.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/audit` — operation `search.audit.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/audit` — operation `search.audit.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/search/versions` — operation `search.versions.get`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/search/versions` — operation `search.versions.post`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/search/versions` — operation `search.versions.put`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/search/versions` — operation `search.versions.patch`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/search/versions` — operation `search.versions.delete`; auth scope `search:read` or `search:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `search.search_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `search.search_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `ai`

**Purpose:** Own `ai` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/ai/*` — OpenAPI 3.1.

**gRPC:** `bhishma.ai.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.ai.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:ai:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `ai` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `ai`

- **GET** `/api/v1/ai/entities` — operation `ai.entities.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/entities` — operation `ai.entities.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/entities` — operation `ai.entities.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/entities` — operation `ai.entities.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/entities` — operation `ai.entities.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/snapshots` — operation `ai.snapshots.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/snapshots` — operation `ai.snapshots.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/snapshots` — operation `ai.snapshots.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/snapshots` — operation `ai.snapshots.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/snapshots` — operation `ai.snapshots.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/exports` — operation `ai.exports.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/exports` — operation `ai.exports.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/exports` — operation `ai.exports.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/exports` — operation `ai.exports.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/exports` — operation `ai.exports.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/batch` — operation `ai.batch.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/batch` — operation `ai.batch.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/batch` — operation `ai.batch.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/batch` — operation `ai.batch.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/batch` — operation `ai.batch.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/search` — operation `ai.search.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/search` — operation `ai.search.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/search` — operation `ai.search.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/search` — operation `ai.search.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/search` — operation `ai.search.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/metrics` — operation `ai.metrics.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/metrics` — operation `ai.metrics.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/metrics` — operation `ai.metrics.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/metrics` — operation `ai.metrics.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/metrics` — operation `ai.metrics.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/health` — operation `ai.health.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/health` — operation `ai.health.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/health` — operation `ai.health.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/health` — operation `ai.health.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/health` — operation `ai.health.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/config` — operation `ai.config.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/config` — operation `ai.config.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/config` — operation `ai.config.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/config` — operation `ai.config.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/config` — operation `ai.config.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/subscriptions` — operation `ai.subscriptions.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/subscriptions` — operation `ai.subscriptions.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/subscriptions` — operation `ai.subscriptions.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/subscriptions` — operation `ai.subscriptions.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/subscriptions` — operation `ai.subscriptions.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/audit` — operation `ai.audit.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/audit` — operation `ai.audit.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/audit` — operation `ai.audit.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/audit` — operation `ai.audit.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/audit` — operation `ai.audit.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/ai/versions` — operation `ai.versions.get`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/ai/versions` — operation `ai.versions.post`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/ai/versions` — operation `ai.versions.put`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/ai/versions` — operation `ai.versions.patch`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/ai/versions` — operation `ai.versions.delete`; auth scope `ai:read` or `ai:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `ai.ai_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `ai.ai_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `reporting`

**Purpose:** Own `reporting` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/reporting/*` — OpenAPI 3.1.

**gRPC:** `bhishma.reporting.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.reporting.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:reporting:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `reporting` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `reporting`

- **GET** `/api/v1/reporting/entities` — operation `reporting.entities.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/entities` — operation `reporting.entities.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/entities` — operation `reporting.entities.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/entities` — operation `reporting.entities.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/entities` — operation `reporting.entities.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/snapshots` — operation `reporting.snapshots.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/snapshots` — operation `reporting.snapshots.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/snapshots` — operation `reporting.snapshots.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/snapshots` — operation `reporting.snapshots.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/snapshots` — operation `reporting.snapshots.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/exports` — operation `reporting.exports.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/exports` — operation `reporting.exports.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/exports` — operation `reporting.exports.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/exports` — operation `reporting.exports.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/exports` — operation `reporting.exports.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/batch` — operation `reporting.batch.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/batch` — operation `reporting.batch.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/batch` — operation `reporting.batch.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/batch` — operation `reporting.batch.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/batch` — operation `reporting.batch.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/search` — operation `reporting.search.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/search` — operation `reporting.search.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/search` — operation `reporting.search.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/search` — operation `reporting.search.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/search` — operation `reporting.search.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/metrics` — operation `reporting.metrics.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/metrics` — operation `reporting.metrics.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/metrics` — operation `reporting.metrics.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/metrics` — operation `reporting.metrics.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/metrics` — operation `reporting.metrics.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/health` — operation `reporting.health.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/health` — operation `reporting.health.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/health` — operation `reporting.health.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/health` — operation `reporting.health.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/health` — operation `reporting.health.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/config` — operation `reporting.config.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/config` — operation `reporting.config.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/config` — operation `reporting.config.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/config` — operation `reporting.config.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/config` — operation `reporting.config.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/subscriptions` — operation `reporting.subscriptions.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/subscriptions` — operation `reporting.subscriptions.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/subscriptions` — operation `reporting.subscriptions.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/subscriptions` — operation `reporting.subscriptions.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/subscriptions` — operation `reporting.subscriptions.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/audit` — operation `reporting.audit.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/audit` — operation `reporting.audit.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/audit` — operation `reporting.audit.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/audit` — operation `reporting.audit.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/audit` — operation `reporting.audit.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/reporting/versions` — operation `reporting.versions.get`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/reporting/versions` — operation `reporting.versions.post`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/reporting/versions` — operation `reporting.versions.put`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/reporting/versions` — operation `reporting.versions.patch`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/reporting/versions` — operation `reporting.versions.delete`; auth scope `reporting:read` or `reporting:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `reporting.reporting_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `reporting.reporting_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `notifications`

**Purpose:** Own `notifications` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/notifications/*` — OpenAPI 3.1.

**gRPC:** `bhishma.notifications.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.notifications.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:notifications:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `notifications` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `notifications`

- **GET** `/api/v1/notifications/entities` — operation `notifications.entities.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/entities` — operation `notifications.entities.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/entities` — operation `notifications.entities.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/entities` — operation `notifications.entities.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/entities` — operation `notifications.entities.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/snapshots` — operation `notifications.snapshots.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/snapshots` — operation `notifications.snapshots.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/snapshots` — operation `notifications.snapshots.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/snapshots` — operation `notifications.snapshots.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/snapshots` — operation `notifications.snapshots.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/exports` — operation `notifications.exports.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/exports` — operation `notifications.exports.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/exports` — operation `notifications.exports.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/exports` — operation `notifications.exports.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/exports` — operation `notifications.exports.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/batch` — operation `notifications.batch.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/batch` — operation `notifications.batch.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/batch` — operation `notifications.batch.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/batch` — operation `notifications.batch.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/batch` — operation `notifications.batch.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/search` — operation `notifications.search.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/search` — operation `notifications.search.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/search` — operation `notifications.search.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/search` — operation `notifications.search.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/search` — operation `notifications.search.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/metrics` — operation `notifications.metrics.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/metrics` — operation `notifications.metrics.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/metrics` — operation `notifications.metrics.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/metrics` — operation `notifications.metrics.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/metrics` — operation `notifications.metrics.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/health` — operation `notifications.health.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/health` — operation `notifications.health.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/health` — operation `notifications.health.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/health` — operation `notifications.health.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/health` — operation `notifications.health.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/config` — operation `notifications.config.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/config` — operation `notifications.config.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/config` — operation `notifications.config.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/config` — operation `notifications.config.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/config` — operation `notifications.config.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/subscriptions` — operation `notifications.subscriptions.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/subscriptions` — operation `notifications.subscriptions.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/subscriptions` — operation `notifications.subscriptions.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/subscriptions` — operation `notifications.subscriptions.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/subscriptions` — operation `notifications.subscriptions.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/audit` — operation `notifications.audit.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/audit` — operation `notifications.audit.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/audit` — operation `notifications.audit.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/audit` — operation `notifications.audit.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/audit` — operation `notifications.audit.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/notifications/versions` — operation `notifications.versions.get`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/notifications/versions` — operation `notifications.versions.post`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/notifications/versions` — operation `notifications.versions.put`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/notifications/versions` — operation `notifications.versions.patch`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/notifications/versions` — operation `notifications.versions.delete`; auth scope `notifications:read` or `notifications:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `notifications.notifications_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `notifications.notifications_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `admin`

**Purpose:** Own `admin` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/admin/*` — OpenAPI 3.1.

**gRPC:** `bhishma.admin.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.admin.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:admin:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `admin` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `admin`

- **GET** `/api/v1/admin/entities` — operation `admin.entities.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/entities` — operation `admin.entities.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/entities` — operation `admin.entities.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/entities` — operation `admin.entities.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/entities` — operation `admin.entities.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/snapshots` — operation `admin.snapshots.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/snapshots` — operation `admin.snapshots.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/snapshots` — operation `admin.snapshots.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/snapshots` — operation `admin.snapshots.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/snapshots` — operation `admin.snapshots.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/exports` — operation `admin.exports.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/exports` — operation `admin.exports.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/exports` — operation `admin.exports.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/exports` — operation `admin.exports.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/exports` — operation `admin.exports.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/batch` — operation `admin.batch.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/batch` — operation `admin.batch.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/batch` — operation `admin.batch.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/batch` — operation `admin.batch.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/batch` — operation `admin.batch.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/search` — operation `admin.search.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/search` — operation `admin.search.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/search` — operation `admin.search.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/search` — operation `admin.search.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/search` — operation `admin.search.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/metrics` — operation `admin.metrics.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/metrics` — operation `admin.metrics.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/metrics` — operation `admin.metrics.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/metrics` — operation `admin.metrics.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/metrics` — operation `admin.metrics.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/health` — operation `admin.health.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/health` — operation `admin.health.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/health` — operation `admin.health.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/health` — operation `admin.health.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/health` — operation `admin.health.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/config` — operation `admin.config.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/config` — operation `admin.config.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/config` — operation `admin.config.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/config` — operation `admin.config.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/config` — operation `admin.config.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/subscriptions` — operation `admin.subscriptions.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/subscriptions` — operation `admin.subscriptions.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/subscriptions` — operation `admin.subscriptions.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/subscriptions` — operation `admin.subscriptions.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/subscriptions` — operation `admin.subscriptions.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/audit` — operation `admin.audit.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/audit` — operation `admin.audit.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/audit` — operation `admin.audit.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/audit` — operation `admin.audit.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/audit` — operation `admin.audit.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/admin/versions` — operation `admin.versions.get`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/admin/versions` — operation `admin.versions.post`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/admin/versions` — operation `admin.versions.put`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/admin/versions` — operation `admin.versions.patch`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/admin/versions` — operation `admin.versions.delete`; auth scope `admin:read` or `admin:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `admin.admin_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `admin.admin_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `analytics`

**Purpose:** Own `analytics` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/analytics/*` — OpenAPI 3.1.

**gRPC:** `bhishma.analytics.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.analytics.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:analytics:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `analytics` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `analytics`

- **GET** `/api/v1/analytics/entities` — operation `analytics.entities.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/entities` — operation `analytics.entities.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/entities` — operation `analytics.entities.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/entities` — operation `analytics.entities.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/entities` — operation `analytics.entities.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/snapshots` — operation `analytics.snapshots.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/snapshots` — operation `analytics.snapshots.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/snapshots` — operation `analytics.snapshots.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/snapshots` — operation `analytics.snapshots.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/snapshots` — operation `analytics.snapshots.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/exports` — operation `analytics.exports.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/exports` — operation `analytics.exports.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/exports` — operation `analytics.exports.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/exports` — operation `analytics.exports.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/exports` — operation `analytics.exports.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/batch` — operation `analytics.batch.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/batch` — operation `analytics.batch.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/batch` — operation `analytics.batch.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/batch` — operation `analytics.batch.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/batch` — operation `analytics.batch.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/search` — operation `analytics.search.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/search` — operation `analytics.search.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/search` — operation `analytics.search.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/search` — operation `analytics.search.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/search` — operation `analytics.search.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/metrics` — operation `analytics.metrics.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/metrics` — operation `analytics.metrics.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/metrics` — operation `analytics.metrics.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/metrics` — operation `analytics.metrics.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/metrics` — operation `analytics.metrics.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/health` — operation `analytics.health.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/health` — operation `analytics.health.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/health` — operation `analytics.health.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/health` — operation `analytics.health.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/health` — operation `analytics.health.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/config` — operation `analytics.config.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/config` — operation `analytics.config.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/config` — operation `analytics.config.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/config` — operation `analytics.config.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/config` — operation `analytics.config.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/subscriptions` — operation `analytics.subscriptions.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/subscriptions` — operation `analytics.subscriptions.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/subscriptions` — operation `analytics.subscriptions.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/subscriptions` — operation `analytics.subscriptions.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/subscriptions` — operation `analytics.subscriptions.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/audit` — operation `analytics.audit.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/audit` — operation `analytics.audit.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/audit` — operation `analytics.audit.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/audit` — operation `analytics.audit.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/audit` — operation `analytics.audit.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/analytics/versions` — operation `analytics.versions.get`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/analytics/versions` — operation `analytics.versions.post`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/analytics/versions` — operation `analytics.versions.put`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/analytics/versions` — operation `analytics.versions.patch`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/analytics/versions` — operation `analytics.versions.delete`; auth scope `analytics:read` or `analytics:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `analytics.analytics_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `analytics.analytics_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

### Service: `risk`

**Purpose:** Own `risk` bounded context.

**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.

**REST:** `/api/v1/risk/*` — OpenAPI 3.1.

**gRPC:** `bhishma.risk.v1.*` — protobuf in `packages/common/proto`.

**Events:** Kafka topic `bhishma.risk.events.v1` — CloudEvents envelope.

**Redis:** Cache keys `bhishma:risk:{entity}:{id}` TTL per entity type.

**PostgreSQL:** Schema `risk` — migrations via sqlx.

**Dependencies:** gateway (auth), common (types), observability sidecar.

**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.

**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.

**Security:** mTLS service-to-service; JWT validation at gateway.

**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.

#### REST Surface — `risk`

- **GET** `/api/v1/risk/entities` — operation `risk.entities.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/entities` — operation `risk.entities.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/entities` — operation `risk.entities.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/entities` — operation `risk.entities.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/entities` — operation `risk.entities.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/snapshots` — operation `risk.snapshots.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/snapshots` — operation `risk.snapshots.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/snapshots` — operation `risk.snapshots.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/snapshots` — operation `risk.snapshots.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/snapshots` — operation `risk.snapshots.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/exports` — operation `risk.exports.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/exports` — operation `risk.exports.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/exports` — operation `risk.exports.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/exports` — operation `risk.exports.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/exports` — operation `risk.exports.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/batch` — operation `risk.batch.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/batch` — operation `risk.batch.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/batch` — operation `risk.batch.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/batch` — operation `risk.batch.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/batch` — operation `risk.batch.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/search` — operation `risk.search.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/search` — operation `risk.search.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/search` — operation `risk.search.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/search` — operation `risk.search.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/search` — operation `risk.search.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/metrics` — operation `risk.metrics.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/metrics` — operation `risk.metrics.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/metrics` — operation `risk.metrics.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/metrics` — operation `risk.metrics.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/metrics` — operation `risk.metrics.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/health` — operation `risk.health.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/health` — operation `risk.health.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/health` — operation `risk.health.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/health` — operation `risk.health.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/health` — operation `risk.health.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/config` — operation `risk.config.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/config` — operation `risk.config.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/config` — operation `risk.config.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/config` — operation `risk.config.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/config` — operation `risk.config.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/subscriptions` — operation `risk.subscriptions.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/subscriptions` — operation `risk.subscriptions.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/subscriptions` — operation `risk.subscriptions.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/subscriptions` — operation `risk.subscriptions.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/subscriptions` — operation `risk.subscriptions.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/audit` — operation `risk.audit.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/audit` — operation `risk.audit.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/audit` — operation `risk.audit.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/audit` — operation `risk.audit.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/audit` — operation `risk.audit.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **GET** `/api/v1/risk/versions` — operation `risk.versions.get`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **POST** `/api/v1/risk/versions` — operation `risk.versions.post`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PUT** `/api/v1/risk/versions` — operation `risk.versions.put`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **PATCH** `/api/v1/risk/versions` — operation `risk.versions.patch`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.
- **DELETE** `/api/v1/risk/versions` — operation `risk.versions.delete`; auth scope `risk:read` or `risk:write`; idempotency key required on mutating POST; pagination cursor-based; errors use RFC 7807 problem+json.

#### gRPC Methods
- `rpc GetEntities(GetEntitiesRequest) returns (GetEntitiesResponse)`
- `rpc GetSnapshots(GetSnapshotsRequest) returns (GetSnapshotsResponse)`
- `rpc GetExports(GetExportsRequest) returns (GetExportsResponse)`
- `rpc GetBatch(GetBatchRequest) returns (GetBatchResponse)`
- `rpc GetSearch(GetSearchRequest) returns (GetSearchResponse)`
- `rpc GetMetrics(GetMetricsRequest) returns (GetMetricsResponse)`
- `rpc GetHealth(GetHealthRequest) returns (GetHealthResponse)`
- `rpc GetConfig(GetConfigRequest) returns (GetConfigResponse)`

#### Table `risk.risk_records`

Columns: id, org_id, external_key, payload jsonb, version int.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

#### Table `risk.risk_outbox`

Columns: id, aggregate_id, event_type, payload, published_at.

Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.

RLS: `org_id = current_setting('app.org_id')::uuid`.

Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.

## API Gateway

**Edge only** (see Canonical Overrides + `06` + ADR-0002).

Responsibilities: TLS termination (prod), JWT access-token validation against platform JWKS, rate limiting, request routing/proxy to `platform` / `market` / `fundamentals`, WAF/security headers, correlation ID injection, WebSocket upgrade forwarding.

**Non-responsibilities:** domain persistence, Kafka outbox, business CRUD under `/api/v1/gateway/*`.

## Authentication Service

Implemented as the **auth module inside `services/platform`** (M1–M3), extractable later.

OAuth2/OIDC (Auth0/Keycloak compatible), JWT access + refresh (15m access; rotating refresh), MFA (TOTP/WebAuthn), session revocation, RBAC, audit. Platform is the identity authority; gateway is not.

## Data Flow (Market Quote)

```mermaid

sequenceDiagram

participant V as Vendor Feed

participant MD as marketdata service

participant K as Kafka

participant R as Redis

participant G as gateway

participant W as web client

V->>MD: normalized tick

MD->>K: publish quote.v1

MD->>R: set latest

W->>G: wss subscribe

G->>MD: fanout

MD-->>W: delta updates

```

## Database Design (PostgreSQL)

**Tenancy:** shared DB with `org_id` row-level security policies.

**Core entities:** organizations, users, roles, permissions, instruments, companies, portfolios, holdings, watchlists, alerts, reports, audit_logs.

### Service Table Pattern

| Service | Primary Tables | Notes |

|---------|----------------|-------|

| `gateway` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `auth` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `marketdata` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `company` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `filings` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `pricing` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `news` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `valuation` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `screening` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `portfolio` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `watchlists` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `search` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `ai` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `reporting` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `notifications` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `admin` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `analytics` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |
| `risk` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |

**Indexes:** B-tree on foreign keys; BRIN on time-series where appropriate; partial indexes for active records.

**Partitioning:** Large audit and quote tables partitioned monthly.

## ClickHouse Schema

Tables: `quotes_1m`, `quotes_1d`, `portfolio_nav`, `risk_metrics` — MergeTree, partition by `(symbol, toYYYYMM(ts))`.

## Elasticsearch Indexes

`companies`, `filings`, `news`, `deals` — custom analyzers for ticker synonyms.

## Vector Store (pgvector)

Table `document_embeddings` (chunk_id, embedding vector(1536), source_uri, as_of).

## Redis Schema

Sessions: `session:{id}`; Rate limits: `rl:{org}:{route}`; Latest quotes: `q:{symbol}`.

## Kafka Topics (Selected)

| Topic | Producers | Consumers |

|-------|-----------|-----------|

| bhishma.marketdata.quotes.v1 | marketdata | analytics, websocket bridge |

| bhishma.company.events.v1 | company | search, ai |

| bhishma.portfolio.events.v1 | portfolio | risk, reporting |

| bhishma.audit.events.v1 | all | admin, SIEM |

## Observability

OpenTelemetry traces across gateway → services; Prometheus metrics; Loki structured JSON logs; Grafana dashboards per SLO.

## CI/CD

GitHub Actions: lint, test, build images, Trivy scan, deploy staging/prod with manual approval.

## Disaster Recovery

PG PITR, ClickHouse backups to object storage, Kafka mirroring, RTO 4h / RPO 15m targets.

## Security Architecture

Network policies, secrets rotation, OWASP ASVS L2 target, penetration test before v1 GA.

## Deployment Environments

local (Compose), dev, staging, prod — config via env + sealed secrets.

## Kubernetes Topology

Namespaces: `bhishma-system`, `bhishma-data`, `bhishma-apps`. Ingress NGINX with cert-manager. Each service Deployment with PodDisruptionBudget minAvailable 1. StatefulSets for Kafka/ZK or managed Kafka.

## Docker Compose (Local)

**Profile `core` (M1 default):** postgres, redis, minio, gateway, platform, web.  
**Profile `market` (M2):** + market (+ fundamentals stubs as needed).  
**Profile `full` (later):** + fundamentals workers, clickhouse, elasticsearch, kafka, ai worker — only when the milestone requires them.

Do not require Kafka/ES/CH for M1 local development.

## NGINX / CDN

Static assets on CDN; API through gateway; WebSocket upgrade headers preserved.

## ER Diagram (Logical)

```mermaid

erDiagram

ORGANIZATIONS ||--o{ USERS : has

USERS ||--o{ ROLES : assigned

ORGANIZATIONS ||--o{ PORTFOLIOS : owns

PORTFOLIOS ||--o{ HOLDINGS : contains

COMPANIES ||--o{ FINANCIAL_STATEMENTS : files

COMPANIES ||--o{ INSTRUMENTS : lists

INSTRUMENTS ||--o{ QUOTES : prices

USERS ||--o{ WATCHLISTS : creates

USERS ||--o{ ALERTS : configures

```

## OpenTelemetry Conventions

Service name `bhishma.<service>`; attributes: org_id, user_id (hashed), route, db.statement sanitized.

## Backup & Restore Runbook

Nightly PG base backup; WAL archiving; ClickHouse freeze + upload; ES snapshot repository; quarterly restore drill.

## ADR-0001: Monorepo vs polyrepo

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Monorepo chosen for shared types; independent deploy via service folders.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0002: Rust for services

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Memory safety + performance for hot paths; TS only on web/BFF.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0003: Kafka vs NATS

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Kafka for durable event log and replay; NATS rejected for retention requirements.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0004: ClickHouse for ticks

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** OLAP column store for billion-row scans; PG for transactional.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0005: pgvector vs dedicated vector DB

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** pgvector reduces ops complexity at institutional scale tier 1.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0006: BFF optional

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Direct gateway→service for latency; BFF only for aggregation-heavy screens.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0007: JWT access token TTL

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** 15m access + rotating refresh; revoke list in Redis.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0008: Row-level security

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Shared PG with RLS vs DB-per-tenant; RLS for cost efficiency.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0009: WebSocket scaling

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Sticky sessions + Redis pub/sub bridge across pods.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0010: Idempotency

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Idempotency-Key header stored 24h for all POST mutations.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0011: Saga pattern

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Outbox + consumer for cross-service consistency.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0012: API versioning

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** URL /v1 + protobuf package version; breaking changes require /v2.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0013: Demo tenant isolation

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Separate org_id + synthetic data flag on all rows.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0014: Secrets

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** External vault; never commit .env; Compose uses dev-only secrets file gitignored.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0015: Rate limiting

**Status:** Accepted  
**Context:** Bhishma institutional deployment constraints.

**Decision:** Token bucket per org at gateway; burst aligned with contract tier.

**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.

**Alternatives considered:** Listed in architecture review minutes.

## ADR-0016: analytics scaling pattern 16

**Context:** Operational review for `analytics` throughput tier 16.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0017: risk scaling pattern 17

**Context:** Operational review for `risk` throughput tier 17.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0018: gateway scaling pattern 18

**Context:** Operational review for `gateway` throughput tier 18.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0019: auth scaling pattern 19

**Context:** Operational review for `auth` throughput tier 19.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0020: marketdata scaling pattern 20

**Context:** Operational review for `marketdata` throughput tier 20.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0021: company scaling pattern 21

**Context:** Operational review for `company` throughput tier 21.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0022: filings scaling pattern 22

**Context:** Operational review for `filings` throughput tier 22.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0023: pricing scaling pattern 23

**Context:** Operational review for `pricing` throughput tier 23.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0024: news scaling pattern 24

**Context:** Operational review for `news` throughput tier 24.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0025: valuation scaling pattern 25

**Context:** Operational review for `valuation` throughput tier 25.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0026: screening scaling pattern 26

**Context:** Operational review for `screening` throughput tier 26.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0027: portfolio scaling pattern 27

**Context:** Operational review for `portfolio` throughput tier 27.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0028: watchlists scaling pattern 28

**Context:** Operational review for `watchlists` throughput tier 28.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0029: search scaling pattern 29

**Context:** Operational review for `search` throughput tier 29.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0030: ai scaling pattern 30

**Context:** Operational review for `ai` throughput tier 30.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0031: reporting scaling pattern 31

**Context:** Operational review for `reporting` throughput tier 31.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0032: notifications scaling pattern 32

**Context:** Operational review for `notifications` throughput tier 32.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0033: admin scaling pattern 33

**Context:** Operational review for `admin` throughput tier 33.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0034: analytics scaling pattern 34

**Context:** Operational review for `analytics` throughput tier 34.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0035: risk scaling pattern 35

**Context:** Operational review for `risk` throughput tier 35.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0036: gateway scaling pattern 36

**Context:** Operational review for `gateway` throughput tier 36.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0037: auth scaling pattern 37

**Context:** Operational review for `auth` throughput tier 37.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0038: marketdata scaling pattern 38

**Context:** Operational review for `marketdata` throughput tier 38.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0039: company scaling pattern 39

**Context:** Operational review for `company` throughput tier 39.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0040: filings scaling pattern 40

**Context:** Operational review for `filings` throughput tier 40.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0041: pricing scaling pattern 41

**Context:** Operational review for `pricing` throughput tier 41.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0042: news scaling pattern 42

**Context:** Operational review for `news` throughput tier 42.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0043: valuation scaling pattern 43

**Context:** Operational review for `valuation` throughput tier 43.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0044: screening scaling pattern 44

**Context:** Operational review for `screening` throughput tier 44.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0045: portfolio scaling pattern 45

**Context:** Operational review for `portfolio` throughput tier 45.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0046: watchlists scaling pattern 46

**Context:** Operational review for `watchlists` throughput tier 46.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0047: search scaling pattern 47

**Context:** Operational review for `search` throughput tier 47.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0048: ai scaling pattern 48

**Context:** Operational review for `ai` throughput tier 48.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0049: reporting scaling pattern 49

**Context:** Operational review for `reporting` throughput tier 49.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0050: notifications scaling pattern 50

**Context:** Operational review for `notifications` throughput tier 50.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0051: admin scaling pattern 51

**Context:** Operational review for `admin` throughput tier 51.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0052: analytics scaling pattern 52

**Context:** Operational review for `analytics` throughput tier 52.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0053: risk scaling pattern 53

**Context:** Operational review for `risk` throughput tier 53.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0054: gateway scaling pattern 54

**Context:** Operational review for `gateway` throughput tier 54.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0055: auth scaling pattern 55

**Context:** Operational review for `auth` throughput tier 55.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0056: marketdata scaling pattern 56

**Context:** Operational review for `marketdata` throughput tier 56.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0057: company scaling pattern 57

**Context:** Operational review for `company` throughput tier 57.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0058: filings scaling pattern 58

**Context:** Operational review for `filings` throughput tier 58.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0059: pricing scaling pattern 59

**Context:** Operational review for `pricing` throughput tier 59.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.

## ADR-0060: news scaling pattern 60

**Context:** Operational review for `news` throughput tier 60.

**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.

**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.

**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.
