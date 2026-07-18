#!/bin/zsh
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

npm ci
npm run sanity
npm run tauri build

echo "Built macOS bundles under src-tauri/target/release/bundle/"
ls -la src-tauri/target/release/bundle/dmg/*.dmg 2>/dev/null || true
ls -la src-tauri/target/release/bundle/macos/*.app 2>/dev/null || true
