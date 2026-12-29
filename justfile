upstream_rev := "81f1bc0331189b3d9729ed63609752332074228c"

_default:
    @just --list

# Clone the pinned upstream source into upstream/
upstream:
    test -d upstream || git clone https://github.com/luv-jeri/cojeev-ui upstream
    git -C upstream checkout --quiet {{ upstream_rev }}

# Regenerate the stylesheet bundle
css:
    python3 tools/css.py

# Regenerate the default Paper token blocks in tokens.css
tokens:
    python3 tools/tokens.py

# Regenerate docs/INVENTORY.md
inventory:
    python3 tools/inventory.py

# Regenerate icon constants from upstream
icons:
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    node tools/icons.mjs

# Mark progress: just status button=done tabs=wip
status +PAIRS:
    python3 tools/inventory.py --set {{ PAIRS }}

# Show the CSS behind a component's Tailwind classes
tw NAME:
    tools/tw.sh {{ NAME }}

# Compare components with upstream in a browser: just parity button
parity +NAMES:
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    node tools/parity/run.mjs {{ NAMES }}

# Cherry-pick component commits, auto-regenerating generated-only conflicts
integrate +SHAS:
    python3 tools/integrate.py {{ SHAS }}

# Sync into a short mirror under ~/.cache/cojeev/ and run a command (avoids 256-byte ConstStr limit)
[positional-arguments]
mirror *CMD:
    tools/mirror.sh "$@"

# Check all Cargo feature tiers on both native and wasm32 targets in parallel
check-features:
    #!/usr/bin/env bash
    set -euo pipefail
    tiers=(primitives organisms core overlays charts effects webgl)
    (
        for tier in "${tiers[@]}"; do
            echo "=== native clippy ($tier) ==="
            cargo clippy -p ariadyne-ui --all-targets --no-default-features --features "$tier" --locked -- -D warnings
        done
    ) &
    pid_native=$!
    (
        for tier in "${tiers[@]}"; do
            echo "=== wasm32 clippy ($tier) ==="
            cargo clippy -p ariadyne-ui --target wasm32-unknown-unknown --target-dir target/wasm-check --no-default-features --features "$tier" --locked -- -D warnings
        done
    ) &
    pid_wasm=$!
    status=0
    wait "$pid_native" || status=$?
    wait "$pid_wasm" || status=$?
    exit "$status"

# Compile-check RSX doc snippets under their declared minimum Cargo feature tiers
check-snippets:
    @for tier in primitives core overlays charts; do \
        echo "=== doc_snippets ($tier) ==="; \
        cargo test -p ariadyne-ui --test doc_snippets --no-default-features --features "$tier" --locked || exit 1; \
    done
    @echo "=== doc_snippets (all-features) ==="
    @cargo test -p ariadyne-ui --test doc_snippets --all-features --locked

# Serve the gallery
gallery:
    dx serve --package gallery

# Serve the documentation site
docs:
    dx serve --package docs

# Build both static docs bundles (docs + docs-embed) and optimize with wasm-opt
[positional-arguments]
docs-build base_path="":
    #!/usr/bin/env bash
    set -euo pipefail
    shopt -s nullglob
    bp="${1:-}"
    bp="${bp#"${bp%%[![:space:]]*}"}"
    bp="${bp%"${bp##*[![:space:]]}"}"
    while [ "${bp%/}" != "$bp" ]; do
        bp="${bp%/}"
    done
    if [ -n "$bp" ]; then
        case "$bp" in
            /*) ;;
            *) bp="/$bp" ;;
        esac
    fi
    rm -rf target/dx/docs/release/web/public target/dx/docs-embed/release/web/public
    if [ -n "$bp" ]; then
        dx build --package docs --web --release --base-path "$bp"
    else
        dx build --package docs --web --release
    fi
    dx build --package docs-embed --web --release --base-path "${bp}/embed"
    public=target/dx/docs/release/web/public
    mkdir -p "$public/embed"
    cp -a target/dx/docs-embed/release/web/public/. "$public/embed/"
    python3 tools/order_embed_css.py --share-fonts "$public/embed/index.html"
    optimized=$(mktemp)
    trap 'rm -f "$optimized"' EXIT
    has_wasm_opt=0
    if command -v wasm-opt >/dev/null 2>&1; then
        has_wasm_opt=1
    else
        echo "note: wasm-opt not found; skipping -Oz optimization pass (install binaryen for CI-identical sizes)" >&2
    fi
    for app in docs docs-embed; do
        assets="$public/assets"
        if [[ $app == docs-embed ]]; then assets="$public/embed/assets"; fi
        files=("$assets"/*.wasm)
        if (( ${#files[@]} != 1 )); then
            echo "Expected exactly 1 wasm in $assets, found ${#files[@]}: ${files[*]}" >&2
            exit 1
        fi
        f="${files[0]}"
        if (( has_wasm_opt )); then
            wasm-opt -Oz --all-features "$f" -o "$optimized"
            cp "$optimized" "$f"
        fi
        raw=$(wc -c < "$f")
        gz=$(gzip -9 -c < "$f" | wc -c)
        suffix="raw build"
        if (( has_wasm_opt )); then suffix="after wasm-opt -Oz"; fi
        echo "$app: ${f##*/} — $raw raw / $gz gzip -9 bytes ($suffix)"
    done
    touch "$public/.nojekyll"
    cp "$public/index.html" "$public/404.html"

# Fast local docs bundle using `release-fast` (thin LTO + 16 codegen units, no debug symbols)
[positional-arguments]
docs-build-fast base_path="":
    #!/usr/bin/env bash
    set -euo pipefail
    shopt -s nullglob
    bp="${1:-}"
    bp="${bp#"${bp%%[![:space:]]*}"}"
    bp="${bp%"${bp##*[![:space:]]}"}"
    while [ "${bp%/}" != "$bp" ]; do
        bp="${bp%/}"
    done
    if [ -n "$bp" ]; then
        case "$bp" in
            /*) ;;
            *) bp="/$bp" ;;
        esac
    fi
    rm -rf target/dx/docs/release/web/public target/dx/docs-embed/release/web/public
    if [ -n "$bp" ]; then
        dx build --package docs --web --profile release-fast --debug-symbols false --base-path "$bp"
    else
        dx build --package docs --web --profile release-fast --debug-symbols false
    fi
    dx build --package docs-embed --web --profile release-fast --debug-symbols false --base-path "${bp}/embed"
    public=target/dx/docs/release/web/public
    mkdir -p "$public/embed"
    cp -a target/dx/docs-embed/release/web/public/. "$public/embed/"
    python3 tools/order_embed_css.py --share-fonts "$public/embed/index.html"
    for app in docs docs-embed; do
        assets="$public/assets"
        if [[ $app == docs-embed ]]; then assets="$public/embed/assets"; fi
        files=("$assets"/*.wasm)
        if (( ${#files[@]} != 1 )); then
            echo "Expected exactly 1 wasm in $assets, found ${#files[@]}: ${files[*]}" >&2
            exit 1
        fi
        f="${files[0]}"
        raw=$(wc -c < "$f")
        gz=$(gzip -9 -c < "$f" | wc -c)
        echo "$app: ${f##*/} — $raw raw / $gz gzip -9 bytes (release-fast)"
    done
    touch "$public/.nojekyll"
    cp "$public/index.html" "$public/404.html"

# Smoke-test the built docs site in headless Chromium (desktop + mobile touch); pass --skip-build to reuse last build, or --fast for release-fast
[positional-arguments]
docs-smoke *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    skip_build=0
    fast=0
    pass=()
    for arg in "$@"; do
        if [[ "$arg" == "--skip-build" ]]; then
            skip_build=1
        elif [[ "$arg" == "--fast" ]]; then
            fast=1
        else
            pass+=("$arg")
        fi
    done
    if (( ! skip_build )); then
        if (( fast )); then
            just docs-build-fast
        else
            just docs-build
        fi
    fi
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    node tools/docs-smoke.mjs "${pass[@]}"

# Run browser regression tests for overlays, embed startup, idle stillness and preview switching
perf-test:
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    node --test --test-concurrency=2 tools/perf/test/*.test.mjs

# Explicit release validation: requires DOCS_PUBLIC_DIR, fails closed on wrong/missing bundle or any skipped test
perf-test-release:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -z "${DOCS_PUBLIC_DIR:-}" ]; then
        echo "error: DOCS_PUBLIC_DIR must be set for perf-test-release" >&2
        exit 2
    fi
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    out=$(mktemp)
    trap 'rm -f "$out"' EXIT
    DOCS_REQUIRED=1 node --test --test-concurrency=2 tools/perf/test/*.test.mjs | tee "$out"
    skipped=$(awk '/^[#ℹ] skipped [0-9]+/ { print $NF }' "$out" | tail -n 1)
    if [ "${skipped:-0}" -ne 0 ]; then
        echo "error: perf-test-release failed closed because ${skipped} test(s) were skipped" >&2
        exit 1
    fi

# Check zero-warning rustdoc across the workspace
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

# Everything that must pass before a commit
[parallel]
check: generated fmt native wasm

[private]
generated:
    python3 tools/css.py --check
    python3 tools/tokens.py --check
    test ! -d upstream || python3 tools/inventory.py --check
    test ! -d upstream || test ! -d tools/node_modules || node tools/icons.mjs --check

[private]
fmt:
    cargo fmt --check

# One recipe, because both commands wait on the same target directory
[private]
native:
    @if [ -z "${CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS:-}" ] && command -v ld.lld >/dev/null 2>&1; then \
        export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-C link-arg=-fuse-ld=lld"; \
    fi; \
    cargo clippy --workspace --all-targets --locked -- -D warnings && \
    cargo test --workspace --locked && \
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

[private]
wasm:
    cargo clippy --workspace --target wasm32-unknown-unknown --target-dir target/wasm-check --locked -- -D warnings
