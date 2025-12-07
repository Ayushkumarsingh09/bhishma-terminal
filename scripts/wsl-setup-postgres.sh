#!/usr/bin/env bash
set -euo pipefail
sudo service postgresql start
sudo -u postgres psql -c "SELECT version();" >/dev/null
if ! sudo -u postgres psql -tc "SELECT 1 FROM pg_roles WHERE rolname='bhishma'" | grep -q 1; then
  sudo -u postgres psql -c "CREATE USER bhishma WITH PASSWORD 'bhishma' SUPERUSER;"
fi
if ! sudo -u postgres psql -tc "SELECT 1 FROM pg_database WHERE datname='bhishma'" | grep -q 1; then
  sudo -u postgres psql -c "CREATE DATABASE bhishma OWNER bhishma;"
fi
# Ensure password auth works from localhost
CONF=$(sudo -u postgres psql -Atc "SHOW config_file")
HBA=$(sudo -u postgres psql -Atc "SHOW hba_file")
if ! sudo grep -q "bhishma" "$HBA" 2>/dev/null; then
  echo "host all bhishma 127.0.0.1/32 scram-sha-256" | sudo tee -a "$HBA" >/dev/null
  echo "host all bhishma ::1/128 scram-sha-256" | sudo tee -a "$HBA" >/dev/null
fi
sudo service postgresql reload || true
echo "Postgres ready: postgres://bhishma:bhishma@127.0.0.1:5432/bhishma"
