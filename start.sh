#!/usr/bin/env bash
set -euo pipefail

export BACKEND_PORT="${BACKEND_PORT:-3031}"
export FRONTEND_PORT="${FRONTEND_PORT:-3030}"
export BACKEND_URL="${BACKEND_URL:-http://127.0.0.1:${BACKEND_PORT}}"
export CINEMA_DATA_FILE="${CINEMA_DATA_FILE:-data/cinema_db.json}"

echo "[nocturne] Compiling workspace..."
cargo build --workspace

echo "[nocturne] Starting Backend API on 0.0.0.0:${BACKEND_PORT}..."
cargo run -p cinema_backend &
BACKEND_PID=$!

cleanup() {
  echo ""
  echo "[nocturne] Stopping services..."
  kill "$BACKEND_PID" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

for _ in $(seq 1 30); do
  if curl -fsS "http://127.0.0.1:${BACKEND_PORT}/api/health" >/dev/null 2>&1; then
    break
  fi
  sleep 0.5
done

echo "[nocturne] Starting Frontend SSR on 0.0.0.0:${FRONTEND_PORT} (proxying /api -> ${BACKEND_URL})..."
cargo run -p cinema_frontend

