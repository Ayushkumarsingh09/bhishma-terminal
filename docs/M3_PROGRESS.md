# M3 Implementation Progress

**Updated:** 2026-08-01  
**Status:** Filings metadata shell + EDGAR ingest stub started

## Delivered

| Item | Status |
|------|--------|
| `filings` table + demo seed metadata | Done |
| `GET /api/v1/filings` (+ ticker/form filters) | Done |
| `GET /api/v1/filings/{id}` | Done |
| `POST /api/v1/admin/filings/ingest` (SEC submissions JSON) | Done |
| Filings terminal UI | Done |
| Statement facts API + company UI | Done |
| Screening MVP (`GET /screen`) | Done |
| DCF Gordon engine + golden tests + API | Done |
| Comps engine + API + UI | Done |
| DCF sensitivity API + UI | Done |
| Statements XLSX export | Done |
| Object store upload on EDGAR ingest (local/MinIO) | Done |

## Notes

- Demo seed filings are hidden on the **live** plane (no silent fake regulatory corpus).
- Ingest writes metadata + logical `object_key`; MinIO raw payload upload is next (ADR-0004).
- Set `BHISHMA_EDGAR_USER_AGENT` for SEC fair-access compliance.
