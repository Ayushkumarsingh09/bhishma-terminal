-- Demo tenant seed (data_plane = demo). Password: BhishmaDemo!23
-- bcrypt hash generated for that password.

INSERT INTO organizations (id, name, data_plane)
VALUES ('01900000-0000-7000-8000-000000000001', 'Bhishma Demo', 'demo');

INSERT INTO roles (id, name, description) VALUES
  ('01900000-0000-7000-8000-000000000010', 'Admin', 'Full administrative access'),
  ('01900000-0000-7000-8000-000000000011', 'Analyst', 'Research and analysis'),
  ('01900000-0000-7000-8000-000000000012', 'Viewer', 'Read-only'),
  ('01900000-0000-7000-8000-000000000013', 'DemoUser', 'Demo tenant user');

-- password: BhishmaDemo!23
INSERT INTO users (id, org_id, email, display_name, password_hash)
VALUES (
  '01900000-0000-7000-8000-000000000020',
  '01900000-0000-7000-8000-000000000001',
  'demo@bhishma.local',
  'Demo Analyst',
  '$2b$12$P0ZzEnQOVa9XkO5FxGk0B.0xcmING97Efj7ozBX2P8zJvwmAA3s0.'
);

INSERT INTO user_roles (user_id, role_id) VALUES
  ('01900000-0000-7000-8000-000000000020', '01900000-0000-7000-8000-000000000011'),
  ('01900000-0000-7000-8000-000000000020', '01900000-0000-7000-8000-000000000013');

INSERT INTO feature_flags (id, org_id, key, enabled, description) VALUES
  ('01900000-0000-7000-8000-000000000030', '01900000-0000-7000-8000-000000000001', 'dashboard_demo_widgets', TRUE, 'Demo dashboard widgets'),
  ('01900000-0000-7000-8000-000000000031', '01900000-0000-7000-8000-000000000001', 'live_quotes', FALSE, 'Live vendor quotes (M2)');

INSERT INTO companies (id, ticker, exchange_mic, name, sector, industry, cik) VALUES
  ('01900000-0000-7000-8000-000000000101', 'AAPL', 'XNAS', 'Apple Inc.', 'Technology', 'Consumer Electronics', '0000320193'),
  ('01900000-0000-7000-8000-000000000102', 'MSFT', 'XNAS', 'Microsoft Corporation', 'Technology', 'Software', '0000789019'),
  ('01900000-0000-7000-8000-000000000103', 'GOOGL', 'XNAS', 'Alphabet Inc.', 'Technology', 'Internet Content', '0001652044'),
  ('01900000-0000-7000-8000-000000000104', 'AMZN', 'XNAS', 'Amazon.com Inc.', 'Consumer Cyclical', 'Internet Retail', '0001018724'),
  ('01900000-0000-7000-8000-000000000105', 'NVDA', 'XNAS', 'NVIDIA Corporation', 'Technology', 'Semiconductors', '0001045810'),
  ('01900000-0000-7000-8000-000000000106', 'JPM', 'XNYS', 'JPMorgan Chase & Co.', 'Financial Services', 'Banks', '0000019617'),
  ('01900000-0000-7000-8000-000000000107', 'XOM', 'XNYS', 'Exxon Mobil Corporation', 'Energy', 'Oil & Gas', '0000034088'),
  ('01900000-0000-7000-8000-000000000108', 'UNH', 'XNYS', 'UnitedHealth Group Inc.', 'Healthcare', 'Healthcare Plans', '0000731766');

INSERT INTO demo_quotes (instrument_id, last_price, change_pct, volume) VALUES
  ('01900000-0000-7000-8000-000000000101', 198.450000, 0.82, 48200120),
  ('01900000-0000-7000-8000-000000000102', 425.120000, -0.35, 22100440),
  ('01900000-0000-7000-8000-000000000103', 178.900000, 1.15, 31002210),
  ('01900000-0000-7000-8000-000000000104', 186.300000, 0.44, 40112200),
  ('01900000-0000-7000-8000-000000000105', 118.750000, 2.10, 290441100),
  ('01900000-0000-7000-8000-000000000106', 210.220000, -0.12, 9800440),
  ('01900000-0000-7000-8000-000000000107', 112.400000, 0.55, 15002200),
  ('01900000-0000-7000-8000-000000000108', 520.100000, -0.88, 4200110);
