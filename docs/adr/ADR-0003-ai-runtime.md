# ADR-0003 — AI Runtime Boundary

**Status:** Accepted  
**Date:** 2026-08-01  
**Owners:** AI Engineer, Backend Architect, DevOps, Principal Architect  
**Resolves:** Architecture Review C-14

## Context

Specs require LangGraph-style orchestration while services are Rust-first. Mixing without a boundary creates undeployable ambiguity.

## Decision

1. **M1–M4:** No AI runtime required in critical path.  
2. **M5:** Introduce `workers/ai` (Python) for LangGraph / embedding pipelines, invoked via:

   - gRPC or HTTP from `platform`/`fundamentals` facades, **or**  
   - Kafka/NATS job queue (when messaging is introduced)

3. Rust remains the **system of record** for entitlements, citations metadata persistence, and tool AuthZ checks before/after model tool calls.  
4. Local LLM providers are adapter implementations of the same ports as OpenAI.  
5. Numeric claims in AI output must pass a **verify** step that re-reads system-of-record APIs (Financial Engineer + AI Engineer).

## Consequences

- Polyglot deployable accepted for AI only  
- Clear AuthZ choke point in Rust  
- Compose profile `ai` optional until M5
