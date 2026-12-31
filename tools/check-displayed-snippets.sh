#!/usr/bin/env bash
# Reuse docs-embed's dependencies and lockfile without writing into the source tree.
set -euo pipefail
cd "$(dirname "$0")/.."
workspace="$PWD/target/displayed-snippets"
mkdir -p "$workspace/apps/docs-embed"
exec 9>"$workspace/.lock"
flock -x 9
scratch=$(mktemp -d "$workspace/.export.XXXXXX")
trap 'rm -rf -- "$scratch"' EXIT
for file in Cargo.toml Cargo.lock apps/docs-embed/Cargo.toml; do
  cmp -s "$file" "$workspace/$file" || cp "$file" "$workspace/$file"
done
ln -sfn "$PWD/crates" "$workspace/crates"
ln -sfn "$PWD/apps/docs" "$PWD/apps/gallery" "$workspace/apps/"
# verify-local already built the docs test binary with workspace features.
packages=(-p docs)
if [[ ${ARIADYNE_WORKSPACE_EXPORT:-} == 1 ]]; then packages=(--workspace); fi
SNIPPET_ROUTES="$*" SNIPPET_OUTPUT="$scratch" \
  cargo test --locked "${packages[@]}" --bin docs -- tests::displayed::export --exact --ignored --nocapture
# Keep Cargo's paths and timestamps stable only for identical exports.
src="$workspace/apps/docs-embed/src"
if [[ ! -d "$src" ]] || ! diff -qr "$scratch" "$src" >/dev/null; then
  rm -rf -- "$src"
  mv "$scratch" "$src"
fi
cargo check --locked --manifest-path "$workspace/Cargo.toml" -p docs-embed --lib \
  --target wasm32-unknown-unknown --target-dir "${CARGO_TARGET_DIR:-target}/wasm-check"
