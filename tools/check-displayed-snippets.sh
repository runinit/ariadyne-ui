#!/usr/bin/env bash
# Reuse docs-embed's dependencies and lockfile without writing into the source tree.
set -euo pipefail
tiers=false
if [[ ${1:-} == --with-tier-snippets ]]; then
  tiers=true
  shift
fi
cd "$(dirname "$0")/.."
workspace="$PWD/target/displayed-snippets"
mkdir -p "$workspace/apps/docs-embed"
exec 9>"$workspace/.lock"
flock -x 9
scratch=$(mktemp -d "$workspace/.export.XXXXXX")
check_pid=
cleanup() {
  if [[ -n "$check_pid" ]]; then
    kill "$check_pid" 2>/dev/null || true
    wait "$check_pid" 2>/dev/null || true
  fi
  rm -rf -- "$scratch"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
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
displayed=(cargo check --locked --manifest-path "$workspace/Cargo.toml" -p docs-embed --lib
  --features ariadyne-ui/grid,ariadyne-ui/workflow-editor --target wasm32-unknown-unknown --target-dir "${CARGO_TARGET_DIR:-target}/wasm-check")
if ! "$tiers"; then
  "${displayed[@]}"
  exit
fi

check_tiers() {
  local tier
  for tier in primitives core overlays charts grid workflow-editor; do
    echo "=== doc_snippets ($tier) ==="
    cargo test -p ariadyne-ui --test doc_snippets --no-default-features --features "$tier" --locked || return
  done
  echo "=== doc_snippets (full) ==="
  cargo test -p ariadyne-ui --test doc_snippets --locked
}

# Only the export needs the native target. Split the job budget across the two targets.
jobs=${CARGO_BUILD_JOBS:-$(nproc 2>/dev/null || echo 4)}
if [[ "$jobs" =~ ^[1-9][0-9]*$ ]] && (( jobs > 1 )); then
  CARGO_BUILD_JOBS=$((jobs / 2)) "${displayed[@]}" &
  check_pid=$!
  export CARGO_BUILD_JOBS=$(((jobs + 1) / 2))
fi
status=0
check_tiers || status=$?
if [[ -n "$check_pid" ]]; then
  wait "$check_pid" || status=$?
  check_pid=
else
  "${displayed[@]}" || status=$?
fi
exit "$status"
