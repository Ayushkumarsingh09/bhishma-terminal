# ADR-0002 — Authentication Trust Boundary

**Status:** Accepted  
**Date:** 2026-08-01  
**Owners:** Security Engineer, Backend Architect, Principal Architect  
**Resolves:** Architecture Review C-05, SEC-01, SEC-02

## Context

Docs simultaneously claimed JWT validation “at gateway” and listed every service as depending on gateway for auth, including auth itself.

## Decision

1. **`services/platform`** is the identity authority (OIDC integration, user/org/role stores, JWKS, refresh/revocation, MFA enrollment).  
2. **`services/gateway`** validates access JWTs on external requests and injects identity headers.  
3. **M1–M3:** downstream services **re-validate** the Bearer JWT (shared JWKS cache). Do not trust spoofable headers alone on the open network.  
4. **M7+:** add service mesh or explicit mTLS; then internal calls may use signed identity headers plus mTLS.  
5. **Authorization** (RBAC/entitlements) is enforced in the owning service’s application layer — never only in the UI.  
6. AI/MCP tools must execute with the **end-user’s** scopes.

## Token policy

- Access JWT TTL: **15 minutes**  
- Refresh: rotating refresh tokens; reuse detection revokes family  
- MFA: TOTP required for `live` plane orgs at GA; stub/enroll path in M1

## Consequences

- No circular auth↔gateway domain dependency  
- Clear security review surface  
- Slightly higher validation CPU (acceptable; cache JWKS)
