# Contributing

Thanks for interest in Bhishma Terminal.

## Local setup

1. Start Postgres via `docker compose` or WSL scripts.
2. Run platform + gateway (`scripts/wsl-start-binaries.sh`).
3. Run `pnpm dev:web`.

## Guidelines

- Keep money values as decimal **strings** at API boundaries.
- Never invent LIVE vendor data when entitlements are missing.
- Prefer focused PRs with smoke coverage for touched milestones.

## Authorship

Commits should use the contributor’s own GitHub identity. Do not add tool co-author trailers.
