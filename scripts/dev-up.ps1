# Start Bhishma local infra + remind how to run apps.
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)

Write-Host "Starting postgres, redis, minio..."
docker compose up -d postgres redis minio

if (-not (Test-Path ".env")) {
  Copy-Item ".env.example" ".env"
  Write-Host "Created .env from .env.example"
}

Write-Host ""
Write-Host "In separate terminals:"
Write-Host "  cargo run -p bhishma-platform"
Write-Host "  `$env:PLATFORM_BASE_URL='http://127.0.0.1:8081'; cargo run -p bhishma-gateway"
Write-Host "  pnpm dev:web"
Write-Host ""
Write-Host "Login: demo@bhishma.local / BhishmaDemo!23"
