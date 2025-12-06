#!/usr/bin/env bash
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
psql "postgres://bhishma:bhishma@127.0.0.1:5432/bhishma" <<'SQL'
DELETE FROM _sqlx_migrations WHERE version = 13;
-- Ensure admin seed can re-apply cleanly
DELETE FROM user_roles WHERE user_id = '01900000-0000-7000-8000-000000000021';
DELETE FROM users WHERE id = '01900000-0000-7000-8000-000000000021';
DELETE FROM feature_flags WHERE id IN (
  '01900000-0000-7000-8000-000000000032',
  '01900000-0000-7000-8000-000000000033'
);
DROP TABLE IF EXISTS report_jobs;
DROP TABLE IF EXISTS api_keys;
SELECT version, success FROM _sqlx_migrations ORDER BY version;
SQL
