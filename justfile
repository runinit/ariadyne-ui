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

# Build both static docs bundles (docs + docs-embed) into isolated target/bundles/sites/docs/release/<baseSlug>/
[positional-arguments]
docs-build *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    bp=""
    extra=()
    if (( $# > 0 )) && [[ "$1" != --* ]]; then
        bp="$1"
        shift
    fi
    extra=("$@")
    if [ -n "$bp" ]; then
        node tools/docs-build.mjs --profile=release --base-path="$bp" "${extra[@]}"
    else
        node tools/docs-build.mjs --profile=release "${extra[@]}"
    fi

# Fast release-like docs bundle using `release-fast` (thin LTO + 16 codegen units, no debug symbols, no wasm-opt)
[positional-arguments]
docs-build-fast *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    bp=""
    extra=()
    if (( $# > 0 )) && [[ "$1" != --* ]]; then
        bp="$1"
        shift
    fi
    extra=("$@")
    if [ -n "$bp" ]; then
        node tools/docs-build.mjs --profile=release-fast --base-path="$bp" "${extra[@]}"
    else
        node tools/docs-build.mjs --profile=release-fast "${extra[@]}"
    fi

# Incremental local dev Wasm docs bundle using `dev-web` (opt-level=0, lto=off, incremental=true, no wasm-opt/gzip)
[positional-arguments]
docs-build-dev *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    bp=""
    extra=()
    if (( $# > 0 )) && [[ "$1" != --* ]]; then
        bp="$1"
        shift
    fi
    extra=("$@")
    if [ -n "$bp" ]; then
        node tools/docs-build.mjs --profile=dev-web --base-path="$bp" "${extra[@]}"
    else
        node tools/docs-build.mjs --profile=dev-web "${extra[@]}"
    fi

# Fast focused native minimum-tier tests + minimum-tier wasm32 check for one component/area
[positional-arguments]
quick *ARGS:
    node tools/quick.mjs "$@"

# Fast focused Playwright/Chromium smoke reusing verified dev-web bundles (or --fast / --release / --skip-build)
[positional-arguments]
smoke *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    skip_build=0
    list_only=0
    profile="dev-web"
    profile_set=0
    bp=""
    dir_override=""
    pass=()
    i=1
    args=("$@")
    while (( i <= ${#args[@]} )); do
        arg="${args[i-1]}"
        case "$arg" in
            --skip-build) skip_build=1 ;;
            --dev) profile="dev-web"; profile_set=1 ;;
            --fast) profile="release-fast"; profile_set=1 ;;
            --release) profile="release"; profile_set=1 ;;
            --list|--help|-h) list_only=1; pass+=("$arg") ;;
            --base-path=*) bp="${arg#--base-path=}" ;;
            --base-path)
                i=$((i + 1))
                bp="${args[i-1]:-}"
                ;;
            --dir=*) dir_override="${arg#--dir=}"; skip_build=1 ;;
            --dir)
                i=$((i + 1))
                dir_override="${args[i-1]:-}"
                skip_build=1
                ;;
            --profile=*) profile="${arg#--profile=}"; profile_set=1 ;;
            --profile)
                i=$((i + 1))
                profile="${args[i-1]:-}"; profile_set=1
                ;;
            *) pass+=("$arg") ;;
        esac
        i=$((i + 1))
    done
    if (( list_only )); then
        node tools/smoke-run.mjs "${pass[@]}"
        exit 0
    fi
    node tools/smoke-run.mjs --validate-only "${pass[@]}"
    if [ -n "$dir_override" ]; then
        dir="$dir_override"
    else
        if (( ! skip_build )); then
            node tools/docs-build.mjs --profile="$profile" --base-path="$bp"
        fi
        dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [profile, basePath] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "site", profile, basePath }).publicDir);' "$profile" "$bp")"
    fi
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    smoke_args=("--dir=$dir")
    if (( profile_set )) || [ -z "$dir_override" ]; then
        smoke_args+=("--profile=$profile")
    fi
    if [ -n "$bp" ]; then
        smoke_args+=("--base-path=$bp")
    fi
    node tools/smoke-run.mjs "${smoke_args[@]}" "${pass[@]}"

# Smoke-test the built docs site in headless Chromium (desktop + mobile touch); supports --dev, --fast, --skip-build, --base-path=<bp>, --only=<sel>, --dir=<dir>
[positional-arguments]
docs-smoke *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    skip_build=0
    profile="release"
    profile_set=0
    bp=""
    dir_override=""
    pass=()
    i=1
    args=("$@")
    while (( i <= ${#args[@]} )); do
        arg="${args[i-1]}"
        case "$arg" in
            --skip-build) skip_build=1 ;;
            --dev) profile="dev-web"; profile_set=1 ;;
            --fast) profile="release-fast"; profile_set=1 ;;
            --release) profile="release"; profile_set=1 ;;
            --base-path=*) bp="${arg#--base-path=}"; pass+=("$arg") ;;
            --base-path)
                i=$((i + 1))
                bp="${args[i-1]:-}"
                pass+=("--base-path=$bp")
                ;;
            --dir=*) dir_override="${arg#--dir=}"; skip_build=1 ;;
            --dir)
                i=$((i + 1))
                dir_override="${args[i-1]:-}"
                skip_build=1
                ;;
            --profile=*) profile="${arg#--profile=}"; profile_set=1 ;;
            --profile)
                i=$((i + 1))
                profile="${args[i-1]:-}"; profile_set=1
                ;;
            *) pass+=("$arg") ;;
        esac
        i=$((i + 1))
    done
    if [ -n "$dir_override" ]; then
        dir="$dir_override"
    else
        if (( ! skip_build )); then
            node tools/docs-build.mjs --profile="$profile" --base-path="$bp"
        fi
        dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [profile, basePath] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "site", profile, basePath }).publicDir);' "$profile" "$bp")"
    fi
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    smoke_args=("--dir=$dir")
    if (( profile_set )) || [ -z "$dir_override" ]; then
        smoke_args+=("--profile=$profile")
    fi
    node tools/docs-smoke.mjs "${smoke_args[@]}" "${pass[@]}"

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
    DOCS_REQUIRED=1 DOCS_ALLOWED_PROFILES="${DOCS_ALLOWED_PROFILES:-release,release-fast}" node --test --test-concurrency=2 tools/perf/test/*.test.mjs | tee "$out"
    skipped=$(awk '/^[#ℹ] skipped [0-9]+/ { print $NF }' "$out" | tail -n 1)
    if [ "${skipped:-0}" -ne 0 ]; then
        echo "error: perf-test-release failed closed because ${skipped} test(s) were skipped" >&2
        exit 1
    fi

# Coordinated integration gate reusing one verified root `/`, gallery, and `/ariadyne-ui` bundle
[positional-arguments]
verify *ARGS:
    #!/usr/bin/env bash
    set -euo pipefail
    profile="release"
    for arg in "$@"; do
        case "$arg" in
            --profile=*) profile="${arg#--profile=}" ;;
            --fast) profile="release-fast" ;;
            --release) profile="release" ;;
            *)
                echo "error: unknown argument to verify: $arg (expected --profile=release|release-fast)" >&2
                exit 2
                ;;
        esac
    done
    case "$profile" in
        release|release-fast) ;;
        *)
            echo "error: verify rejects profile '$profile' (allowed: release, release-fast)" >&2
            exit 2
            ;;
    esac
    test -d tools/node_modules || npm --prefix tools ci --ignore-scripts --no-audit --no-fund
    node tools/docs-build.mjs --profile="$profile" --base-path=""
    node tools/docs-build.mjs --app=gallery --profile="$profile"
    node tools/docs-build.mjs --profile="$profile" --base-path="/ariadyne-ui"
    root_dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [p] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "site", profile: p, basePath: "" }).publicDir);' "$profile")"
    gallery_dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [p] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "app", app: "gallery", profile: p, basePath: "" }).publicDir);' "$profile")"
    pages_dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [p] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "site", profile: p, basePath: "/ariadyne-ui" }).publicDir);' "$profile")"
    echo "=== verify: docs-smoke (root /, profile=$profile) ==="
    node tools/docs-smoke.mjs --dir="$root_dir" --profile="$profile"
    echo "=== verify: perf-test-release (DOCS_REQUIRED=1, profile=$profile) ==="
    DOCS_PUBLIC_DIR="$root_dir" GALLERY_PUBLIC_DIR="$gallery_dir" DOCS_ALLOWED_PROFILES="$profile" just perf-test-release
    echo "=== verify: docs-smoke (/ariadyne-ui, profile=$profile) ==="
    node tools/docs-smoke.mjs --dir="$pages_dir" --profile="$profile" --base-path="/ariadyne-ui"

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

# One recipe, because both commands wait on the same target directory.
# Uses default compiler/linker flags (rustc 1.98 links LLD by default on Linux x86_64)
# so Cargo fingerprints stay unified across check, check-features, check-snippets, and quick.
[private]
native:
    cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo test --workspace --locked
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

[private]
wasm:
    cargo clippy --workspace --target wasm32-unknown-unknown --target-dir target/wasm-check --locked -- -D warnings
