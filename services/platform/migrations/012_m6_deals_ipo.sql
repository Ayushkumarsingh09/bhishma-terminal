-- M6 deal database + IPO pipeline (demo seed). Not a live deal wire.

CREATE TABLE IF NOT EXISTS deals (
    id UUID PRIMARY KEY,
    acquirer_name TEXT NOT NULL,
    acquirer_ticker TEXT,
    target_name TEXT NOT NULL,
    target_ticker TEXT,
    status TEXT NOT NULL DEFAULT 'announced',
    announced_date DATE NOT NULL,
    closed_date DATE,
    deal_value TEXT NOT NULL,
    currency TEXT NOT NULL DEFAULT 'USD',
    consideration TEXT NOT NULL DEFAULT 'cash',
    sector TEXT,
    ev_ebitda TEXT,
    ev_revenue TEXT,
    synopsis TEXT NOT NULL DEFAULT '',
    data_plane TEXT NOT NULL DEFAULT 'demo',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_deals_announced ON deals (announced_date DESC);
CREATE INDEX IF NOT EXISTS idx_deals_status ON deals (status);
CREATE INDEX IF NOT EXISTS idx_deals_sector ON deals (sector);

CREATE TABLE IF NOT EXISTS ipo_pipeline (
    id UUID PRIMARY KEY,
    company_name TEXT NOT NULL,
    expected_ticker TEXT,
    status TEXT NOT NULL DEFAULT 'filed',
    sector TEXT,
    exchange TEXT,
    filing_date DATE,
    expected_price_low TEXT,
    expected_price_high TEXT,
    shares_offered TEXT,
    deal_size TEXT,
    lead_underwriters TEXT[] NOT NULL DEFAULT '{}',
    synopsis TEXT NOT NULL DEFAULT '',
    data_plane TEXT NOT NULL DEFAULT 'demo',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ipo_status ON ipo_pipeline (status);
CREATE INDEX IF NOT EXISTS idx_ipo_filing ON ipo_pipeline (filing_date DESC NULLS LAST);

INSERT INTO deals (
  id, acquirer_name, acquirer_ticker, target_name, target_ticker, status,
  announced_date, closed_date, deal_value, currency, consideration, sector,
  ev_ebitda, ev_revenue, synopsis, data_plane
) VALUES
(
  '01900000-0000-7000-8000-000000000801',
  'Microsoft Corporation', 'MSFT', 'Activision Blizzard', 'ATVI', 'closed',
  '2022-01-18', '2023-10-13', '68700000000', 'USD', 'cash', 'Communication Services',
  '22.5', '8.1',
  'Demo precedent: cash acquisition of gaming publisher. Multiples illustrative only.',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000802',
  'Broadcom Inc.', 'AVGO', 'VMware Inc.', 'VMW', 'closed',
  '2022-05-26', '2023-11-22', '61000000000', 'USD', 'cash+stock', 'Information Technology',
  '18.0', '7.4',
  'Demo precedent: infrastructure software take-private style cash+stock mix.',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000803',
  'Amazon.com Inc.', 'AMZN', 'One Medical', 'ONEM', 'closed',
  '2022-07-21', '2023-02-22', '3900000000', 'USD', 'cash', 'Health Care',
  'n/a', '3.2',
  'Demo precedent: strategic vertical integration into primary care clinics.',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000804',
  'Adobe Inc.', 'ADBE', 'Figma Inc.', 'FIGMA', 'terminated',
  '2022-09-15', NULL, '20000000000', 'USD', 'cash', 'Information Technology',
  'n/a', '50.0',
  'Demo precedent: terminated design-tool combination (illustrative only).',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000805',
  'Hypothetical Acquirer Co.', 'HACQ', 'Demo Target Labs', 'DTAR', 'announced',
  '2025-11-01', NULL, '4500000000', 'USD', 'stock', 'Information Technology',
  '14.0', '4.5',
  'Demo announced deal for accretion/dilution sandboxing.',
  'demo'
)
ON CONFLICT (id) DO NOTHING;

INSERT INTO ipo_pipeline (
  id, company_name, expected_ticker, status, sector, exchange, filing_date,
  expected_price_low, expected_price_high, shares_offered, deal_size,
  lead_underwriters, synopsis, data_plane
) VALUES
(
  '01900000-0000-7000-8000-000000000901',
  'Demo Cloud Analytics Inc.', 'DCAI', 'filed', 'Information Technology', 'NASDAQ',
  '2025-10-15', '18', '21', '25000000', '500000000',
  ARRAY['Goldman Sachs','Morgan Stanley'],
  'Demo S-1 pipeline name — analytics SaaS. Not a real registration.',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000902',
  'Northwind BioTherapeutics', 'NWBT', 'roadshow', 'Health Care', 'NYSE',
  '2025-09-01', '14', '16', '40000000', '600000000',
  ARRAY['J.P. Morgan','BofA Securities'],
  'Demo biotech IPO in roadshow — sizes illustrative.',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000903',
  'Harbor Payments Ltd.', 'HRBP', 'priced', 'Financials', 'NYSE',
  '2025-08-10', '22', '22', '30000000', '660000000',
  ARRAY['Citigroup','Barclays'],
  'Demo priced IPO — fintech payments rails.',
  'demo'
),
(
  '01900000-0000-7000-8000-000000000904',
  'Atlas Robotics Corp.', 'ATLR', 'withdrawn', 'Industrials', 'NASDAQ',
  '2025-06-01', '12', '15', '20000000', '270000000',
  ARRAY['Jefferies'],
  'Demo withdrawn IPO — market window closed (illustrative).',
  'demo'
)
ON CONFLICT (id) DO NOTHING;
