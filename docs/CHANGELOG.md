# Documentation Changelog

## 2026-08-01 — Completion pass (backlog close-out)

### Added

- Portfolio performance + equal-weight rebalance; demo daily returns
- Transcripts + claim verify; LBO schedule; fairness inputs pack
- PPTX reports; API-key Bearer auth at gateway/platform
- Implied vol; macro series UI/API
- `docs/COMPLETION.md`, `scripts/wsl-smoke-complete.sh`

## 2026-08-01 — M8 options / FI / private markets shell

### Added

- `bhishma-derivatives` Black-Scholes + bond duration
- Demo options chain, bonds, private companies/deals APIs + UI
- Live empty-list gates; `scripts/wsl-smoke-m8.sh`
- Progress: `docs/M8_PROGRESS.md`

## 2026-08-01 — M7 reports / admin / staging

### Added

- PDF company brief report jobs + download
- Admin: users, roles, flag patch, API keys; `admin@bhishma.local`
- `deploy/k8s/*`, `docs/STAGING_DEPLOY.md`, `scripts/wsl-smoke-m7.sh`
- Progress: `docs/M7_PROGRESS.md`

## 2026-08-01 — M6 M&A / IPO / corpfin shell

### Added

- `bhishma-corpfin` accretion/dilution + simplified LBO
- Deal precedents + IPO pipeline seed APIs/UI
- `/terminal/deals`, `/ipo`, `/corpfin`; OpenAPI; `scripts/wsl-smoke-m6.sh`
- Progress: `docs/M6_PROGRESS.md`

## 2026-08-01 — M5 research assistant shell

### Added

- Research RAG corpus + chat sessions/messages with citations
- SSE streaming chat; gateway stream proxy
- Optional `workers/ai` synthesizer (ADR-0003)
- `/terminal/research` UI, OpenAPI stubs, `scripts/wsl-smoke-m5.sh`
- Progress: `docs/M5_PROGRESS.md`

## 2026-08-01 — M4 portfolio & risk shell

### Added

- `bhishma-risk` historical VaR + stress engines
- Portfolio CRUD/holdings APIs + demo seed book
- `/terminal/portfolios` UI, OpenAPI stubs, `scripts/wsl-smoke-m4.sh`
- Progress: `docs/M4_PROGRESS.md`

## 2026-08-01 — M1 runnable (WSL path)

### Added / fixed

- WSL Postgres setup + binary start scripts (`scripts/wsl-*.sh`)
- Platform compile fixes (`chrono` dep, integration `market_data`)
- Live smoke: login, dashboard, market quotes via gateway
- Agent deliverables: Prometheus metrics, audit API, command palette, `bhishma-market` port

### Verified

- Rust unit + ignored integration tests pass in WSL
- Web tests + production build pass
- API smoke against running platform/gateway

## 2026-08-01 — M1 Scaffolding (code)

### Added

- Cargo workspace: `crates/bhishma-common`, `services/platform`, `services/gateway`
- Next.js app: `apps/web` (login, terminal shell, demo dashboard, search)
- Docker Compose + Dockerfiles under `deploy/docker/`
- OpenAPI: `openapi/platform.v1.yaml`
- CI: `.github/workflows/ci.yml`
- RBAC matrix: `docs/RBAC_MATRIX_V0.md`
- Progress: `docs/M1_PROGRESS.md`

### Verified

- Web unit tests + production build pass on host
- Rust compile blocked on missing Windows linker; Compose blocked on Docker Hub pull timeouts (see M1_PROGRESS)

## 2026-08-01 — M0 Spec Hardening

### Added

- `00_ENGINEERING_OPERATING_MODEL.md` — binding operating model & agent hierarchy  
- `06_MODULE_SERVICE_OWNERSHIP.md` — module/service/route ownership  
- `07_DATA_PLANES_AND_SOURCES.md` — demo/sandbox/live + symbology MVP  
- `08_P0_PRODUCT_BACKLOG.md` — executable epics  
- `M0_EXIT_CRITERIA.md` — M0 sign-off (PASS)  
- `M1_SPRINT_PLAN.md` — M1 execution plan  
- `adr/ADR-0001` … `ADR-0005`  
- `docs/README.md` — index  

### Changed

- `01_PRODUCT_VISION.md` → v1.1 — feature matrix, roadmap, version mapping, private markets deferral  
- `02_ARCHITECTURE.md` → v1.1 — Canonical Overrides; gateway/auth/Compose corrected  
- `05_MASTER_CURSOR_PROMPT.md` → v1.1 — precedence order; M1–M3 aligned  
- `ARCHITECTURE_REVIEW.md` → v1.1 — P0 resolution log  

### Notes

- No application feature code in this change set (Principal Architect / M0 rules).  
- Template sections in `02`/`03` remain non-binding where they conflict with ADRs/`06`.

## 2026-08-01

- Published public repository and Pages site
- Added diagram pack, module docs, and operator quickstarts

### Docs hardening

- Expanded module and ops docs
- Added public architecture/planes Pages
- Kept internal instruction markdown out of the published tree
