-- M7 admin (API keys) + report jobs + admin seed user.

CREATE TABLE IF NOT EXISTS api_keys (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    key_prefix TEXT NOT NULL,
    key_hash TEXT NOT NULL,
    scopes TEXT[] NOT NULL DEFAULT ARRAY['read'],
    last_used_at TIMESTAMPTZ,
    revoked_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_api_keys_org ON api_keys (org_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_api_keys_prefix ON api_keys (key_prefix) WHERE revoked_at IS NULL;

CREATE TABLE IF NOT EXISTS report_jobs (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    report_type TEXT NOT NULL,
    title TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'queued',
    params JSONB NOT NULL DEFAULT '{}'::jsonb,
    object_key TEXT,
    content_type TEXT,
    byte_size BIGINT,
    error TEXT,
    data_plane TEXT NOT NULL DEFAULT 'demo',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_report_jobs_user ON report_jobs (user_id, created_at DESC);

-- Org admin (same password as demo: BhishmaDemo!23)
INSERT INTO users (id, org_id, email, display_name, password_hash)
VALUES (
  '01900000-0000-7000-8000-000000000021',
  '01900000-0000-7000-8000-000000000001',
  'admin@bhishma.local',
  'Demo Admin',
  '$2b$12$P0ZzEnQOVa9XkO5FxGk0B.0xcmING97Efj7ozBX2P8zJvwmAA3s0.'
)
ON CONFLICT DO NOTHING;

INSERT INTO user_roles (user_id, role_id) VALUES
  ('01900000-0000-7000-8000-000000000021', '01900000-0000-7000-8000-000000000010'),
  ('01900000-0000-7000-8000-000000000021', '01900000-0000-7000-8000-000000000011')
ON CONFLICT DO NOTHING;

INSERT INTO feature_flags (id, org_id, key, enabled, description) VALUES
  ('01900000-0000-7000-8000-000000000032', '01900000-0000-7000-8000-000000000001', 'reports_pdf', TRUE, 'PDF company brief reports'),
  ('01900000-0000-7000-8000-000000000033', '01900000-0000-7000-8000-000000000001', 'admin_api_keys', TRUE, 'Org API key management')
ON CONFLICT DO NOTHING;
