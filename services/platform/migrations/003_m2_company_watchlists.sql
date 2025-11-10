-- M2: company profile fields, demo OHLC history, watchlists

ALTER TABLE companies
  ADD COLUMN IF NOT EXISTS summary TEXT NOT NULL DEFAULT '',
  ADD COLUMN IF NOT EXISTS country TEXT NOT NULL DEFAULT 'US',
  ADD COLUMN IF NOT EXISTS employees INT,
  ADD COLUMN IF NOT EXISTS website TEXT NOT NULL DEFAULT '';

UPDATE companies SET summary = CASE ticker
  WHEN 'AAPL' THEN 'Designs, manufactures, and markets smartphones, personal computers, tablets, wearables, and accessories worldwide. DEMO seed summary — not a live filing extract.'
  WHEN 'MSFT' THEN 'Develops and supports software, services, devices, and solutions. Cloud and productivity franchise. DEMO seed summary.'
  WHEN 'GOOGL' THEN 'Organizes information and operates advertising, cloud, and consumer platforms. DEMO seed summary.'
  WHEN 'AMZN' THEN 'E-commerce, cloud computing (AWS), digital streaming, and AI services. DEMO seed summary.'
  WHEN 'NVDA' THEN 'Designs GPUs and accelerated computing platforms for gaming, data centers, and AI. DEMO seed summary.'
  WHEN 'JPM' THEN 'Global financial services firm offering investment banking, asset management, and consumer banking. DEMO seed summary.'
  WHEN 'XOM' THEN 'Integrated energy company exploring for and producing oil and natural gas. DEMO seed summary.'
  WHEN 'UNH' THEN 'Diversified healthcare company providing benefits and care delivery services. DEMO seed summary.'
  ELSE COALESCE(NULLIF(summary, ''), name || ' — DEMO company profile seed.')
END
WHERE summary = '' OR summary IS NULL;

UPDATE companies SET website = CASE ticker
  WHEN 'AAPL' THEN 'https://www.apple.com'
  WHEN 'MSFT' THEN 'https://www.microsoft.com'
  WHEN 'GOOGL' THEN 'https://abc.xyz'
  WHEN 'AMZN' THEN 'https://www.amazon.com'
  WHEN 'NVDA' THEN 'https://www.nvidia.com'
  WHEN 'JPM' THEN 'https://www.jpmorganchase.com'
  WHEN 'XOM' THEN 'https://corporate.exxonmobil.com'
  WHEN 'UNH' THEN 'https://www.unitedhealthgroup.com'
  ELSE website
END;

CREATE TABLE IF NOT EXISTS demo_ohlc_daily (
    instrument_id UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    trade_date DATE NOT NULL,
    open NUMERIC(18, 6) NOT NULL,
    high NUMERIC(18, 6) NOT NULL,
    low NUMERIC(18, 6) NOT NULL,
    close NUMERIC(18, 6) NOT NULL,
    volume BIGINT NOT NULL DEFAULT 0,
    PRIMARY KEY (instrument_id, trade_date)
);

CREATE INDEX IF NOT EXISTS idx_demo_ohlc_instrument_date
  ON demo_ohlc_daily (instrument_id, trade_date DESC);

-- Generate ~180 trading days of DEMO OHLC from current last_price (deterministic).
INSERT INTO demo_ohlc_daily (instrument_id, trade_date, open, high, low, close, volume)
SELECT
  q.instrument_id,
  d::date AS trade_date,
  ROUND((q.last_price * (1 + ((gs % 17) - 8) * 0.0025))::numeric, 6) AS open,
  ROUND((q.last_price * (1 + ((gs % 17) - 8) * 0.0025 + 0.008))::numeric, 6) AS high,
  ROUND((q.last_price * (1 + ((gs % 17) - 8) * 0.0025 - 0.008))::numeric, 6) AS low,
  ROUND((q.last_price * (1 + ((gs % 13) - 6) * 0.003))::numeric, 6) AS close,
  q.volume + (gs * 1000) AS volume
FROM demo_quotes q
CROSS JOIN LATERAL generate_series(
  CURRENT_DATE - INTERVAL '260 days',
  CURRENT_DATE - INTERVAL '1 day',
  INTERVAL '1 day'
) WITH ORDINALITY AS g(d, gs)
WHERE EXTRACT(ISODOW FROM d) < 6
ON CONFLICT DO NOTHING;

CREATE TABLE IF NOT EXISTS watchlists (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (user_id, name)
);

CREATE TABLE IF NOT EXISTS watchlist_items (
    watchlist_id UUID NOT NULL REFERENCES watchlists(id) ON DELETE CASCADE,
    instrument_id UUID NOT NULL REFERENCES companies(id) ON DELETE CASCADE,
    sort_order INT NOT NULL DEFAULT 0,
    added_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (watchlist_id, instrument_id)
);

CREATE INDEX IF NOT EXISTS idx_watchlists_user ON watchlists(user_id);
