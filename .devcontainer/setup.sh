#!/usr/bin/env bash
set -euo pipefail

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
export PATH="$HOME/.cargo/bin:/usr/local/cargo/bin:$PATH"

if ! command -v cargo >/dev/null 2>&1; then
  echo "[setup] Installing Rust toolchain..."
  curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --profile minimal
  [ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
  export PATH="$HOME/.cargo/bin:$PATH"
fi

echo "[setup] Fetching Rust crates..."
cargo fetch

install_cloudflared() {
  if command -v cloudflared >/dev/null 2>&1; then
    echo "[setup] cloudflared already installed: $(cloudflared --version 2>/dev/null | head -n 1)"
    return 0
  fi

  local arch
  case "$(uname -m)" in
    x86_64|amd64) arch="amd64" ;;
    aarch64|arm64) arch="arm64" ;;
    *) echo "[setup] Unsupported arch $(uname -m) for cloudflared; skipping"; return 0 ;;
  esac

  local url="https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-${arch}"
  local target="/usr/local/bin/cloudflared"

  echo "[setup] Installing cloudflared (${arch})..."
  if [ "$(id -u)" -eq 0 ] || [ -w /usr/local/bin ]; then
    curl -fsSL "$url" -o "$target" && chmod +x "$target"
  elif command -v sudo >/dev/null 2>&1; then
    sudo curl -fsSL "$url" -o "$target" && sudo chmod +x "$target"
  else
    mkdir -p "$HOME/.local/bin"
    curl -fsSL "$url" -o "$HOME/.local/bin/cloudflared" && chmod +x "$HOME/.local/bin/cloudflared"
  fi
}

install_cloudflared
echo "[setup] Nocturne Cinema Codespaces environment ready."

