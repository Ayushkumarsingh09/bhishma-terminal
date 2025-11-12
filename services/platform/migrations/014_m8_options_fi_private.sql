-- M8 depth shell: demo options chain, bonds, private markets stubs.
-- Not live vendor options/FI/private data. Live plane returns empty lists.

CREATE TABLE IF NOT EXISTS demo_options (
    id UUID PRIMARY KEY,
    underlying TEXT NOT NULL,
    expiry DATE NOT NULL,
    strike TEXT NOT NULL,
    option_type TEXT NOT NULL CHECK (option_type IN ('call', 'put')),
    bid TEXT,
    ask TEXT,
    last TEXT,
    iv TEXT,
    open_interest BIGINT NOT NULL DEFAULT 0,
    volume BIGINT NOT NULL DEFAULT 0,
    data_plane TEXT NOT NULL DEFAULT 'demo',
    as_of TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_demo_options_under ON demo_options (underlying, expiry, strike);

CREATE TABLE IF NOT EXISTS demo_bonds (
    id UUID PRIMARY KEY,
    isin TEXT NOT NULL UNIQUE,
    issuer TEXT NOT NULL,
    ticker TEXT,
    coupon_rate TEXT NOT NULL,
    maturity DATE NOT NULL,
    frequency INT NOT NULL DEFAULT 2,
    yield_rate TEXT NOT NULL,
    price TEXT NOT NULL,
    rating TEXT,
    currency TEXT NOT NULL DEFAULT 'USD',
    sector TEXT,
    data_plane TEXT NOT NULL DEFAULT 'demo',
    as_of TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_demo_bonds_maturity ON demo_bonds (maturity);

CREATE TABLE IF NOT EXISTS private_companies (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    sector TEXT,
    country TEXT NOT NULL DEFAULT 'US',
    stage TEXT,
    last_valuation TEXT,
    currency TEXT NOT NULL DEFAULT 'USD',
    description TEXT NOT NULL DEFAULT '',
    data_plane TEXT NOT NULL DEFAULT 'demo',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS private_deals (
    id UUID PRIMARY KEY,
    company_id UUID REFERENCES private_companies(id) ON DELETE SET NULL,
    company_name TEXT NOT NULL,
    deal_type TEXT NOT NULL,
    announced_date DATE,
    amount TEXT,
    currency TEXT NOT NULL DEFAULT 'USD',
    investors TEXT[] NOT NULL DEFAULT '{}',
    synopsis TEXT NOT NULL DEFAULT '',
    data_plane TEXT NOT NULL DEFAULT 'demo',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_private_deals_date ON private_deals (announced_date DESC NULLS LAST);

-- AAPL demo chain (synthetic IV/prices)
INSERT INTO demo_options (id, underlying, expiry, strike, option_type, bid, ask, last, iv, open_interest, volume) VALUES
('01900000-0000-7000-8000-000000000a01', 'AAPL', '2026-09-18', '190', 'call', '12.10', '12.40', '12.25', '0.22', 12040, 880),
('01900000-0000-7000-8000-000000000a02', 'AAPL', '2026-09-18', '200', 'call', '7.20', '7.45', '7.30', '0.21', 18420, 1420),
('01900000-0000-7000-8000-000000000a03', 'AAPL', '2026-09-18', '210', 'call', '3.80', '4.00', '3.90', '0.20', 22100, 2105),
('01900000-0000-7000-8000-000000000a04', 'AAPL', '2026-09-18', '190', 'put', '3.10', '3.30', '3.20', '0.23', 9800, 640),
('01900000-0000-7000-8000-000000000a05', 'AAPL', '2026-09-18', '200', 'put', '6.40', '6.70', '6.55', '0.22', 15600, 990),
('01900000-0000-7000-8000-000000000a06', 'AAPL', '2026-09-18', '210', 'put', '11.20', '11.55', '11.35', '0.21', 11200, 720),
('01900000-0000-7000-8000-000000000a07', 'MSFT', '2026-09-18', '420', 'call', '18.50', '19.10', '18.80', '0.24', 5400, 410),
('01900000-0000-7000-8000-000000000a08', 'MSFT', '2026-09-18', '430', 'call', '13.20', '13.70', '13.40', '0.23', 6200, 380),
('01900000-0000-7000-8000-000000000a09', 'MSFT', '2026-09-18', '420', 'put', '9.10', '9.50', '9.30', '0.25', 4100, 220),
('01900000-0000-7000-8000-000000000a0a', 'NVDA', '2026-10-16', '120', 'call', '8.40', '8.80', '8.60', '0.38', 40200, 8800)
ON CONFLICT (id) DO NOTHING;

INSERT INTO demo_bonds (id, isin, issuer, ticker, coupon_rate, maturity, frequency, yield_rate, price, rating, currency, sector) VALUES
('01900000-0000-7000-8000-000000000b01', 'US0378331005D', 'Apple Inc.', 'AAPL', '0.035', '2028-05-15', 2, '0.038', '98.75', 'AA+', 'USD', 'Technology'),
('01900000-0000-7000-8000-000000000b02', 'US5949181045D', 'Microsoft Corporation', 'MSFT', '0.0325', '2030-02-01', 2, '0.036', '97.40', 'AAA', 'USD', 'Technology'),
('01900000-0000-7000-8000-000000000b03', 'US912828Z294', 'United States Treasury', 'UST', '0.025', '2027-11-15', 2, '0.024', '100.35', 'AA+', 'USD', 'Government'),
('01900000-0000-7000-8000-000000000b04', 'US46625H1005D', 'JPMorgan Chase & Co.', 'JPM', '0.045', '2029-08-15', 2, '0.048', '98.10', 'A-', 'USD', 'Financials'),
('01900000-0000-7000-8000-000000000b05', 'US30231G1022D', 'Exxon Mobil Corporation', 'XOM', '0.041', '2031-03-01', 2, '0.044', '97.85', 'AA-', 'USD', 'Energy')
ON CONFLICT (id) DO NOTHING;

INSERT INTO private_companies (id, name, sector, country, stage, last_valuation, currency, description) VALUES
('01900000-0000-7000-8000-000000000c01', 'Northwind Robotics', 'Industrials', 'US', 'Series C', '1200000000', 'USD', 'Demo private company — warehouse automation. Not a real issuer.'),
('01900000-0000-7000-8000-000000000c02', 'Harbor Health AI', 'Health Care', 'US', 'Series B', '480000000', 'USD', 'Demo private company — clinical workflow AI.'),
('01900000-0000-7000-8000-000000000c03', 'Atlas Ledger', 'Financials', 'UK', 'Series A', '150000000', 'USD', 'Demo private company — B2B payments infrastructure.')
ON CONFLICT (id) DO NOTHING;

INSERT INTO private_deals (id, company_id, company_name, deal_type, announced_date, amount, currency, investors, synopsis) VALUES
('01900000-0000-7000-8000-000000000d01', '01900000-0000-7000-8000-000000000c01', 'Northwind Robotics', 'growth', '2025-06-01', '180000000', 'USD', ARRAY['Demo Capital','Horizon Partners'], 'Demo growth round — illustrative only.'),
('01900000-0000-7000-8000-000000000d02', '01900000-0000-7000-8000-000000000c02', 'Harbor Health AI', 'growth', '2025-09-12', '90000000', 'USD', ARRAY['Clinic Ventures'], 'Demo Series B extension.'),
('01900000-0000-7000-8000-000000000d03', '01900000-0000-7000-8000-000000000c03', 'Atlas Ledger', 'seed', '2024-11-20', '25000000', 'USD', ARRAY['Thames Seed'], 'Demo early-stage financing.')
ON CONFLICT (id) DO NOTHING;
