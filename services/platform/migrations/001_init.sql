-- Bhishma platform schema (M1)
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE organizations (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    data_plane TEXT NOT NULL CHECK (data_plane IN ('demo', 'sandbox', 'live')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE users (
    id UUID PRIMARY KEY,
    org_id UUID NOT NULL REFERENCES organizations(id),
    email TEXT NOT NULL,
    display_name TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (org_id, email)
);

CREATE INDEX idx_users_org ON users(org_id);
CREATE INDEX idx_users_email ON users(email);

CREATE TABLE roles (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_id UUID NOT NULL REFERENCES roles(id) ON DELETE CASCADE,
    PRIMARY KEY (user_id, role_id)
);

CREATE TABLE feature_flags (
    id UUID PRIMARY KEY,
    org_id UUID REFERENCES organizations(id),
    key TEXT NOT NULL,
    enabled BOOLEAN NOT NULL DEFAULT FALSE,
    description TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (org_id, key)
);

CREATE TABLE audit_logs (
    id UUID PRIMARY KEY,
    org_id UUID,
    user_id UUID,
    action TEXT NOT NULL,
    resource TEXT NOT NULL DEFAULT '',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    ip TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_org_created ON audit_logs(org_id, created_at DESC);

CREATE TABLE companies (
    id UUID PRIMARY KEY,
    ticker TEXT NOT NULL,
    exchange_mic TEXT NOT NULL DEFAULT 'XNAS',
    name TEXT NOT NULL,
    sector TEXT NOT NULL DEFAULT '',
    industry TEXT NOT NULL DEFAULT '',
    cik TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE UNIQUE INDEX idx_companies_ticker_exch ON companies(ticker, exchange_mic);
CREATE INDEX idx_companies_name ON companies (name);

CREATE TABLE demo_quotes (
    instrument_id UUID PRIMARY KEY REFERENCES companies(id),
    last_price NUMERIC(18, 6) NOT NULL,
    change_pct NUMERIC(12, 6) NOT NULL,
    volume BIGINT NOT NULL DEFAULT 0,
    as_of TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
