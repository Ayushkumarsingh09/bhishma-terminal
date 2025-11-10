-- Dual listing for symbology ambiguity tests (BH-E030).
INSERT INTO companies (id, ticker, exchange_mic, name, sector, industry, cik) VALUES
  ('01900000-0000-7000-8000-000000000201', 'SHOP', 'XNAS', 'Shopify Inc.', 'Technology', 'Software', '0001594805'),
  ('01900000-0000-7000-8000-000000000202', 'SHOP', 'XTSE', 'Shopify Inc.', 'Technology', 'Software', '0001594805')
ON CONFLICT (ticker, exchange_mic) DO NOTHING;

INSERT INTO demo_quotes (instrument_id, last_price, change_pct, volume) VALUES
  ('01900000-0000-7000-8000-000000000201', 78.250000, 0.65, 8200440)
ON CONFLICT (instrument_id) DO NOTHING;
