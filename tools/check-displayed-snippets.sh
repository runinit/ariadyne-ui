#!/usr/bin/env bash
# Reuse docs-embed's dependencies and lockfile without writing into the source tree.
set -euo pipefail
cd "$(dirname "$0")/.."
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
mkdir -p "$scratch/apps/docs-embed/src"
cp Cargo.toml Cargo.lock "$scratch/"
ln -s "$PWD/crates" "$scratch/crates"
ln -s "$PWD/apps/docs" "$PWD/apps/gallery" "$scratch/apps/"
cp apps/docs-embed/Cargo.toml "$scratch/apps/docs-embed/"
SNIPPET_ROUTES="$*" SNIPPET_OUTPUT="$scratch/apps/docs-embed/src" \
  cargo test --locked -p docs --bin docs -- tests::displayed::export --exact --ignored --nocapture
cargo check --locked --manifest-path "$scratch/Cargo.toml" -p docs-embed --lib \
  --target wasm32-unknown-unknown --target-dir "${CARGO_TARGET_DIR:-target}/wasm-check"
