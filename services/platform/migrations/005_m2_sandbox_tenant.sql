-- Sandbox data-plane tenant for delayed/vendor evaluation (docs/07).
-- Login: sandbox@bhishma.local / BhishmaDemo!23 (same hash as demo user)

INSERT INTO organizations (id, name, data_plane)
VALUES ('01900000-0000-7000-8000-000000000002', 'Bhishma Sandbox', 'sandbox')
ON CONFLICT (id) DO NOTHING;

INSERT INTO users (id, org_id, email, display_name, password_hash)
VALUES (
  '01900000-0000-7000-8000-000000000021',
  '01900000-0000-7000-8000-000000000002',
  'sandbox@bhishma.local',
  'Sandbox Analyst',
  '$2b$12$P0ZzEnQOVa9XkO5FxGk0B.0xcmING97Efj7ozBX2P8zJvwmAA3s0.'
)
ON CONFLICT (id) DO NOTHING;

INSERT INTO user_roles (user_id, role_id) VALUES
  ('01900000-0000-7000-8000-000000000021', '01900000-0000-7000-8000-000000000011'),
  ('01900000-0000-7000-8000-000000000021', '01900000-0000-7000-8000-000000000013')
ON CONFLICT (user_id, role_id) DO NOTHING;

INSERT INTO feature_flags (id, org_id, key, enabled, description) VALUES
  ('01900000-0000-7000-8000-000000000032', '01900000-0000-7000-8000-000000000002', 'dashboard_demo_widgets', TRUE, 'Sandbox dashboard widgets'),
  ('01900000-0000-7000-8000-000000000033', '01900000-0000-7000-8000-000000000002', 'live_quotes', FALSE, 'Live vendor quotes gated')
ON CONFLICT (id) DO NOTHING;
