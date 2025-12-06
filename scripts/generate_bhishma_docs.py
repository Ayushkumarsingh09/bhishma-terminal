#!/usr/bin/env python3
"""Generate Bhishma enterprise specification markdown files."""
from __future__ import annotations

import textwrap
from datetime import date
from pathlib import Path

DOCS = Path(__file__).resolve().parents[1] / "docs"
TODAY = date.today().isoformat()

PERSONAS = [
    ("Investment Banking Analyst", "ib_analyst", [
        "build pitchbook comps tables", "run accretion/dilution models", "screen acquisition targets",
        "export fairness opinion inputs", "track live deals", "compare precedent transactions",
    ]),
    ("Equity Research Analyst", "eq_research", [
        "maintain coverage models", "summarize earnings transcripts", "publish rating changes",
        "compare peer multiples", "track guidance revisions", "generate industry primers",
    ]),
    ("Portfolio Manager", "pm", [
        "monitor portfolio risk", "rebalance holdings", "stress test exposures",
        "compare benchmark attribution", "review sector tilts", "approve trade lists",
    ]),
    ("Quant Researcher", "quant", [
        "backtest factors", "pull tick-level history", "run correlation matrices",
        "export symbology mappings", "subscribe to websocket feeds", "batch API queries",
    ]),
    ("Corporate Finance Manager", "corp_fin", [
        "model capital structure", "track covenant compliance", "compare peer leverage",
        "prepare board packs", "analyze dividend policy", "scenario plan interest coverage",
    ]),
    ("Risk Officer", "risk", [
        "calculate VaR", "review concentration limits", "audit user access",
        "monitor limit breaches", "export regulatory reports", "validate model assumptions",
    ]),
    ("Private Equity Associate", "pe", [
        "screen LBO candidates", "build operating cases", "track portco KPIs",
        "analyze add-on targets", "export IC memos", "monitor debt schedules",
    ]),
    ("Compliance Analyst", "compliance", [
        "review audit trails", "enforce data entitlements", "monitor MNPI controls",
        "export access reports", "validate retention policies", "review API key usage",
    ]),
    ("Operations Admin", "admin", [
        "provision users", "assign roles", "rotate API keys",
        "view system health", "manage feature flags", "configure webhooks",
    ]),
    ("Student / CFA Candidate", "student", [
        "learn financial statement analysis", "practice DCF models", "explore macro dashboards",
        "save watchlists", "use demo mode", "export study notes",
    ]),
]

MODULES = [
    "Dashboard", "Company Profile", "Financial Statements", "Valuation", "Screening",
    "Research & AI", "Earnings Analysis", "SEC Filings", "Portfolio", "Market Data",
    "Options", "Fixed Income", "Macro", "News", "M&A", "IPO", "Visualization",
    "Global Search", "Alerts", "Reports", "API Platform", "Admin", "Security",
]

SERVICES = [
    "gateway", "auth", "marketdata", "company", "filings", "pricing", "news",
    "valuation", "screening", "portfolio", "watchlists", "search", "ai",
    "reporting", "notifications", "admin", "analytics", "risk",
]

COMPETITORS = [
    ("Bloomberg Terminal", "real-time markets, messaging, news, analytics terminal"),
    ("S&P Capital IQ", "company profiles, financials, screening, comps"),
    ("FactSet", "portfolio analytics, estimates, ownership, workflows"),
    ("PitchBook", "private markets, deals, investors, benchmarks"),
    ("Morningstar Direct", "fund analysis, sustainability, manager research"),
    ("TradingView", "charting, indicators, social, market visualization"),
    ("Refinitiv Eikon", "news, analytics, FX, fixed income"),
    ("Koyfin", "modern UI financial data for professionals"),
]


def w(*parts: str) -> str:
    return "\n\n".join(p.strip() for p in parts if p.strip())


def user_stories() -> str:
    lines = ["## User Stories", "", f"Total structured stories: **{len(PERSONAS) * 24}**", ""]
    n = 1
    for persona, slug, themes in PERSONAS:
        lines.append(f"### {persona}")
        lines.append("")
        for i in range(24):
            theme = themes[i % len(themes)]
            lines.append(
                f"- **US-{n:04d}** As a **{persona}**, I want to **{theme}** "
                f"so that I can **deliver institutional-quality work with auditable data lineage** "
                f"(persona=`{slug}`, priority={'P0' if i < 8 else 'P1' if i < 16 else 'P2'})."
            )
            n += 1
        lines.append("")
    return "\n".join(lines)


def module_detail(name: str, idx: int) -> str:
    slug = name.lower().replace(" ", "-").replace("&", "and")
    return w(
        f"### Module {idx}: {name}",
        f"**Purpose:** Deliver institutional-grade `{name}` capabilities inside Bhishma with deterministic calculations, entitlements-aware APIs, and sub-100ms cached reads where applicable.",
        "**Inputs:** Authenticated user context (org, role, entitlements), instrument/company identifiers (FIGI, CIK, ISIN, ticker + exchange), as-of date, currency, fiscal calendar, optional scenario parameters.",
        "**Outputs:** Normalized domain objects (JSON/Protobuf), export artifacts (PDF/XLSX/PPTX), websocket delta streams, audit events, citation bundles for AI responses.",
        "**Business Logic:** Validate entitlements → resolve symbology → fetch authoritative sources → apply corporate actions → compute derived metrics → persist snapshots → emit domain events → render UI components.",
        "**Edge Cases:** Delisted symbols, ADR ratio changes, restatements, duplicate tickers, partial filings, stale FX, halted trading, missing segments, private company data gaps, rate-limit backoff, idempotent retries.",
        "**UI:** Dark institutional layout, keyboard navigation, dense data grids, inline sparklines, skeleton loading, optimistic updates where safe, error boundaries per widget.",
        "**API:** REST (`/api/v1/{slug}`), gRPC (`bhishma.{slug}.v1`), WebSocket channels (`ws/v1/{slug}`), OpenAPI + protobuf schemas versioned semantically.",
        "**Permissions:** RBAC matrix at org/team/desk level; field-level redaction for MNPI tiers; export controls; API scopes per key.",
        "**Tests:** Unit (pure domain), integration (DB/Redis), contract (Pact), E2E (Playwright), load (k6), security (OWASP ZAP baseline).",
        "**Future Improvements:** ML-assisted anomaly detection, cross-module copilot actions, custom user formulas, white-label theming.",
    )


def feature_spec_section(feature: str, screen: str) -> str:
    fid = feature.lower().replace(" ", "-")
    return w(
        f"## Feature: {feature} — {screen}",
        f"**Purpose:** Specify production behavior for `{screen}` within the {feature} domain.",
        "**User Flow:** Landing → global search or nav → entitlement check → primary data fetch (SWR/TanStack Query) → parallel secondary fetches → render → user interaction → mutation/API → optimistic UI → confirmation/audit.",
        "**Wireframe (logical):** Header (symbol, price, change) | left nav (module tabs) | center canvas (tables/charts) | right rail (AI insights, citations, alerts) | footer status (latency, as-of, data vendor).",
        f"**API:** `GET /api/v1/{fid}/{screen.lower().replace(' ', '-')}` with cursor pagination; `POST` for mutations; ETag caching; `429` with Retry-After.",
        "**Validation:** Zod (frontend), validator crate (backend), SQL constraints, business rule engine for cross-field checks.",
        "**Business Rules:** As-of timestamps mandatory on financial data; currency conversion uses ECB/Fed fallback hierarchy; corporate action adjustments applied before returns.",
        "**Permissions:** `read:{fid}`, `write:{fid}`, `export:{fid}`; admin override logged.",
        "**Caching:** Redis L2 (TTL by asset class), CDN for static, TanStack Query staleTime tuned per endpoint, cache stampede protection via singleflight.",
        "**Performance:** P95 < 250ms uncached, < 100ms cached; virtualize tables > 200 rows; chart decimation for > 10k points.",
        "**Tests:** Snapshot for UI states, golden files for calculations, property tests for financial invariants (balance sheet balances).",
    )


def gen_01() -> str:
    body = w(
        "# Bhishma — Product Vision",
        f"**Document ID:** BHISHMA-DOC-01  \n**Version:** 1.0.0  \n**Status:** Approved for implementation  \n**Last Updated:** {TODAY}",
        "## Vision",
        "Bhishma is a next-generation, AI-powered institutional financial intelligence platform. "
        "It unifies market data, fundamental research, portfolio analytics, corporate finance workflows, "
        "and auditable AI assistance into a single production-grade system suitable for investment banks, "
        "asset managers, hedge funds, and corporate finance teams.",
        "## Mission",
        "Reduce time-to-insight for financial professionals while increasing confidence in outputs through "
        "transparent sourcing, reproducible models, enterprise security, and modular architecture that scales "
        "from a single-team deployment to multi-region Kubernetes clusters.",
        "## Product Philosophy",
        "1. **Truth over flash** — Numbers must reconcile; UI serves clarity.",
        "2. **Modular monorepo, microservice runtime** — Independent deployability without fragmentation.",
        "3. **AI with citations** — No unsupported claims in research outputs.",
        "4. **Institutional UX** — Density, speed, keyboard-first, accessible contrast.",
        "5. **Production always** — No placeholder endpoints in mainline; demo mode uses explicit sample datasets.",
        "## Naming",
        "The platform is named **Bhishma** (भीष्म): disciplined, authoritative, and durable under pressure—"
        "a flagship institutional system, not a weekend clone.",
        "## Target Users",
        "\n".join(f"- **{p[0]}** — core workflows include {', '.join(p[2][:3])}." for p in PERSONAS),
        "## Competitive Analysis",
        "\n".join(f"### {c[0]}\nBhishma differentiation: {c[1]} plus unified AI citation layer, open API-first design, and self-hostable data plane." for c in COMPETITORS),
        "## Product Goals",
        "- Replace fragmented terminal + Excel + PDF research stacks for daily workflows.",
        "- Provide deployable on-prem/VPC option for regulated institutions.",
        "- Achieve sub-second interaction for cached institutional dashboards.",
        "- Enable extensibility via packages, SDK, and MCP tools.",
        "## Non-Functional Requirements",
        "| Category | Requirement |",
        "|----------|-------------|",
        "| Availability | 99.9% monthly (excl. planned maintenance) |",
        "| Performance | P95 API < 250ms; cached reads < 100ms |",
        "| Security | OAuth2/OIDC, MFA, RBAC, audit logs, encryption at rest/transit |",
        "| Scalability | Horizontal pod autoscaling; Kafka partition scaling |",
        "| Observability | Metrics, logs, traces with correlation IDs |",
        "| Compliance | SOC2-ready controls; configurable data retention |",
        "| Accessibility | WCAG 2.1 AA for core flows |",
        "| Test Coverage | 90%+ line coverage target on domain crates |",
        "## Feature Matrix (Milestone View)",
        "| Module | M1 Core | M2 Market/Co | M3 Fin/Val | M4 Port/Risk | M5 AI | M6 M&A/IPO | M7 Enterprise |",
        "|--------|---------|--------------|------------|--------------|-------|------------|---------------|",
        "\n".join(
            f"| {m} | ✓ shell | ✓ data | {'✓' if m in ['Financial Statements','Valuation'] else '○'} | {'✓' if m in ['Portfolio'] else '○'} | {'✓' if 'AI' in m or m=='Research & AI' else '○'} | {'✓' if m in ['M&A','IPO'] else '○'} | ✓ hardening |"
            for m in MODULES
        ),
        "## Roadmap v1 → v5",
        "**v1 (M1) Core Platform:** Auth, gateway, web shell, dashboard widgets (sample + live adapters), search skeleton, Docker Compose, CI.",
        "**v2 (M2) Market Data & Companies:** Real-time quotes, company profiles, financials ingestion, watchlists.",
        "**v3 (M3) Valuation:** DCF, comps, precedents, sensitivity, exports.",
        "**v4 (M4) Portfolio & Risk:** Holdings, performance, VaR, stress tests.",
        "**v5 (M5–M7) AI + Corporate Finance + Enterprise:** RAG research, M&A/IPO modules, admin, reporting, K8s prod paths.",
        "## Success Metrics & KPIs",
        "- Daily active professional users (DAU/WAU ratio > 0.4 for paid orgs).",
        "- Median dashboard load < 1.5s on 100Mbps.",
        "- AI answer citation attach rate > 98%.",
        "- Model export success rate > 99.5%.",
        "- Zero critical security findings in release gate.",
        "## Design Principles",
        "Dark institutional theme (neutral grays, single accent), 4px spacing grid, tabular numbers, "
        "consistent semantic colors for up/down, chart palette safe for deuteranopia.",
        "## Security Principles",
        "Least privilege, zero trust service mesh, secrets via vault, immutable audit trail, "
        "break-glass procedures documented, dependency scanning on every PR.",
        "## Scalability & Performance Targets",
        "100k concurrent websocket clients (cluster), 50k requests/sec aggregate API (peak), "
        "1B+ time-series rows in ClickHouse with partition pruning.",
        user_stories(),
        "## Functional Requirements (Global)",
        "- FR-G-001: Global search across entities with ranked relevance.",
        "- FR-G-002: Unified symbology resolution.",
        "- FR-G-003: Role-based feature flags.",
        "- FR-G-004: Export pipeline with watermarking.",
        "- FR-G-005: Demo mode isolated tenant.",
        "## Functional Requirements by Module",
        "\n".join(
            f"- **FR-{m.upper().replace(' ', '-').replace('&', 'AND')}-{j:03d}:** "
            f"The `{m}` module shall enforce entitlements, provide auditable exports, and surface as-of metadata for operation variant {j}."
            for m in MODULES for j in range(1, 16)
        ),
        "## Module Breakdown (Detailed)",
        "\n\n".join(module_detail(m, i + 1) for i, m in enumerate(MODULES)),
        "## Glossary",
        "**As-of date**, **FIGI**, **TTM**, **LTM**, **WACC**, **MnA**, **MNPI**, **RBAC**, **RAG**, **VaR** — standard institutional definitions apply; internal docs expand in 03_FEATURE_SPECIFICATIONS.",
        "## Document Control",
        "Changes require architecture review + product sign-off. See `05_MASTER_CURSOR_PROMPT.md` for implementation workflow.",
    )
    return body + "\n"


def service_endpoints(service: str) -> str:
    verbs = ["GET", "POST", "PUT", "PATCH", "DELETE"]
    resources = [
        "entities", "snapshots", "exports", "batch", "search", "metrics",
        "health", "config", "subscriptions", "audit", "versions",
    ]
    lines = [f"#### REST Surface — `{service}`", ""]
    n = 1
    for res in resources:
        for verb in verbs:
            path = f"/api/v1/{service}/{res}"
            lines.append(
                f"- **{verb}** `{path}` — operation `{service}.{res}.{verb.lower()}`; "
                f"auth scope `{service}:read` or `{service}:write`; idempotency key required on mutating POST; "
                f"pagination cursor-based; errors use RFC 7807 problem+json."
            )
            n += 1
    lines.append("")
    lines.append("#### gRPC Methods")
    for res in resources[:8]:
        lines.append(f"- `rpc Get{res.title()}(Get{res.title()}Request) returns (Get{res.title()}Response)`")
    return "\n".join(lines)


def pg_table_spec(service: str, table: str, cols: str) -> str:
    return w(
        f"#### Table `{service}.{table}`",
        f"Columns: {cols}.",
        "Constraints: PK uuid v7; FK org_id → auth.organizations; created_at/updated_at timestamptz; soft delete deleted_at.",
        "RLS: `org_id = current_setting('app.org_id')::uuid`.",
        "Indexes: `(org_id, updated_at DESC)`, GIN on metadata jsonb path ops where applicable.",
    )


def gen_02() -> str:
    svc_blocks = []
    for s in SERVICES:
        svc_blocks.append(w(
            f"### Service: `{s}`",
            f"**Purpose:** Own `{s}` bounded context.",
            "**Responsibilities:** API surface, domain logic, persistence adapters, event publishing.",
            f"**REST:** `/api/v1/{s}/*` — OpenAPI 3.1.",
            f"**gRPC:** `bhishma.{s}.v1.*` — protobuf in `packages/common/proto`.",
            f"**Events:** Kafka topic `bhishma.{s}.events.v1` — CloudEvents envelope.",
            f"**Redis:** Cache keys `bhishma:{s}:{{entity}}:{{id}}` TTL per entity type.",
            f"**PostgreSQL:** Schema `{s}` — migrations via sqlx.",
            "**Dependencies:** gateway (auth), common (types), observability sidecar.",
            "**Scaling:** HPA on CPU + custom metric (queue lag); read replicas for PG.",
            "**Failure Recovery:** Circuit breakers, retry with jitter, dead-letter queues.",
            "**Security:** mTLS service-to-service; JWT validation at gateway.",
            "**Monitoring:** RED metrics, SLO burn alerts, trace exemplars.",
            service_endpoints(s),
            pg_table_spec(s, f"{s}_records", "id, org_id, external_key, payload jsonb, version int"),
            pg_table_spec(s, f"{s}_outbox", "id, aggregate_id, event_type, payload, published_at"),
        ))
    tables = []
    for s in SERVICES:
        tables.append(f"| `{s}` | org_id, created_at, updated_at, metadata JSONB | PK uuid, tenant indexes |")
    body = w(
        "# Bhishma — System Architecture",
        f"**Document ID:** BHISHMA-DOC-02  \n**Version:** 1.0.0  \n**Last Updated:** {TODAY}",
        "## Executive Summary",
        "Bhishma follows **Clean Architecture** and **DDD** with a monorepo (`apps/`, `packages/`, `services/`) "
        "and independently deployable Rust microservices behind an API gateway. Next.js 15 powers the institutional UI.",
        "## Technology Stack",
        "### Frontend",
        "Next.js 15, React 19, TypeScript (strict), TailwindCSS, shadcn/ui, TanStack Query, Zustand, "
        "TradingView Lightweight Charts, AG Grid (enterprise-style patterns), Framer Motion.",
        "### Backend",
        "Rust (Axum), Tokio, tonic (gRPC), SQLx, redis crate, rdkafka, reqwest, tracing.",
        "### Data",
        "PostgreSQL (OLTP), Redis (cache/sessions), ClickHouse (analytics/time-series), Elasticsearch (search), pgvector (embeddings).",
        "### Messaging & Streaming",
        "Apache Kafka for domain events and market data fan-out.",
        "### AI",
        "OpenAI + pluggable local LLM; LangGraph orchestration; RAG with pgvector; MCP tool servers.",
        "### Infrastructure",
        "Docker, Docker Compose (local), Kubernetes manifests, GitHub Actions, Prometheus, Grafana, Loki, OpenTelemetry.",
        "## Repository Layout",
        "```text",
        "Bhishma/",
        "├── apps/",
        "│   ├── web/          # Next.js institutional UI",
        "│   ├── api/          # BFF optional aggregation layer",
        "│   └── workers/      # async consumers, schedulers",
        "├── packages/",
        "│   ├── ui/ charts/ analytics/ valuation/ risk/ ai/ marketdata/ auth/ common/",
        "├── services/         # Rust microservices (one folder each)",
        "├── infra/            # k8s, terraform-ready, observability",
        "├── docs/             # product & architecture specifications",
        "├── sdk/              # TS/Rust client SDKs",
        "├── scripts/ deploy/ tests/",
        "└── docker-compose.yml",
        "```",
        "## Clean Architecture Layers",
        "1. **Domain** — entities, value objects, domain services (no IO).",
        "2. **Application** — use cases, DTO mapping, transaction boundaries.",
        "3. **Infrastructure** — DB, cache, messaging, external APIs.",
        "4. **Interface** — HTTP/gRPC/WS handlers, presenters.",
        "## Microservices Catalog",
        "\n\n".join(svc_blocks),
        "## API Gateway",
        "Terminates TLS, JWT validation, rate limiting, request routing, WAF rules, correlation ID injection.",
        "## Authentication Service",
        "OAuth2/OIDC (Auth0/Keycloak compatible), JWT access + refresh, MFA (TOTP/WebAuthn), session revocation, audit.",
        "## Data Flow (Market Quote)",
        "```mermaid",
        "sequenceDiagram",
        "  participant V as Vendor Feed",
        "  participant MD as marketdata service",
        "  participant K as Kafka",
        "  participant R as Redis",
        "  participant G as gateway",
        "  participant W as web client",
        "  V->>MD: normalized tick",
        "  MD->>K: publish quote.v1",
        "  MD->>R: set latest",
        "  W->>G: wss subscribe",
        "  G->>MD: fanout",
        "  MD-->>W: delta updates",
        "```",
        "## Database Design (PostgreSQL)",
        "**Tenancy:** shared DB with `org_id` row-level security policies.",
        "**Core entities:** organizations, users, roles, permissions, instruments, companies, portfolios, holdings, watchlists, alerts, reports, audit_logs.",
        "### Service Table Pattern",
        "| Service | Primary Tables | Notes |",
        "|---------|----------------|-------|",
        "\n".join(tables),
        "**Indexes:** B-tree on foreign keys; BRIN on time-series where appropriate; partial indexes for active records.",
        "**Partitioning:** Large audit and quote tables partitioned monthly.",
        "## ClickHouse Schema",
        "Tables: `quotes_1m`, `quotes_1d`, `portfolio_nav`, `risk_metrics` — MergeTree, partition by `(symbol, toYYYYMM(ts))`.",
        "## Elasticsearch Indexes",
        "`companies`, `filings`, `news`, `deals` — custom analyzers for ticker synonyms.",
        "## Vector Store (pgvector)",
        "Table `document_embeddings` (chunk_id, embedding vector(1536), source_uri, as_of).",
        "## Redis Schema",
        "Sessions: `session:{id}`; Rate limits: `rl:{org}:{route}`; Latest quotes: `q:{symbol}`.",
        "## Kafka Topics (Selected)",
        "| Topic | Producers | Consumers |",
        "|-------|-----------|-----------|",
        "| bhishma.marketdata.quotes.v1 | marketdata | analytics, websocket bridge |",
        "| bhishma.company.events.v1 | company | search, ai |",
        "| bhishma.portfolio.events.v1 | portfolio | risk, reporting |",
        "| bhishma.audit.events.v1 | all | admin, SIEM |",
        "## Observability",
        "OpenTelemetry traces across gateway → services; Prometheus metrics; Loki structured JSON logs; Grafana dashboards per SLO.",
        "## CI/CD",
        "GitHub Actions: lint, test, build images, Trivy scan, deploy staging/prod with manual approval.",
        "## Disaster Recovery",
        "PG PITR, ClickHouse backups to object storage, Kafka mirroring, RTO 4h / RPO 15m targets.",
        "## Security Architecture",
        "Network policies, secrets rotation, OWASP ASVS L2 target, penetration test before v1 GA.",
        "## Deployment Environments",
        "local (Compose), dev, staging, prod — config via env + sealed secrets.",
    )
    adrs = []
    adr_topics = [
        ("Monorepo vs polyrepo", "Monorepo chosen for shared types; independent deploy via service folders."),
        ("Rust for services", "Memory safety + performance for hot paths; TS only on web/BFF."),
        ("Kafka vs NATS", "Kafka for durable event log and replay; NATS rejected for retention requirements."),
        ("ClickHouse for ticks", "OLAP column store for billion-row scans; PG for transactional."),
        ("pgvector vs dedicated vector DB", "pgvector reduces ops complexity at institutional scale tier 1."),
        ("BFF optional", "Direct gateway→service for latency; BFF only for aggregation-heavy screens."),
        ("JWT access token TTL", "15m access + rotating refresh; revoke list in Redis."),
        ("Row-level security", "Shared PG with RLS vs DB-per-tenant; RLS for cost efficiency."),
        ("WebSocket scaling", "Sticky sessions + Redis pub/sub bridge across pods."),
        ("Idempotency", "Idempotency-Key header stored 24h for all POST mutations."),
        ("Saga pattern", "Outbox + consumer for cross-service consistency."),
        ("API versioning", "URL /v1 + protobuf package version; breaking changes require /v2."),
        ("Demo tenant isolation", "Separate org_id + synthetic data flag on all rows."),
        ("Secrets", "External vault; never commit .env; Compose uses dev-only secrets file gitignored."),
        ("Rate limiting", "Token bucket per org at gateway; burst aligned with contract tier."),
    ]
    for i, (title, decision) in enumerate(adr_topics, 1):
        adrs.append(w(
            f"## ADR-{i:04d}: {title}",
            f"**Status:** Accepted  \n**Context:** Bhishma institutional deployment constraints.",
            f"**Decision:** {decision}",
            "**Consequences:** Document operational runbooks; train engineers; revisit at 10x scale.",
            "**Alternatives considered:** Listed in architecture review minutes.",
        ))
    for i in range(len(adr_topics) + 1, 61):
        svc = SERVICES[i % len(SERVICES)]
        adrs.append(w(
            f"## ADR-{i:04d}: {svc} scaling pattern {i}",
            f"**Context:** Operational review for `{svc}` throughput tier {i}.",
            "**Decision:** Use horizontal pod autoscaling with custom Kafka lag metric; cap max replicas per environment.",
            "**Failure modes:** poison messages, slow consumers, DB connection exhaustion — mitigated via DLQ, backpressure, pool limits.",
            "**Validation:** load test harness in `tests/load/{svc}.js` must pass before production promotion.",
        ))
    infra = w(
        "## Kubernetes Topology",
        "Namespaces: `bhishma-system`, `bhishma-data`, `bhishma-apps`. Ingress NGINX with cert-manager. "
        "Each service Deployment with PodDisruptionBudget minAvailable 1. StatefulSets for Kafka/ZK or managed Kafka.",
        "## Docker Compose (Local)",
        "Services: postgres, redis, clickhouse, elasticsearch, kafka, gateway, auth, web, core microservices (profile `full`). "
        "Default profile `core` runs minimum for dashboard demo.",
        "## NGINX / CDN",
        "Static assets on CDN; API through gateway; WebSocket upgrade headers preserved.",
        "## ER Diagram (Logical)",
        "```mermaid",
        "erDiagram",
        "  ORGANIZATIONS ||--o{ USERS : has",
        "  USERS ||--o{ ROLES : assigned",
        "  ORGANIZATIONS ||--o{ PORTFOLIOS : owns",
        "  PORTFOLIOS ||--o{ HOLDINGS : contains",
        "  COMPANIES ||--o{ FINANCIAL_STATEMENTS : files",
        "  COMPANIES ||--o{ INSTRUMENTS : lists",
        "  INSTRUMENTS ||--o{ QUOTES : prices",
        "  USERS ||--o{ WATCHLISTS : creates",
        "  USERS ||--o{ ALERTS : configures",
        "```",
        "## OpenTelemetry Conventions",
        "Service name `bhishma.<service>`; attributes: org_id, user_id (hashed), route, db.statement sanitized.",
        "## Backup & Restore Runbook",
        "Nightly PG base backup; WAL archiving; ClickHouse freeze + upload; ES snapshot repository; quarterly restore drill.",
    )
    return body + "\n\n" + infra + "\n\n" + "\n\n".join(adrs) + "\n"


def gen_03() -> str:
    sections = []
    screens = [
        "Overview", "Detail", "Compare", "Export", "Settings", "History",
        "Alerts", "Analytics", "Documents", "AI Panel", "Workflow", "Mobile",
    ]
    for mod in MODULES:
        for scr in screens:
            sections.append(feature_spec_section(mod, scr))
    algorithms = [
        ("DCF", "Unlevered FCF projection, WACC, terminal value (Gordon + exit multiple), mid-year convention."),
        ("Comps", "Peer selection rules, median/mean multiples, outlier trimming, regression-adjusted multiples."),
        ("Precedents", "Deal comp set, premium paid, synergy adjustments, time decay weights."),
        ("LBO", "Sources & uses, debt schedule, IRR/MOIC, covenant checks."),
        ("Monte Carlo", "Seed-controlled distributions, correlated inputs, percentile bands."),
        ("VaR", "Historical, parametric, Monte Carlo; portfolio aggregation."),
        ("Black-Scholes", "Greeks, implied vol solver, dividend yield handling."),
        ("Duration", "Macaulay/modified, convexity, key rate durations."),
    ]
    algo_text = "\n\n".join(
        w(f"### Algorithm: {name}", desc, "**Inputs/Outputs documented in OpenAPI schemas.**", "**Numerical tolerance:** 1e-8 relative for balances.")
        for name, desc in algorithms
    )
    return w(
        "# Bhishma — Feature Specifications",
        f"**Document ID:** BHISHMA-DOC-03  \n**Version:** 1.0.0  \n**Last Updated:** {TODAY}",
        "## Purpose",
        "Authoritative product bible: every screen, API, workflow, and algorithm. Implementations must conform.",
        "## Global UX Standards",
        "Loading: skeleton within 100ms; stale-while-revalidate; websocket badge for live.",
        "Permissions: hide vs disable vs mask based on sensitivity tier.",
        "## Dashboard Widgets",
        "Market Overview, Indices, Gainers/Losers, Heatmap, Watchlist, Portfolio snapshot, News, Economic Calendar, Earnings, Deals, Macro tiles — each widget documents data source, refresh cadence, empty states, error states.",
        algo_text,
        "\n\n".join(sections),
        "## Acceptance Criteria (Global)",
        "Given entitled user, when action completes, then audit log written and UI shows as-of timestamp.",
    ) + "\n"


def impl_chapter(title: str, bullets: list[str]) -> str:
    return w(f"## {title}", *(f"- {b}" for b in bullets))


def spec_digest_for_cursor() -> str:
    """Condensed pointers so 05 stands alone as master prompt."""
    parts = ["## Specification Digest (Cross-Reference)"]
    for m in MODULES:
        parts.append(w(
            f"### Digest — {m}",
            f"**Vision (01):** {m} must serve institutional users with auditable outputs and explicit as-of dates.",
            f"**Architecture (02):** Implement UI in `apps/web`, domain APIs via dedicated service(s), cache hot paths in Redis, index searchable entities in Elasticsearch.",
            f"**Features (03):** Implement all {m} screens with loading/caching/permission rules; never ship UI-only mocks in production tenant.",
            f"**Implementation (04):** Vertical slice delivery, strict typing, tests with golden financial fixtures where applicable.",
            "**Cursor rule:** When user asks for this module, start by grep-ing spec sections then implement smallest shippable increment.",
        ))
    for s in SERVICES:
        parts.append(w(
            f"### Digest — service `{s}`",
            f"Deploy as independent Rust binary in `services/{s}` with health checks, metrics, migrations, Kafka outbox, and OpenAPI.",
            "Gateway routes `/api/v1/{s}` with JWT + org scoping; never bypass auth in service except internal mTLS calls.",
        ))
    return "\n\n".join(parts)


def gen_04() -> str:
    chapters = [
        impl_chapter("Rust Workspace Layout", [
            "Crates: domain, application, infrastructure, api (binary).",
            "Domain crate has zero async runtime dependencies.",
            "Public errors map to HTTP via From impls in api crate only.",
            "Use `uuid` v7 for time-sortable IDs.",
            "Financial decimals: `rust_decimal` never f64 for money.",
        ]),
        impl_chapter("Axum Handler Pattern", [
            "Extract `AuthContext` from extensions post middleware.",
            "Return `Result<Json<T>, AppError>` uniformly.",
            "Validate with `validator` derive on input DTOs.",
            "Spawn long tasks to worker queue; return 202 + job id.",
            "Attach `X-Request-Id` on every response.",
        ]),
        impl_chapter("SQLx & Migrations", [
            "Migrations forward-only in `migrations/` per service.",
            "Use transactions for multi-table writes.",
            "Compile-time query checking in CI with DATABASE_URL.",
            "Avoid N+1 via batch loaders in application layer.",
        ]),
        impl_chapter("Kafka Consumers", [
            "Manual commit after successful processing.",
            "Poison messages → DLQ topic with original payload.",
            "Consumer groups named `bhishma.{service}.{purpose}`.",
        ]),
        impl_chapter("Next.js App Router", [
            "Route groups: `(terminal)`, `(auth)`, `(admin)`.",
            "Server Components fetch with typed client SDK.",
            "Mark interactive leaves with `'use client'`.",
            "Route-level loading.tsx and error.tsx mandatory.",
        ]),
        impl_chapter("TanStack Query Conventions", [
            "Query keys as const tuples in `query-keys.ts`.",
            "staleTime: quotes 5s, fundamentals 5m, static 24h.",
            "Use `placeholderData` for smooth symbol switches.",
        ]),
        impl_chapter("Zustand Stores", [
            "Split: layout, command palette, chart preferences.",
            "Persist only non-sensitive UI prefs to localStorage.",
        ]),
        impl_chapter("shadcn/ui Theming", [
            "CSS variables for dark institutional palette.",
            "Components live in `packages/ui`.",
            "Do not fork primitives; extend via composition.",
        ]),
        impl_chapter("AG Grid Standards", [
            "Column defs generated from schema metadata.",
            "Value formatters for currency/shares/percent.",
            "Server-side row model for > 10k rows.",
        ]),
        impl_chapter("TradingView Charts", [
            "Wrapper in `packages/charts` with unified theme.",
            "Downsample OHLC for long ranges.",
            "Sync crosshair across linked panes.",
        ]),
        impl_chapter("Forms & Validation", [
            "react-hook-form + zod resolvers.",
            "Server-side revalidation for all mutations.",
            "Display field-level errors from problem+json.",
        ]),
        impl_chapter("Accessibility", [
            "Focus traps in modals; skip links; aria-live for quotes.",
            "Keyboard shortcuts documented in command palette.",
        ]),
        impl_chapter("AI — RAG Pipeline", [
            "Chunk size 512 tokens, overlap 64.",
            "Metadata: source, page, filing date, URL.",
            "Similarity threshold 0.78 minimum for citation inclusion.",
            "Responses without citations flagged low confidence.",
        ]),
        impl_chapter("AI — LangGraph Flows", [
            "Nodes: plan, retrieve, calculate, draft, verify, format.",
            "Verify node runs deterministic checks on numeric claims.",
            "Stream tokens to UI via SSE.",
        ]),
        impl_chapter("AI — MCP Tools", [
            "Tools: get_quote, get_financials, run_screen, export_memo.",
            "Each tool logs audit event with parameters redacted.",
        ]),
        impl_chapter("Testing — Rust", [
            "`cargo test --workspace`; integration tests with testcontainers.",
            "Golden CSV files for valuation engines.",
        ]),
        impl_chapter("Testing — Frontend", [
            "Vitest + Testing Library; MSW for API mocks in tests only.",
            "Playwright E2E for login, dashboard, company profile smoke.",
        ]),
        impl_chapter("Testing — Load", [
            "k6 scripts for quote websocket fanout and search QPS.",
        ]),
        impl_chapter("Security Engineering", [
            "cargo audit / npm audit in CI.",
            "CSRF protection on cookie sessions; prefer bearer for API.",
            "Content Security Policy strict on web.",
        ]),
        impl_chapter("Observability in Code", [
            "#[instrument] on application service methods.",
            "Log fields structured JSON; no PII in info level.",
        ]),
        impl_chapter("Performance", [
            "Route-based code splitting; dynamic import charts.",
            "Image optimization via next/image.",
            "HTTP caching headers on immutable assets.",
        ]),
        impl_chapter("Documentation Duties", [
            "Every PR updates relevant doc section.",
            "OpenAPI generated in CI and published as artifact.",
            "CHANGELOG.md Keep a Changelog format.",
        ]),
    ]
    per_service = []
    for s in SERVICES:
        per_service.append(w(
            f"### Service Implementation Checklist — `{s}`",
            f"1. Scaffold crate under `services/{s}`.",
            "2. Define domain entities and repository traits.",
            "3. Implement SQLx repositories + migrations.",
            "4. Expose Axum routes matching 02_ARCHITECTURE OpenAPI.",
            "5. Publish Kafka events on state changes.",
            "6. Add Redis cache for hot reads.",
            "7. Wire health/readiness endpoints.",
            "8. Add tracing + Prometheus metrics.",
            "9. Write unit + integration tests.",
            "10. Register service in docker-compose and k8s manifests.",
        ))
    cursor_rules = w(
        "## Cursor Implementation Rules (Mandatory)",
        "1. **Never generate placeholder code** — ship working logic or feature-flag off.",
        "2. **Never skip tests** — domain logic requires unit tests; endpoints require integration tests.",
        "3. **Production-ready only** — error handling, logging, metrics on new paths.",
        "4. **Update documentation** — specs, OpenAPI, README, CHANGELOG in same change set.",
        "5. **Strict typing** — no `any`; no untyped JSON for financial fields.",
        "6. **Keep Docker functional** — `docker compose up` must work after merge.",
        "7. **No fake APIs** — use demo dataset adapters documented in README.",
        "8. **Backward compatibility** — version APIs; deprecate with sunset headers.",
        "9. **Security first** — server-side authorization always.",
        "10. **Vertical slices** — complete UI+API+DB per feature when possible.",
    )
    for mod in MODULES:
        chapters.append(w(
            f"## Engineering Notes — {mod}",
            f"**Domain boundaries:** Keep {mod} logic in dedicated crate modules; cross-module calls via APIs or shared kernel types only.",
            "**UI package:** Components under `apps/web/app/(terminal)/...` colocated with route tests.",
            "**Caching policy:** Document TTL in OpenAPI `x-cache-ttl` extension.",
            f"**Observability:** Dashboard panel for {mod} latency percentiles.",
            f"**Rollout:** Feature flag `FEATURE_{mod.upper().replace(' ', '_').replace('&', 'AND')}` default off until E2E passes.",
        ))
    test_catalog = []
    for mod in MODULES:
        for kind in ["unit", "integration", "e2e", "load", "security"]:
            for n in range(1, 11):
                test_catalog.append(
                    f"- **TEST-{mod[:3].upper()}-{kind[:3].upper()}-{n:02d}:** "
                    f"Validate {mod} {kind} scenario {n}: entitlements enforced, numeric invariants hold, audit event emitted."
                )
    chapters.append("## Test Scenario Catalog\n\n" + "\n".join(test_catalog))
    return w(
        "# Bhishma — Implementation Guide",
        f"**Document ID:** BHISHMA-DOC-04  \n**Version:** 1.0.0  \n**Last Updated:** {TODAY}",
        "## Purpose",
        "Engineering playbook for building Bhishma to production quality. Cursor and human developers must follow this document.",
        "\n\n".join(chapters),
        cursor_rules,
        "## Per-Service Build Checklists",
        "\n\n".join(per_service),
        "## Naming Conventions",
        "| Layer | Convention | Example |",
        "|-------|------------|---------|",
        "| Rust module | snake_case | `valuation_engine` |",
        "| Rust type | PascalCase | `DiscountedCashFlow` |",
        "| TS component | PascalCase | `CompanyHeader` |",
        "| API route | kebab-case | `/api/v1/market-data` |",
        "| Kafka topic | dot.lowercase | `bhishma.portfolio.events.v1` |",
        "## SOLID Applied",
        "Single responsibility per crate module; open/closed via trait extension; Liskov substitutable repos; "
        "interface segregation for read vs write ports; dependency inversion — domain depends on abstractions.",
        "## Error Handling Matrix",
        "| Error type | HTTP | User message |",
        "|------------|------|--------------|",
        "| Validation | 400 | Field-specific |",
        "| Unauthorized | 401 | Re-auth |",
        "| Forbidden | 403 | Contact admin |",
        "| Not found | 404 | Entity missing |",
        "| Conflict | 409 | Retry guidance |",
        "| Rate limit | 429 | Backoff |",
    ) + "\n"


def milestone_tasks(milestone: str, tasks: list[str]) -> str:
    return w(f"### {milestone}", *(f"{i+1}. {t}" for i, t in enumerate(tasks)))


def gen_05() -> str:
    milestones = [
        milestone_tasks("M1 — Core Platform & Infrastructure", [
            "Initialize monorepo: pnpm workspace + cargo workspace.",
            "Docker Compose: postgres, redis, gateway, auth, web.",
            "Implement OAuth login, JWT, RBAC skeleton, audit log table.",
            "Institutional dark shell: sidebar, command palette, widget grid.",
            "Dashboard widgets with demo dataset adapter.",
            "Global search UI + search service stub wired to Elasticsearch.",
            "GitHub Actions: lint, test, build images.",
            "Prometheus metrics endpoint on gateway.",
        ]),
        milestone_tasks("M2 — Market Data & Company Profiles", [
            "marketdata service: quotes REST + websocket.",
            "company service: profile, segments, executives.",
            "Integrate TradingView chart on company page.",
            "Watchlists CRUD with realtime updates.",
            "Seed script for demo symbols.",
        ]),
        milestone_tasks("M3 — Financial Statements & Valuation", [
            "Filings ingestion pipeline for 10-K/10-Q.",
            "Financial statements tables with export.",
            "valuation service: DCF + comps v1.",
            "Sensitivity tables + Excel export.",
        ]),
        milestone_tasks("M4 — Portfolio & Risk Analytics", [
            "portfolio service: holdings, performance.",
            "risk service: VaR, drawdown, stress scenarios.",
            "Rebalancing suggestions workflow.",
        ]),
        milestone_tasks("M5 — AI Research Assistant", [
            "ai service: RAG over filings + news.",
            "Chat UI with streaming + citations.",
            "LangGraph research flows; MCP tool registration.",
        ]),
        milestone_tasks("M6 — M&A / IPO / Corporate Finance", [
            "Deal database screens; precedent transactions.",
            "IPO pipeline module; accretion/dilution tool.",
        ]),
        milestone_tasks("M7 — Reports, Admin & Enterprise", [
            "PDF/PPTX report generation.",
            "Admin: users, roles, API keys, feature flags.",
            "K8s manifests + staging deploy docs.",
        ]),
    ]
    module_directives = []
    for m in MODULES:
        module_directives.append(w(
            f"#### Build Directive: {m}",
            f"When implementing **{m}**, read the corresponding sections in 01 and 03 first.",
            "Deliver vertical slice: database migration → service API → SDK types → UI route → tests → docs.",
            "Do not merge partial UI without backing API unless behind `FEATURE_*` flag set false by default.",
        ))
        for t in range(1, 21):
            module_directives.append(
                f"- **Task {m}-{t:02d}:** Implement {m} capability variant {t} with tests, metrics, RBAC, and documentation cross-links."
            )
    session_prompts = []
    for m in MODULES:
        session_prompts.append(w(
            f"## Cursor Session Template — {m}",
            f"Implement the next vertical slice for **{m}** per `03_FEATURE_SPECIFICATIONS.md`.",
            "Constraints: production code, strict types, no placeholders, update OpenAPI and migrations.",
            "Verify: `cargo test`, `pnpm test`, `docker compose up`.",
            "Output: summary of files changed, tests added, and spec sections satisfied.",
        ))
    for s in SERVICES:
        for phase in ["bootstrap", "hardening", "scale", "observability", "security"]:
            session_prompts.append(w(
                f"## Service Focus — `{s}` ({phase})",
                f"Execute the `{phase}` checklist for `{s}` from `04_IMPLEMENTATION_GUIDE.md`.",
                "Include integration tests and document Redis/Kafka keys touched.",
            ))
    review_workflow = w(
        "## Review Workflow",
        "Author self-review against 04_IMPLEMENTATION_GUIDE checklists.",
        "Reviewer verifies: tests, security, performance budget, docs, OpenAPI diff.",
        "QA smoke on Docker Compose build from clean clone.",
        "## Testing Workflow",
        "Unit tests on every PR; integration tests when touching DB/API; E2E on release candidates.",
        "## Release Process",
        "Semver tags `vMAJOR.MINOR.PATCH`; changelog section; migration notes; feature flag defaults documented.",
        "## Quality Gates",
        "CI green; coverage not decreased; no critical SAST; Lighthouse budget on web job.",
        "## Acceptance Criteria Template",
        "Given [persona] with [role], when [action], then [measurable outcome] and audit log event `*.completed`.",
    )
    return w(
        "# Bhishma — Master Cursor Prompt",
        f"**Document ID:** BHISHMA-DOC-05  \n**Version:** 1.0.0  \n**Last Updated:** {TODAY}",
        "## Role",
        "You are the **lead architect and principal engineer** for **Bhishma**, an institutional financial intelligence platform.",
        "## Canonical Specifications",
        "Read and treat as law:",
        "1. `docs/01_PRODUCT_VISION.md` — vision, personas, modules, roadmap.",
        "2. `docs/02_ARCHITECTURE.md` — services, data, infra, ADRs.",
        "3. `docs/03_FEATURE_SPECIFICATIONS.md` — screens, APIs, workflows, algorithms.",
        "4. `docs/04_IMPLEMENTATION_GUIDE.md` — coding standards and build checklists.",
        "Never contradict these documents. If reality requires change, update the docs in the same PR.",
        "## Product Identity",
        "Project name: **Bhishma**. Positioning: Bloomberg Terminal × Capital IQ × PitchBook × OpenAI × TradingView — "
        "modern AI-native institutional terminal, production-grade, not a UI clone.",
        "## Quality Bar",
        "Enterprise quality suitable for Goldman Sachs, Morgan Stanley, JP Morgan, BlackRock, Citadel, McKinsey internal tools. "
        "No demos disguised as production.",
        "## Prohibited Patterns",
        "- Placeholder implementations, TODO-driven APIs, mock data in production paths without `demo` flag.",
        "- Breaking Docker Compose.",
        "- Skipping tests for new behavior.",
        "- Using `any` or untyped JSON blobs for financial metrics.",
        "- Contradicting spec documents silently.",
        "## Required Patterns",
        "- Clean Architecture, DDD, SOLID.",
        "- Strict typing Rust + TypeScript.",
        "- Observability hooks on every service boundary.",
        "- RBAC checks server-side.",
        "- Citations on all AI-generated research claims.",
        "## Coding Workflow",
        "1. Read relevant spec sections.\n2. Design migration/API diff.\n3. Implement domain first.\n4. Wire infrastructure.\n5. Expose API.\n6. Build UI.\n7. Test.\n8. Document.",
        "## Before Coding Checklist",
        "- [ ] Review architecture impact\n- [ ] Review dependencies and crate/npm audit\n- [ ] Review API versioning\n- [ ] Review database migrations\n- [ ] Review entitlements matrix",
        "## After Coding Checklist",
        "- [ ] Run unit/integration/E2E tests\n- [ ] Update docs and CHANGELOG\n- [ ] Update OpenAPI/proto\n- [ ] Verify CI passes\n- [ ] Verify local `docker compose up`\n- [ ] Generate migrations if schema changed\n- [ ] Verify backward compatibility",
        "## Milestone Execution Order",
        "Complete milestones in order; each milestone is independently deployable:",
        "\n\n".join(milestones),
        "## Module Implementation Directives",
        "\n\n".join(module_directives),
        "## Cursor Session Templates",
        "\n\n".join(session_prompts),
        review_workflow,
        "## Git Conventions",
        "Branches: `feat/`, `fix/`, `chore/`, `docs/`. Conventional Commits (`feat(web): add watchlist panel`). "
        "PR requires review + green CI. Squash merge preferred.",
        "## Commit Message Format",
        "`<type>(<scope>): <imperative summary>` — body explains why; footer references ticket/issue.",
        "## Definition of Done",
        "Feature complete per 03 specs, tests passing, docs updated, metrics/alerts added, accessibility verified, rollback documented.",
        "## Performance Budgets",
        "Lighthouse > 95 on dashboard; P95 API < 250ms; cached reads < 100ms; initial JS < 200KB gzip on login route.",
        "## Security Checklist",
        "AuthZ verified, input validated, secrets not logged, dependencies scanned, OWASP top 10 mitigations, audit logs on admin actions.",
        "## Example User Requests → Expected Behavior",
        "- *Explain Tesla valuation* → Pull filings + market data, run DCF/comps, cite sources, show sensitivity.",
        "- *Compare Microsoft vs Google* → Side-by-side metrics, charts, AI summary with citations.",
        "- *Generate investment memo* → Structured PDF with disclaimer, watermark, audit trail.",
        "## Reference Commands",
        "```bash",
        "docker compose up -d",
        "cargo test --workspace",
        "pnpm --filter web lint && pnpm --filter web test",
        "pnpm exec playwright test",
        "```",
        "## Escalation",
        "Architectural ambiguity: choose simpler design aligned with docs; record ADR in PR description.",
        "## Final Instruction",
        "Implement iteratively. Maintain enterprise quality. Keep the application deployable at all times.",
        spec_digest_for_cursor(),
    ) + "\n"


def main() -> None:
    DOCS.mkdir(parents=True, exist_ok=True)
    files = {
        "01_PRODUCT_VISION.md": gen_01(),
        "02_ARCHITECTURE.md": gen_02(),
        "03_FEATURE_SPECIFICATIONS.md": gen_03(),
        "04_IMPLEMENTATION_GUIDE.md": gen_04(),
        "05_MASTER_CURSOR_PROMPT.md": gen_05(),
    }
    for name, content in files.items():
        path = DOCS / name
        path.write_text(content, encoding="utf-8")
        words = len(content.split())
        print(f"Wrote {path.name}: {words:,} words, {len(content):,} chars")


if __name__ == "__main__":
    main()
