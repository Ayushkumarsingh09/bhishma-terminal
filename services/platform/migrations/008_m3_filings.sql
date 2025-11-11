-- M3 filings metadata (BH-E040). Demo seed rows; EDGAR ingest fills more.

CREATE TABLE IF NOT EXISTS filings (
    id UUID PRIMARY KEY,
    instrument_id UUID REFERENCES companies(id),
    cik TEXT NOT NULL,
    accession_number TEXT NOT NULL,
    form_type TEXT NOT NULL,
    filing_date DATE NOT NULL,
    primary_document TEXT,
    object_key TEXT,
    source TEXT NOT NULL DEFAULT 'edgar',
    data_plane TEXT NOT NULL DEFAULT 'demo',
    title TEXT NOT NULL DEFAULT '',
    raw_meta JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (cik, accession_number)
);

CREATE INDEX IF NOT EXISTS idx_filings_instrument ON filings (instrument_id, filing_date DESC);
CREATE INDEX IF NOT EXISTS idx_filings_form ON filings (form_type, filing_date DESC);

INSERT INTO filings (
  id, instrument_id, cik, accession_number, form_type, filing_date,
  primary_document, object_key, source, data_plane, title, raw_meta
) VALUES
(
  '01900000-0000-7000-8000-000000000401',
  '01900000-0000-7000-8000-000000000101',
  '0000320193',
  '0000320193-24-000123',
  '10-K',
  '2024-11-01',
  'aapl-20240928.htm',
  'filings/demo/0000320193/0000320193-24-000123.json',
  'demo_seed',
  'demo',
  'Apple Inc. Form 10-K (demo metadata)',
  '{"note":"curated demo filing stub — not a SEC download"}'::jsonb
),
(
  '01900000-0000-7000-8000-000000000402',
  '01900000-0000-7000-8000-000000000101',
  '0000320193',
  '0000320193-25-000010',
  '10-Q',
  '2025-02-01',
  'aapl-20241228.htm',
  'filings/demo/0000320193/0000320193-25-000010.json',
  'demo_seed',
  'demo',
  'Apple Inc. Form 10-Q (demo metadata)',
  '{"note":"curated demo filing stub"}'::jsonb
),
(
  '01900000-0000-7000-8000-000000000403',
  '01900000-0000-7000-8000-000000000102',
  '0000789019',
  '0000789019-24-000056',
  '10-K',
  '2024-08-01',
  'msft-10k.htm',
  'filings/demo/0000789019/0000789019-24-000056.json',
  'demo_seed',
  'demo',
  'Microsoft Corporation Form 10-K (demo metadata)',
  '{"note":"curated demo filing stub"}'::jsonb
),
(
  '01900000-0000-7000-8000-000000000404',
  '01900000-0000-7000-8000-000000000105',
  '0001045810',
  '0001045810-25-000012',
  '8-K',
  '2025-01-15',
  'nvda-8k.htm',
  'filings/demo/0001045810/0001045810-25-000012.json',
  'demo_seed',
  'demo',
  'NVIDIA Corporation Form 8-K (demo metadata)',
  '{"note":"curated demo filing stub"}'::jsonb
)
ON CONFLICT (cik, accession_number) DO NOTHING;
