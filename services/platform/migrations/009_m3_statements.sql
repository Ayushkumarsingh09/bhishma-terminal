-- M3 statement facts shell (BH-E041) — normalized demo rows as decimal strings.

CREATE TABLE IF NOT EXISTS statement_facts (
    id UUID PRIMARY KEY,
    instrument_id UUID NOT NULL REFERENCES companies(id),
    period_end DATE NOT NULL,
    fiscal_year INT NOT NULL,
    fiscal_period TEXT NOT NULL, -- FY, Q1, Q2, Q3, Q4
    statement TEXT NOT NULL, -- income, balance, cashflow
    line_item TEXT NOT NULL,
    value NUMERIC(24, 6) NOT NULL,
    unit TEXT NOT NULL DEFAULT 'USD',
    data_plane TEXT NOT NULL DEFAULT 'demo',
    source TEXT NOT NULL DEFAULT 'demo_seed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (instrument_id, period_end, statement, line_item, source)
);

CREATE INDEX IF NOT EXISTS idx_statement_facts_instrument
  ON statement_facts (instrument_id, statement, period_end DESC);

-- Apple FY demo income lines (values in millions USD as decimal strings via NUMERIC)
INSERT INTO statement_facts (id, instrument_id, period_end, fiscal_year, fiscal_period, statement, line_item, value, data_plane, source) VALUES
('01900000-0000-7000-8000-000000000501', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'income', 'revenue', 391035.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000502', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'income', 'gross_profit', 180683.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000503', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'income', 'operating_income', 123216.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000504', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'income', 'net_income', 93736.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000505', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'balance', 'total_assets', 364980.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000506', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'balance', 'total_liabilities', 308030.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000507', '01900000-0000-7000-8000-000000000101', '2024-09-28', 2024, 'FY', 'cashflow', 'operating_cash_flow', 118254.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000508', '01900000-0000-7000-8000-000000000102', '2024-06-30', 2024, 'FY', 'income', 'revenue', 245122.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000509', '01900000-0000-7000-8000-000000000102', '2024-06-30', 2024, 'FY', 'income', 'net_income', 88136.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000510', '01900000-0000-7000-8000-000000000105', '2025-01-26', 2025, 'FY', 'income', 'revenue', 130497.000000, 'demo', 'demo_seed'),
('01900000-0000-7000-8000-000000000511', '01900000-0000-7000-8000-000000000105', '2025-01-26', 2025, 'FY', 'income', 'net_income', 72767.000000, 'demo', 'demo_seed')
ON CONFLICT (instrument_id, period_end, statement, line_item, source) DO NOTHING;
