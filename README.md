<p align="center">
  <img src="docs/assets/bhishma-logo.png" alt="Bhishma logo" width="220"/>
</p>

<h1 align="center">Bhishma Terminal</h1>

<p align="center">
  <strong>Institutional financial intelligence platform</strong><br/>
  Bloomberg-class terminal workflows — modular monolith MVP in Rust + Next.js
</p>

<p align="center">
  <a href="https://ayushkumarsingh09.github.io/bhishma-terminal/"><img src="https://img.shields.io/badge/Live_Site-GitHub_Pages-0A7A3E?style=for-the-badge" alt="Live site"/></a>
  <a href="https://github.com/Ayushkumarsingh09/bhishma-terminal"><img src="https://img.shields.io/badge/GitHub-Repository-181717?style=for-the-badge&logo=github" alt="Repo"/></a>
  <img src="https://img.shields.io/badge/Stack-Rust_%7C_Next.js_%7C_Postgres-1f2937?style=for-the-badge" alt="Stack"/>
  <img src="https://img.shields.io/badge/Data_Plane-Demo%2FSandbox%2FLive-334155?style=for-the-badge" alt="Planes"/>
</p>

> **Live site:** https://ayushkumarsingh09.github.io/bhishma-terminal/  
> Full interactive terminal runs locally (gateway `:8080` + web `:3000`) — demo seed data, not live vendor redistribution.

---

## What it is

Bhishma is a production-shaped **financial terminal MVP**: auth/RBAC, market data, company fundamentals, valuation, portfolio & risk, AI research with citations, M&A/IPO tools, admin/reporting, options/FI, private markets, and macro — delivered as a **modular monolith** with pure calculation crates and IO at the service edge.

| | |
|---|---|
| **Author** | [Ayush Kumar Singh](https://github.com/Ayushkumarsingh09) |
| **Status** | M1–M8 shells + completion pass |
| **License** | MIT |

---

## Architecture overview

```mermaid
flowchart TB
  subgraph Client
    WEB[Next.js Terminal UI]
  end

  subgraph Edge
    GW[bhishma-gateway<br/>JWT / API-key gate · WS proxy]
  end

  subgraph Core["Platform modular monolith"]
    PL[bhishma-platform<br/>Auth · Market · Filings · Portfolio<br/>Research · CorpFin · Admin · Reports]
  end

  subgraph Packages["Pure domain crates"]
    VAL[bhishma-valuation]
    RISK[bhishma-risk]
    CORP[bhishma-corpfin]
    DER[bhishma-derivatives]
    MKT[bhishma-market ports]
  end

  subgraph Data
    PG[(PostgreSQL)]
    OBJ[(Object store<br/>local / MinIO)]
    AI[Optional AI worker]
  end

  WEB -->|REST / SSE / WS| GW --> PL
  PL --> Packages
  PL --> PG
  PL --> OBJ
  PL -.-> AI
```

### Capability map (product modules)

```mermaid
mindmap
  root((Bhishma))
    Platform
      Auth JWT RBAC
      Gateway
      Admin API keys
      Feature flags
    Markets
      Quotes REST/WS
      Symbology
      Options BS/IV
      Fixed Income
      Macro
    Fundamentals
      Companies
      Filings EDGAR
      Statements
      Screener
    Analytics
      DCF Comps
      Portfolio Risk
      Rebalance
      Corp Fin LBO
    Intelligence
      Research RAG
      Citations
      Transcripts
      Verify node
    Enterprise
      Reports PDF/PPTX
      K8s staging
      Audit log
```

### Data-plane model (honesty gates)

```mermaid
flowchart TB
  subgraph Planes
    DEMO[DEMO<br/>curated seed corpus]
    SANDBOX[SANDBOX<br/>delayed / evaluation HTTP]
    LIVE[LIVE<br/>entitled vendor only]
  end
  DEMO --> BADGE[UI plane badge + notices]
  SANDBOX --> BADGE
  LIVE --> BADGE
  LIVE -->|never| FAKE[Silent demo / fake fallback]
```

```mermaid
pie showData
  title Demo corpus composition focus
  "Equities & quotes" : 30
  "Filings & statements" : 20
  "Portfolio & risk" : 15
  "Research / AI" : 15
  "Corp fin / deals" : 10
  "Options / FI / macro" : 10
```

---

## Request flow

```mermaid
sequenceDiagram
  participant U as User
  participant W as Web :3000
  participant G as Gateway :8080
  participant P as Platform :8081
  participant DB as Postgres

  U->>W: Login
  W->>G: POST /api/v1/auth/login
  G->>P: proxy
  P->>DB: verify user + roles
  P-->>W: JWT + data_plane
  U->>W: Open Portfolios / Research / Options
  W->>G: Bearer JWT or bhishma_sk_*
  G->>P: AuthZ + domain handler
  P->>DB: query / engines
  P-->>W: decimal-string JSON / SSE / PDF
```

### Market quote path

```mermaid
flowchart LR
  A[AuthUser.data_plane] --> B{Plane?}
  B -->|demo| C[DemoMarketDataAdapter]
  B -->|sandbox| D[Sandbox adapter<br/>delayed or HTTP]
  B -->|live| E{Entitlement<br/>market.quotes.live?}
  E -->|no| F[Empty + notice]
  E -->|yes + secrets| G[LiveMarketDataAdapter]
  E -->|yes no secrets| F
```

---

## Milestone delivery

| Milestone | Scope |
|-----------|--------|
| **M1** | Auth, gateway, shell, demo dashboard, CI/Compose |
| **M2** | Symbology, quotes, companies, watchlists, news, live gate |
| **M3** | Filings, statements, screen, DCF/comps, exports |
| **M4** | Portfolios, VaR/stress, performance, rebalance |
| **M5** | Research RAG, streaming chat, citations, transcripts, verify |
| **M6** | Deals, IPO, accretion/dilution, LBO schedule, fairness inputs pack |
| **M7** | PDF/PPTX reports, admin, API keys, K8s staging docs |
| **M8** | Options chain, BS/IV, bonds/duration, private markets, macro |

Progress notes: [`docs/M1_PROGRESS.md`](./docs/M1_PROGRESS.md) … [`docs/M8_PROGRESS.md`](./docs/M8_PROGRESS.md) · [`docs/COMPLETION.md`](./docs/COMPLETION.md)

---

## Monorepo layout

```text
Bhishma Terminal/
├── apps/web                 # Next.js institutional UI
├── services/
│   ├── gateway              # Edge JWT/API-key + WS proxy
│   └── platform             # Domain APIs + migrations
├── crates/
│   ├── bhishma-common
│   ├── bhishma-market
│   ├── bhishma-valuation
│   ├── bhishma-risk
│   ├── bhishma-corpfin
│   └── bhishma-derivatives
├── workers/ai               # Optional Python synthesizer (ADR-0003)
├── openapi/                 # OpenAPI 3 stubs
├── deploy/k8s               # Staging manifests
├── site/                    # GitHub Pages live site
└── scripts/                 # WSL smoke & start scripts
```

---

## Quick start

Rust builds reliably in **WSL** on Windows.

### Backend (WSL)

```bash
scripts/wsl-setup-postgres.sh   # once
cd "/mnt/d/Cursor/Finance/Bhishma Terminal"
source "$HOME/.cargo/env"
cargo build -p bhishma-platform -p bhishma-gateway
scripts/wsl-start-binaries.sh
```

### Web (Windows)

```bash
pnpm install
pnpm dev:web
```

Open **http://localhost:3000**

| User | Password | Notes |
|------|----------|--------|
| `demo@bhishma.local` | `BhishmaDemo!23` | DEMO plane |
| `admin@bhishma.local` | `BhishmaDemo!23` | Admin + API keys |
| `sandbox@bhishma.local` | `BhishmaDemo!23` | SANDBOX plane |
| `live@bhishma.local` | `BhishmaDemo!23` | LIVE gated (no silent fakes) |

### Docker Compose (infra)

```bash
docker compose up -d postgres redis minio
```

### Smoke

```bash
bash scripts/wsl-smoke-complete.sh
```

---

## Engine highlights

| Package | Engines |
|---------|---------|
| `bhishma-valuation` | DCF Gordon, comps, sensitivity (decimal strings) |
| `bhishma-risk` | Historical VaR, stress, equal-weight rebalance |
| `bhishma-corpfin` | Accretion/dilution, LBO + schedule, fairness inputs pack |
| `bhishma-derivatives` | Black-Scholes Greeks, implied vol, bond duration |

Money and proprietary rates stay as **decimal strings** at API boundaries (no silent `f64` money JSON).

---

## API surface

- OpenAPI: [`openapi/platform.v1.yaml`](./openapi/platform.v1.yaml)
- Gateway: `http://localhost:8080`
- Platform: `http://localhost:8081`
- Auth: JWT **or** `Authorization: Bearer bhishma_sk_…` (org API keys)

---

## Live links

| Resource | URL |
|----------|-----|
| **Project site** | https://ayushkumarsingh09.github.io/bhishma-terminal/ |
| **Source** | https://github.com/Ayushkumarsingh09/bhishma-terminal |

---

## Design notes

- Logo: metallic **B** + growth bars (finance × technology)
- Terminal UI: dark institutional shell, plane badges, keyboard command palette
- Honesty rules: LIVE never silently serves demo quotes/news/filings/VaR

---

## License

MIT © Ayush Kumar Singh

---

## Documentation map

- [Module overviews](docs/modules/README.md)
- [Diagrams](docs/diagrams/README.md)
- [Local demo](docs/ops/LOCAL_DEMO.md)
- [Smoke matrix](docs/ops/SMOKE_MATRIX.md)
- [Contributing](CONTRIBUTING.md)
- [Security](SECURITY.md)

### Crate layout

| Crate | Role |
|-------|------|
| `bhishma-common` | Shared types / symbology |
| `bhishma-market` | Market ports & adapters |
| `bhishma-valuation` | DCF / comps |
| `bhishma-risk` | VaR / stress |
| `bhishma-corpfin` | Accretion / LBO |
| `bhishma-derivatives` | Options / FI helpers |

### Service layout

| Path | Role |
|------|------|
| `services/platform` | Modular monolith APIs |
| `services/gateway` | Edge auth / proxy |
| `apps/web` | Terminal UI |
| `workers/ai` | Optional research worker |

### Public architecture page

See [docs/ARCHITECTURE_PUBLIC.md](docs/ARCHITECTURE_PUBLIC.md) and the [live architecture page](https://ayushkumarsingh09.github.io/bhishma-terminal/architecture.html).
