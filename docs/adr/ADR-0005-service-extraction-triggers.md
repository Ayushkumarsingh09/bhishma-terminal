# ADR-0005 — Service Extraction Triggers

**Status:** Accepted  
**Date:** 2026-08-01  
**Owners:** Principal Architect, Backend Architect, Performance Engineer

## Decision

Extract a bounded context from the modular monolith into an independently deployable service only when **one or more** hold:

1. **Scale:** Sustained load requires independent HPA beyond monolith capacity.  
2. **Failure isolation:** Blast radius of crashes/deploys is unacceptable.  
3. **Team ownership:** A dedicated squad needs independent release cadence.  
4. **Compliance boundary:** Data residency or MNPI wall requires process isolation.  
5. **Tech fit:** Specialized runtime (e.g., AI Python workers — already per ADR-0003).

Extraction requires: ownership matrix update, OpenAPI/proto versioning plan, and Principal Architect approval.

Kafka / Elasticsearch / ClickHouse introduction similarly requires a written trigger (replay need, search QPS, analytical scan volume).
