# Bhishma — Data Planes & Sources

**Document ID:** BHISHMA-DOC-07  
**Version:** 1.0.0  
**Status:** Binding  
**Effective:** 2026-08-01  
**Resolves:** Architecture Review C-03, C-11, SEC-10, R-03, missing vendor/symbology requirements

---

## 1. Three Data Planes (Mandatory)

Every financial number in Bhishma is served on exactly one plane. Mixing planes in a single response is forbidden unless explicitly labeled.

| Plane | Tenant flag | Purpose | Allowed in “live” UI chrome? |
|-------|-------------|---------|------------------------------|
| **`demo`** | `org.data_plane = demo` | Curated seed corpus for local/dev/public demo | Yes, with persistent **DEMO** badge |
| **`sandbox`** | `org.data_plane = sandbox` | Delayed/vendor trial / non-redistributable evaluation | Yes, with **SANDBOX** badge |
| **`live`** | `org.data_plane = live` | Entitled production vendor + public regulatory sources | Yes, only if entitlements pass |

### Rules

1. **Silent fake data in `live` is a defect** (Severity: Critical).  
2. **`demo` seed adapters are first-class production code paths**, not placeholders — they implement the same ports as live adapters.  
3. Test doubles (MSW, in-memory fakes) are allowed **only in automated tests**, never in `live` or unmarked UI.  
4. Exports from `demo`/`sandbox` must watermark the plane name.  
5. AI citations must include `data_plane` and source URI.

---

## 2. Source Strategy (M1–M3)

### 2.1 Public / regulatory (no exchange redistribution issues)

| Domain | Source | Plane | Milestone |
|--------|--------|-------|-----------|
| US filings | SEC EDGAR (fair access) | sandbox/live | M3 |
| Company identity (CIK, tickers) | EDGAR company tickers + internal master | all | M2–M3 |
| Macro (initial) | FRED (API key) where licensed for use case | sandbox/live | M4+ (shell earlier) |

### 2.2 Market data

| Domain | M1–M2 approach | Later |
|--------|----------------|-------|
| Equities quotes | **Adapter port** + `demo` seed OHLC/quotes; `sandbox` delayed feed via chosen vendor | Entitled realtime when contracts exist |
| Corporate actions | Demo table; vendor/corp-actions feed in sandbox/live | M3–M4 |
| Options / FI depth | Out of scope until M8 | Dedicated feeds |

**Vendor decision (binding until replaced by ADR):**

- Implement `MarketDataPort` in `services/market`.  
- Default local Compose: **`demo` provider**.  
- `sandbox` provider: pluggable HTTP vendor (e.g. Polygon, Finnhub, or equivalent) behind env config — **no vendor SDK hardcoding in domain**.  
- `live` provider: same port; requires org entitlements row + secrets in vault/SM.

Redistribution of realtime exchange data to multi-tenant SaaS clients requires legal agreements. Engineering must not enable `live` realtime fan-out without entitlement records.

### 2.3 Private markets / PitchBook parity

**Deferred to M8+.** Positioning text that implies private company databases is aspirational. No fake private deal DB in `live`.

---

## 3. Symbology MVP (M2)

### Identifiers

| ID | Role |
|----|------|
| `instrument_id` (UUID v7) | Internal primary key |
| `ticker` + `exchange_mic` | Display / user input |
| `figi` | Optional when available |
| `isin` / `cusip` | Optional |
| `cik` | US filer link |

### Resolution algorithm (MVP)

1. Exact match on `ticker` + `exchange_mic` if both provided.  
2. Else exact `ticker` among **active** listings; if multiple, return `409 ambiguity` with candidates.  
3. Else CIK / FIGI / ISIN exact.  
4. Else search prefix (PG `ILIKE` M1–M2; ES later).  
5. Delisted: resolvable with `include_delisted=true`; default hidden.

ADR ratios, share class, and dual listings: store as instrument relationships; prices always keyed by `instrument_id`.

---

## 4. Object Storage

**MinIO** (S3 API) in Compose; S3/GCS in cloud.

Buckets (logical):

- `filings` — raw EDGAR payloads  
- `exports` — user-generated PDF/XLSX/PPTX  
- `transcripts` — earnings uploads (M5)  
- `embeddings-artifacts` — optional staging  

All objects tenant-prefixed: `org_id/...`.

---

## 5. AI Data Egress

- Client portfolio/MNPI content must not be sent to third-party model providers without org policy flag.  
- Default: redact identifiers; log tool calls with redaction.  
- Local LLM path supported for air-gapped deployments (M7+ hardening).

---

## 6. Change Control

New vendors or plane semantics require ADR + Security Engineer review.
