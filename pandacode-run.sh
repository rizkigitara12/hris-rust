#!/usr/bin/env bash
# Menjalankan HRIS Axiopro 2.0 (Axum + Askama + HTMX).
# pandacode-preview: http://127.0.0.1:8080
set -euo pipefail
cd "$(dirname "$0")"

# Toolchain lokal (rustup GNU + w64devkit) bila belum ada di PATH.
export PATH="$HOME/.cargo/bin:$HOME/w64devkit/w64devkit/bin:$PATH"

export PORT="${PORT:-8080}"
export HRIS_DATABASE_URL="${HRIS_DATABASE_URL:-sqlite://data/hris.db}"

exec cargo run -p hris-web
