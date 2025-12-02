# ADR-0001 — Modular Monolith for M1–M3

**Status:** Accepted  
**Date:** 2026-08-01  
**Owners:** Principal Architect, Backend Architect, DevOps  
**Supersedes:** Premature 18-service deployable interpretation of `02` service catalog for M1–M3

## Context

`02_ARCHITECTURE.md` enumerates many microservices. Standing all of them up before a single institutional journey works violates latency budgets, Compose operability, and Clean Architecture delivery practice. Architecture Review S-01 / R-02.

## Decision

For **M1–M3**, Bhishma deploys a **modular monolith** topology:

- `gateway` (edge)
- `platform` (identity, RBAC, audit, flags)
- `market`
- `fundamentals`
- `apps/web`, `apps/workers`
- PostgreSQL + Redis + MinIO

Kafka, Elasticsearch, ClickHouse, and fine-grained service extraction are **explicitly deferred** until a written capacity or ownership trigger is met (see ADR-0005).

Domain modules remain separated by crates/packages inside deployables (Clean Architecture + DDD).

## Consequences

- Faster correct delivery of M1–M3  
- Clearer transactional consistency  
- Extraction cost later is acceptable and planned  
- Template per-service CRUD in `02` is non-binding for M1–M3
