-- Live-plane entitlements (docs/07). Without an enabled product row, live orgs get no market quotes.

CREATE TABLE IF NOT EXISTS org_entitlements (
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    product_key TEXT NOT NULL,
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    notes TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (org_id, product_key)
);

-- Live tenant for gate testing (no market entitlement by default).
INSERT INTO organizations (id, name, data_plane)
VALUES ('01900000-0000-7000-8000-000000000003', 'Bhishma Live (gated)', 'live')
ON CONFLICT (id) DO NOTHING;

INSERT INTO users (id, org_id, email, display_name, password_hash)
VALUES (
  '01900000-0000-7000-8000-000000000022',
  '01900000-0000-7000-8000-000000000003',
  'live@bhishma.local',
  'Live Analyst',
  '$2b$12$P0ZzEnQOVa9XkO5FxGk0B.0xcmING97Efj7ozBX2P8zJvwmAA3s0.'
)
ON CONFLICT (id) DO NOTHING;

INSERT INTO user_roles (user_id, role_id) VALUES
  ('01900000-0000-7000-8000-000000000022', '01900000-0000-7000-8000-000000000011'),
  ('01900000-0000-7000-8000-000000000022', '01900000-0000-7000-8000-000000000013')
ON CONFLICT (user_id, role_id) DO NOTHING;

-- Explicit deny row documents the product key; enabled=false means no live quotes.
INSERT INTO org_entitlements (org_id, product_key, enabled, notes) VALUES
  ('01900000-0000-7000-8000-000000000003', 'market.quotes.live', FALSE,
   'Enable only with vendor contract + BHISHMA_LIVE_MARKET_* secrets')
ON CONFLICT (org_id, product_key) DO NOTHING;
