#!/usr/bin/env bash
# Menjalankan Alfa HRIS (Axum + Askama + HTMX + PostgreSQL).
# pandacode-preview: http://127.0.0.1:8080
set -euo pipefail
cd "$(dirname "$0")"

# Toolchain lokal (rustup GNU + w64devkit) bila belum ada di PATH.
export PATH="$HOME/.cargo/bin:$HOME/w64devkit/w64devkit/bin:$PATH"

export PORT="${PORT:-8080}"
export HRIS_DB_HOST="${HRIS_DB_HOST:-127.0.0.1}"
export HRIS_DB_PORT="${HRIS_DB_PORT:-5432}"
export HRIS_DB_USER="${HRIS_DB_USER:-alrust}"
export HRIS_DB_PASSWORD="${HRIS_DB_PASSWORD:-Albil12#}"
export HRIS_DB_NAME="${HRIS_DB_NAME:-alr46_hris}"

exec cargo run -p hris-web
