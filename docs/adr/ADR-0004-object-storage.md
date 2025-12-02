# ADR-0004 — Object Storage

**Status:** Accepted  
**Date:** 2026-08-01  
**Owners:** Database Architect, DevOps, Backend Architect  
**Resolves:** Architecture Review missing object storage / R-12

## Decision

Introduce **S3-compatible object storage** from M1 (MinIO in Compose):

- Filings, exports, transcripts, and large artifacts are **never** stored as PG bytea.  
- PG stores metadata + object keys + checksums + `org_id`.  
- Presigned URLs for download with short TTL; audit on issue.

## Consequences

- Filings/export milestones unblocked  
- Backup strategy must include bucket replication
