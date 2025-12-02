# Bhishma Documentation Index

**Program phase:** M0 complete → **M1 ready**  
**Operating model:** [`00_ENGINEERING_OPERATING_MODEL.md`](./00_ENGINEERING_OPERATING_MODEL.md)

## Read order (new engineers & agents)

| Order | Document | Purpose |
|------:|----------|---------|
| 1 | [00_ENGINEERING_OPERATING_MODEL.md](./00_ENGINEERING_OPERATING_MODEL.md) | Authority, agents, gates, DoD |
| 2 | [adr/](./adr/) | Binding architectural decisions |
| 3 | [06_MODULE_SERVICE_OWNERSHIP.md](./06_MODULE_SERVICE_OWNERSHIP.md) | Deployables & API ownership |
| 4 | [07_DATA_PLANES_AND_SOURCES.md](./07_DATA_PLANES_AND_SOURCES.md) | demo / sandbox / live |
| 5 | [01_PRODUCT_VISION.md](./01_PRODUCT_VISION.md) | Vision, matrix, roadmap |
| 6 | [02_ARCHITECTURE.md](./02_ARCHITECTURE.md) | Architecture (**Canonical Overrides** first) |
| 7 | [08_P0_PRODUCT_BACKLOG.md](./08_P0_PRODUCT_BACKLOG.md) | Executable epics |
| 8 | [M1_SPRINT_PLAN.md](./M1_SPRINT_PLAN.md) | Current milestone plan |
| 9 | [04_IMPLEMENTATION_GUIDE.md](./04_IMPLEMENTATION_GUIDE.md) | Coding standards |
| 10 | [03_FEATURE_SPECIFICATIONS.md](./03_FEATURE_SPECIFICATIONS.md) | Feature bible (deepen per milestone) |
| 11 | [05_MASTER_CURSOR_PROMPT.md](./05_MASTER_CURSOR_PROMPT.md) | Agent implementation prompt |
| — | [ARCHITECTURE_REVIEW.md](./ARCHITECTURE_REVIEW.md) | Pre-M0 review + P0 resolution log |
| — | [M0_EXIT_CRITERIA.md](./M0_EXIT_CRITERIA.md) | M0 sign-off |
| — | [CHANGELOG.md](./CHANGELOG.md) | Doc changelog |

## ADRs

| ADR | Title |
|-----|-------|
| [0001](./adr/ADR-0001-modular-monolith-m1-m3.md) | Modular monolith M1–M3 |
| [0002](./adr/ADR-0002-auth-trust-boundary.md) | Auth trust boundary |
| [0003](./adr/ADR-0003-ai-runtime.md) | AI runtime boundary |
| [0004](./adr/ADR-0004-object-storage.md) | Object storage |
| [0005](./adr/ADR-0005-service-extraction-triggers.md) | Service extraction triggers |

## Rule

Documentation is the single source of truth. Implementation that contradicts higher-precedence docs is incomplete.
