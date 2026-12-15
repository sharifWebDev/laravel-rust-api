#!/usr/bin/env bash
# Build a source-free deploy artifact: binary + env files + writable log dir.
set -euo pipefail

cd "$(dirname "$0")/.."

# The system cargo is too old for edition 2024; use the rustup toolchain.
export PATH="$HOME/.cargo/bin:$PATH"

echo '==> Building release binary'
cargo build --release --locked

VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
STAMP="$(date +%Y%m%d-%H%M%S)"
OUT="deploy/role-auth-api-${VERSION}-${STAMP}.tar.gz"

echo '==> Packaging'
rm -rf stage
mkdir -p stage/storage/logs deploy
install -m 0755 target/release/role-auth-api stage/role-auth-api
install -m 0600 .env stage/.env
install -m 0600 .env.example stage/.env.example
: > stage/storage/logs/.gitkeep

tar -czf "$OUT" -C stage role-auth-api .env .env.example storage
rm -rf stage

sha256sum "$OUT"
echo "==> Artifact: $OUT"
echo '    Copy it to the server, unpack it, edit .env (DB credentials / APP_ENV), then:'
echo '    ./role-auth-api migrate && ./role-auth-api db:seed && ./role-auth-api serve --host 127.0.0.1 --port 8001'
