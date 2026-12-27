#!/usr/bin/env bash
# Gera o artefato de release: binário party-app + pasta site, empacotados em dist/.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo não encontrado. Instale o Rust indicado em rust-toolchain.toml." >&2
  exit 1
fi

if ! cargo leptos --version >/dev/null 2>&1; then
  echo "cargo-leptos não encontrado. Instale com: cargo install cargo-leptos --locked --version 0.3.13" >&2
  exit 1
fi

export CARGO_TARGET_DIR="$ROOT/target"

echo "Compilando release..."
(
  cd "$ROOT/crates/party-app"
  cargo leptos build --release
)

BIN="$ROOT/target/release/party-app"
SITE="$ROOT/target/site"

require_file() {
  if [[ ! -e "$1" ]]; then
    echo "Artefato ausente: $1" >&2
    exit 1
  fi
}

require_file "$BIN"
require_file "$SITE/pkg/party-app.js"
require_file "$SITE/pkg/party-app.wasm"
require_file "$SITE/pkg/party-app.css"
require_file "$SITE/inkgames_logo.png"
require_file "$SITE/sociosmerda_logo.png"

if [[ ! -x "$BIN" ]]; then
  echo "O binário de release não está executável: $BIN" >&2
  exit 1
fi

if command -v objdump >/dev/null 2>&1; then
  echo "Símbolos glibc exigidos pelo binário:"
  objdump -T "$BIN" | awk '/GLIBC_/ {print $5}' | sort -u
fi

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

mkdir -p "$STAGE/inkgames-release/site" "$ROOT/dist"
cp "$BIN" "$STAGE/inkgames-release/party-app"
chmod +x "$STAGE/inkgames-release/party-app"
if command -v strip >/dev/null 2>&1; then
  strip "$STAGE/inkgames-release/party-app"
fi
cp -a "$SITE"/. "$STAGE/inkgames-release/site/"

ARTIFACT="$ROOT/dist/inkgames-release.tar.gz"
tar -C "$STAGE" -czf "$ARTIFACT" inkgames-release

echo
echo "Artefato gerado: $ARTIFACT"
ls -lh "$ARTIFACT"
echo "Conteúdo:"
tar -tzf "$ARTIFACT"
