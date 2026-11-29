#!/usr/bin/env bash
set -euo pipefail

export BACKEND_PORT="${BACKEND_PORT:-3031}"
export FRONTEND_PORT="${FRONTEND_PORT:-3030}"
export BACKEND_URL="${BACKEND_URL:-http://127.0.0.1:${BACKEND_PORT}}"
export CINEMA_DATA_FILE="${CINEMA_DATA_FILE:-data/cinema_db.json}"
export DISABLE_TUNNEL="${DISABLE_TUNNEL:-0}"

BACKEND_PID=""
FRONTEND_PID=""
TUNNEL_PID=""

cleanup() {
  echo ""
  echo "[nocturne] Stopping services..."
  [ -n "$TUNNEL_PID" ] && kill "$TUNNEL_PID" 2>/dev/null || true
  [ -n "$FRONTEND_PID" ] && kill "$FRONTEND_PID" 2>/dev/null || true
  [ -n "$BACKEND_PID" ] && kill "$BACKEND_PID" 2>/dev/null || true
}
trap cleanup EXIT INT TERM

ensure_cloudflared() {
  if command -v cloudflared >/dev/null 2>&1; then
    command -v cloudflared
    return 0
  fi
  if [ -x /tmp/cloudflared ]; then
    echo "/tmp/cloudflared"
    return 0
  fi
  local arch
  case "$(uname -m)" in
    x86_64|amd64) arch="amd64" ;;
    aarch64|arm64) arch="arm64" ;;
    *) return 1 ;;
  esac
  local url="https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-${arch}"
  echo "[nocturne] Downloading cloudflared (${arch}) into /tmp/cloudflared..." >&2
  if curl -fsSL "$url" -o /tmp/cloudflared; then
    chmod +x /tmp/cloudflared
    echo "/tmp/cloudflared"
    return 0
  fi
  return 1
}

ensure_rust() {
  [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
  export PATH="$HOME/.cargo/bin:/usr/local/cargo/bin:$PATH"

  if ! command -v cc >/dev/null 2>&1 && command -v apt-get >/dev/null 2>&1; then
    echo "[nocturne] Installing build-essential (C toolchain for Rust crates)..."
    if [ "$(id -u)" -eq 0 ]; then
      apt-get update -qq && apt-get install -y -qq build-essential
    elif command -v sudo >/dev/null 2>&1; then
      sudo apt-get update -qq && sudo apt-get install -y -qq build-essential
    fi
  fi

  if ! command -v cargo >/dev/null 2>&1; then
    echo "[nocturne] Installing Rust toolchain via rustup (stable minimal)..."
    curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
    [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
}

ensure_rust

echo "[nocturne] Compiling workspace..."
cargo build --workspace

echo "[nocturne] Stopping any previous instances on ports ${BACKEND_PORT}/${FRONTEND_PORT}..."
pkill -x cinema_backend >/dev/null 2>&1 || true
pkill -x cinema_frontend >/dev/null 2>&1 || true
pkill -f "cloudflared.*tunnel" >/dev/null 2>&1 || true
sleep 0.4

echo "[nocturne] Starting Backend API on 0.0.0.0:${BACKEND_PORT}..."
./target/debug/cinema_backend &
BACKEND_PID=$!

for _ in $(seq 1 40); do
  if ! kill -0 "$BACKEND_PID" 2>/dev/null; then
    echo "[nocturne] Error: Backend process exited prematurely." >&2
    exit 1
  fi
  if curl -fsS "http://127.0.0.1:${BACKEND_PORT}/api/health" >/dev/null 2>&1; then
    break
  fi
  sleep 0.25
done

echo "[nocturne] Starting Frontend SSR + /api proxy on 0.0.0.0:${FRONTEND_PORT}..."
./target/debug/cinema_frontend &
FRONTEND_PID=$!

for _ in $(seq 1 40); do
  if ! kill -0 "$FRONTEND_PID" 2>/dev/null; then
    echo "[nocturne] Error: Frontend process exited prematurely." >&2
    exit 1
  fi
  if curl -fsS "http://127.0.0.1:${FRONTEND_PORT}/" >/dev/null 2>&1; then
    break
  fi
  sleep 0.25
done

CODESPACE_PUBLIC_URL=""
if [ -n "${CODESPACE_NAME:-}" ]; then
  DOMAIN_SUFFIX="${GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN:-app.github.dev}"
  CODESPACE_PUBLIC_URL="https://${CODESPACE_NAME}-${FRONTEND_PORT}.${DOMAIN_SUFFIX}"
  if command -v gh >/dev/null 2>&1; then
    gh codespace ports visibility "${FRONTEND_PORT}:public" -c "$CODESPACE_NAME" >/dev/null 2>&1 || true
  fi
fi

TUNNEL_URL=""
if [ "$DISABLE_TUNNEL" != "1" ]; then
  if CF_BIN="$(ensure_cloudflared)"; then
    if [ -n "${CF_TUNNEL_TOKEN:-}" ]; then
      echo "[nocturne] Starting named Cloudflare Tunnel..."
      "$CF_BIN" tunnel --no-autoupdate run --token "$CF_TUNNEL_TOKEN" >/tmp/cloudflared.log 2>&1 &
      TUNNEL_PID=$!
      TUNNEL_URL="(Using custom Cloudflare Tunnel from CF_TUNNEL_TOKEN)"
    else
      echo "[nocturne] Opening Cloudflare Quick Tunnel -> http://127.0.0.1:${FRONTEND_PORT}..."
      "$CF_BIN" tunnel --no-autoupdate --url "http://127.0.0.1:${FRONTEND_PORT}" >/tmp/cloudflared.log 2>&1 &
      TUNNEL_PID=$!
      for _ in $(seq 1 30); do
        TUNNEL_URL="$(grep -oE 'https://[a-z0-9-]+\.trycloudflare\.com' /tmp/cloudflared.log 2>/dev/null | head -n 1 || true)"
        if [ -n "$TUNNEL_URL" ]; then
          break
        fi
        sleep 0.5
      done
    fi
  else
    echo "[nocturne] Warning: could not download cloudflared; continuing without external Quick Tunnel."
  fi
fi

echo ""
echo "================================================================"
echo " Nocturne Cinema dang chay (Frontend :${FRONTEND_PORT} -> Backend :${BACKEND_PORT})"
echo "----------------------------------------------------------------"
if [ -n "$TUNNEL_URL" ]; then
  echo " Link HTTPS cong khai (Cloudflare Quick Tunnel):"
  echo "   ${TUNNEL_URL}"
fi
if [ -n "$CODESPACE_PUBLIC_URL" ]; then
  echo " Link GitHub Codespaces (Port ${FRONTEND_PORT} Public):"
  echo "   ${CODESPACE_PUBLIC_URL}"
fi
echo " Local:"
echo "   http://127.0.0.1:${FRONTEND_PORT}"
echo "   http://127.0.0.1:${BACKEND_PORT}/api/health"
echo "================================================================"
echo ""

wait "$FRONTEND_PID"
