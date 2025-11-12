-- Completion pass: daily returns history, transcripts, macro series.

CREATE TABLE IF NOT EXISTS demo_daily_returns (
    instrument_id UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    day DATE NOT NULL,
    ret TEXT NOT NULL,
    PRIMARY KEY (instrument_id, day)
);

CREATE INDEX IF NOT EXISTS idx_demo_returns_day ON demo_daily_returns (day DESC);

CREATE TABLE IF NOT EXISTS earnings_transcripts (
    id UUID PRIMARY KEY,
    instrument_id UUID REFERENCES companies(id),
    ticker TEXT NOT NULL,
    fiscal_period TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL,
    data_plane TEXT NOT NULL DEFAULT 'demo',
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_transcripts_ticker ON earnings_transcripts (ticker, published_at DESC);

CREATE TABLE IF NOT EXISTS macro_series (
    id UUID PRIMARY KEY,
    series_id TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    frequency TEXT NOT NULL DEFAULT 'monthly',
    unit TEXT NOT NULL DEFAULT '',
    latest_value TEXT NOT NULL,
    as_of DATE NOT NULL,
    data_plane TEXT NOT NULL DEFAULT 'demo',
    source TEXT NOT NULL DEFAULT 'demo_seed'
);

CREATE TABLE IF NOT EXISTS macro_observations (
    series_id TEXT NOT NULL REFERENCES macro_series(series_id) ON DELETE CASCADE,
    obs_date DATE NOT NULL,
    value TEXT NOT NULL,
    PRIMARY KEY (series_id, obs_date)
);

-- Seed ~20 synthetic daily returns per mega-cap from change_pct wobble
INSERT INTO demo_daily_returns (instrument_id, day, ret)
SELECT c.id,
       (CURRENT_DATE - (g.i || ' days')::interval)::date,
       to_char((q.change_pct::float8 / 100.0) * 0.2 + sin(g.i::float8 * 0.37) * 0.01, 'FM999990.000000')
FROM companies c
JOIN demo_quotes q ON q.instrument_id = c.id
CROSS JOIN generate_series(1, 20) AS g(i)
WHERE c.ticker IN ('AAPL','MSFT','NVDA','GOOGL','AMZN','JPM')
ON CONFLICT DO NOTHING;

INSERT INTO earnings_transcripts (id, instrument_id, ticker, fiscal_period, title, body, data_plane, published_at) VALUES
(
  '01900000-0000-7000-8000-000000000e01',
  '01900000-0000-7000-8000-000000000101',
  'AAPL', 'FY2025 Q1', 'Apple Inc. earnings call (demo transcript)',
  'Demo transcript: Management highlighted Services growth and installed base monetization. Gross margin commentary referenced supply chain normalization. CFO noted capital return program continuity. Not a real earnings transcript. Key figure: Services mix discussed qualitatively; no audited numbers herein.',
  'demo', NOW() - INTERVAL '30 days'
),
(
  '01900000-0000-7000-8000-000000000e02',
  '01900000-0000-7000-8000-000000000102',
  'MSFT', 'FY2025 Q2', 'Microsoft Corporation earnings call (demo transcript)',
  'Demo transcript: Azure growth and AI attach rates were primary themes. Management discussed Copilot monetization and enterprise demand. CapEx commentary referenced data-center capacity. Not a real earnings transcript.',
  'demo', NOW() - INTERVAL '20 days'
)
ON CONFLICT (id) DO NOTHING;

-- Also index transcripts into research_chunks for RAG
INSERT INTO research_chunks (id, source_type, source_id, ticker, title, body, data_plane, published_at) VALUES
(
  '01900000-0000-7000-8000-000000000e11',
  'transcript',
  '01900000-0000-7000-8000-000000000e01',
  'AAPL',
  'Apple Inc. earnings call (demo transcript)',
  'Demo transcript: Management highlighted Services growth and installed base monetization. Gross margin commentary referenced supply chain normalization.',
  'demo', NOW() - INTERVAL '30 days'
),
(
  '01900000-0000-7000-8000-000000000e12',
  'transcript',
  '01900000-0000-7000-8000-000000000e02',
  'MSFT',
  'Microsoft Corporation earnings call (demo transcript)',
  'Demo transcript: Azure growth and AI attach rates were primary themes. Management discussed Copilot monetization and enterprise demand.',
  'demo', NOW() - INTERVAL '20 days'
)
ON CONFLICT (id) DO NOTHING;

INSERT INTO macro_series (id, series_id, title, frequency, unit, latest_value, as_of, data_plane, source) VALUES
('01900000-0000-7000-8000-000000000f01', 'DGS10', '10-Year Treasury Constant Maturity Rate', 'daily', 'percent', '4.25', CURRENT_DATE - 1, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000f02', 'UNRATE', 'Unemployment Rate', 'monthly', 'percent', '4.10', date_trunc('month', CURRENT_DATE)::date, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000f03', 'CPIAUCSL', 'Consumer Price Index for All Urban Consumers', 'monthly', 'index', '314.20', date_trunc('month', CURRENT_DATE)::date, 'demo', 'demo_seed')
ON CONFLICT (series_id) DO NOTHING;

INSERT INTO macro_observations (series_id, obs_date, value) VALUES
('DGS10', CURRENT_DATE - 5, '4.28'),
('DGS10', CURRENT_DATE - 4, '4.26'),
('DGS10', CURRENT_DATE - 3, '4.24'),
('DGS10', CURRENT_DATE - 2, '4.27'),
('DGS10', CURRENT_DATE - 1, '4.25'),
('UNRATE', (date_trunc('month', CURRENT_DATE) - INTERVAL '2 months')::date, '4.20'),
('UNRATE', (date_trunc('month', CURRENT_DATE) - INTERVAL '1 month')::date, '4.15'),
('UNRATE', date_trunc('month', CURRENT_DATE)::date, '4.10'),
('CPIAUCSL', (date_trunc('month', CURRENT_DATE) - INTERVAL '2 months')::date, '312.80'),
('CPIAUCSL', (date_trunc('month', CURRENT_DATE) - INTERVAL '1 month')::date, '313.50'),
('CPIAUCSL', date_trunc('month', CURRENT_DATE)::date, '314.20')
ON CONFLICT DO NOTHING;
