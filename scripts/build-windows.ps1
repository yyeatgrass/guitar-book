$ErrorActionPreference = "Stop"

Set-Location (Join-Path $PSScriptRoot "..")
npm ci
npm run sanity
npm run tauri build

Write-Host "Built Windows installers under src-tauri/target/release/bundle/"
