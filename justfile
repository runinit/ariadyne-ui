_default:
    @just --list

# Regenerate the stylesheet bundle
css:
    python3 tools/css.py

# Regenerate the default Paper token blocks in tokens.css
tokens:
    python3 tools/tokens.py

# Sync into a short mirror under ~/.cache/cojeev/ and run a command (avoids 256-byte ConstStr limit)
[positional-arguments]
mirror *CMD:
    tools/mirror.sh "$@"

# Check all Cargo feature tiers on both native and wasm32 targets in parallel
check-features:
    #!/usr/bin/env bash
    set -euo pipefail
    tiers=(primitives organisms core overlays charts effects webgl grid workflow-editor)
    # Clip `--lib` plus the integration tests newly enabled at each tier so
    # primitives-only test binaries are not re-clipped seven times across native tiers.
    declare -A native_targets=(
        [primitives]="--lib --tests"
        [organisms]="--lib --test tier_organisms --test public_api_surface"
        [core]="--lib --test doc_snippets --test public_api_surface"
        [overlays]="--lib --test tier_overlays --test doc_snippets --test public_api_surface"
        [charts]="--lib --test tier_charts --test doc_snippets --test public_api_surface"
        [effects]="--lib --test tier_effects --test public_api_surface"
        [webgl]="--lib --test tier_webgl --test public_api_surface"
        [grid]="--lib --test tier_grid --test doc_snippets --test public_api_surface"
        [workflow-editor]="--lib --test tier_workflow_editor --test doc_snippets --test public_api_surface"
    )
    # Cap each concurrent branch to half of available CPUs (respecting explicit overrides).
    export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$(( ($(nproc 2>/dev/null || echo 4) + 1) / 2 ))}"
    (
        for tier in "${tiers[@]}"; do
            echo "=== native clippy ($tier) ==="
            # shellcheck disable=SC2086
            cargo clippy -p ariadyne-ui ${native_targets[$tier]} --no-default-features --features "$tier" --locked -- -D warnings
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
    @bash tools/check-displayed-snippets.sh --with-tier-snippets

# Type-check Code tab samples for the whole catalog or individual page slugs
[positional-arguments]
check-displayed-snippets *ROUTES:
    bash tools/check-displayed-snippets.sh "$@"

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

# Fast release-like docs bundle using `release-fast` (thin LTO + 16 codegen units, no extra wasm-opt pass)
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

# Incremental local dev Wasm docs bundle using `dev-web` (opt-level=0, lto=off, no extra wasm-opt or gzip by default)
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

# Build and serve selected gallery specimens, or run their interactions with --smoke
[positional-arguments]
dev *ARGS:
    node tools/dev-specimen.mjs "$@"

# Inspect a built docs route in headless Chromium (DOM styles + optional screenshot)
[positional-arguments]
inspect *ARGS:
    node tools/inspect-page.mjs "$@"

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
        node tools/preflight.mjs --browser
        dir="$dir_override"
    else
        if (( ! skip_build )); then
            node tools/preflight.mjs --browser --build
            node tools/docs-build.mjs --profile="$profile" --base-path="$bp"
        else
            node tools/preflight.mjs --browser
        fi
        dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [profile, basePath] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "site", profile, basePath }).publicDir);' "$profile" "$bp")"
    fi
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
    list_only=0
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
            --list|--help|-h) list_only=1; pass+=("$arg") ;;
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
    if (( list_only )); then
        node tools/docs-smoke.mjs "${pass[@]}"
        exit 0
    fi
    if [ -n "$dir_override" ]; then
        node tools/preflight.mjs --browser
        dir="$dir_override"
    else
        if (( ! skip_build )); then
            node tools/preflight.mjs --browser --build
            node tools/docs-build.mjs --profile="$profile" --base-path="$bp"
        else
            node tools/preflight.mjs --browser
        fi
        dir="$(node --input-type=module -e 'import { bundlePaths } from "./tools/build-provenance.mjs"; const [profile, basePath] = process.argv.slice(1); console.log(bundlePaths(process.cwd(), { kind: "site", profile, basePath }).publicDir);' "$profile" "$bp")"
    fi
    smoke_args=("--dir=$dir")
    if (( profile_set )) || [ -z "$dir_override" ]; then
        smoke_args+=("--profile=$profile")
    fi
    node tools/docs-smoke.mjs "${smoke_args[@]}" "${pass[@]}"

# Run browser regression tests for overlays, embed startup, idle stillness and preview switching
perf-test:
    #!/usr/bin/env bash
    set -euo pipefail
    node tools/preflight.mjs --browser
    # Preserve the four optional gallery cases that used to share the docs file.
    GALLERY_PUBLIC_DIR=$(node --input-type=module -e '
        import { resolveDocsBundle, resolveGalleryBundle } from "./tools/perf/bundle_provenance.mjs";
        console.log(resolveGalleryBundle({ docsBundle: resolveDocsBundle() })?.dir ?? "");
    ')
    export GALLERY_PUBLIC_DIR
    node --test --test-concurrency=2 tools/perf/test/*.test.mjs ${GALLERY_PUBLIC_DIR:+tools/perf/test/phase92_corrections.gallery.mjs}

# Explicit release validation: requires DOCS_PUBLIC_DIR, fails closed on wrong/missing bundle or any skipped test
perf-test-release:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -z "${DOCS_PUBLIC_DIR:-}" ]; then
        echo "error: DOCS_PUBLIC_DIR must be set for perf-test-release" >&2
        exit 2
    fi
    node tools/preflight.mjs --browser
    export DOCS_REQUIRED=1 DOCS_ALLOWED_PROFILES="${DOCS_ALLOWED_PROFILES:-release,release-fast}"
    node --input-type=module -e '
        import { resolveDocsBundle, resolveGalleryBundle } from "./tools/perf/bundle_provenance.mjs";
        import { runReleaseTests } from "./tools/verify-run.mjs";
        process.env.GALLERY_PUBLIC_DIR = resolveGalleryBundle({ docsBundle: resolveDocsBundle() }).dir;
        runReleaseTests("test-docs", "perf-docs", "perf-release");
    '

# Routine integration with all root smoke scenarios and optional extra selectors
[positional-arguments]
verify-local *SELECTORS:
    #!/usr/bin/env bash
    set -euo pipefail
    selectors=(desktop mobile reduced-motion select "$@")
    node tools/smoke-run.mjs --validate-only -- "${selectors[@]}"
    node tools/preflight.mjs --browser --build
    just check
    just check-features
    ARIADYNE_WORKSPACE_EXPORT=1 just check-snippets
    just smoke --dev "${selectors[@]}"

# Resume verified docs, gallery and hydration stages, or use --fresh to rerun
[positional-arguments]
verify *ARGS:
    node tools/preflight.mjs --browser --build
    node tools/verify-run.mjs "$@"

# Measure isolated minimal-consumer release Wasm bundles
[positional-arguments]
wasm-budget *ARGS:
    node tools/wasm-budget.mjs "$@"

# Check zero-warning rustdoc across the workspace
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --all-features --locked

check_timing := env_var_or_default("ARIADYNE_CHECK_TIMING", "")

# Summarize recent GitHub Actions CI, CodeQL, and Pages runs
ci-status limit="5":
    gh run list --limit "{{limit}}" --json databaseId,workflowName,event,status,conclusion,headSha,url --jq '.[] | "\(.workflowName)\t\(.event)\t\(.status)/\(.conclusion // "-")\t\(.headSha[0:8])\t\(.url)"'

# Mirror CI's fast lint-and-static Node syntax, tool test, budget dry-run, and workflow YAML checks
check-tools:
    #!/usr/bin/env bash
    set -euo pipefail
    if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
        git ls-files -z 'tools/*.mjs' 'tools/**/*.mjs' | sort -zu | xargs -0 -n1 node --check
    else
        find tools -path 'tools/node_modules' -prune -o -path 'tools/visual-audit' -prune -o -name '*.mjs' -print0 | sort -zu | xargs -0 -n1 node --check
    fi
    node --test tools/perf/test/build_provenance.test.mjs tools/perf/test/mirror_preflight.test.mjs tools/perf/test/verify_resume.test.mjs tools/perf/test/analyze_metrics.test.mjs
    node tools/wasm-budget.mjs --dry-run
    node tools/check-conventions.mjs --self-test
    node tools/check-conventions.mjs
    python3 - <<'PY'
    from pathlib import Path
    import yaml
    for path in sorted(Path(".github/workflows").glob("*.yml")):
        text = path.read_text()
        assert isinstance(yaml.safe_load(text), dict), f"{path}: expected mapping"
        for event in yaml.parse(text):
            assert getattr(event, "anchor", None) is None, f"{path}: anchor or alias at {event.start_mark}"
    PY

# Everything that must pass before a commit
check: generated fmt check-tools check-compile

[private]
[parallel]
check-compile: native wasm

[private]
generated:
    python3 tools/css.py --check
    python3 tools/tokens.py --check

[private]
fmt:
    cargo fmt --check

# One recipe, because both commands wait on the same target directory.
# Uses default compiler/linker flags (rustc 1.98 links LLD by default on Linux x86_64)
# so Cargo fingerprints stay unified across check, check-features, check-snippets, and quick.
[private]
native:
    CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$(( ($(nproc 2>/dev/null || echo 4) + 1) / 2 ))}" {{if check_timing == "1" { "node tools/check-step.mjs native-clippy " } else { "" }}}cargo clippy --workspace --all-targets --locked -- -D warnings
    {{if check_timing == "1" { "node tools/check-step.mjs native-test " } else { "" }}}cargo test --workspace --locked
    # Retain `--all-features` in `just doc` and CI `test-and-doc` to avoid rebuilding dioxus-web/hydrate + ariadyne-ui/morph-metrics here.
    RUSTDOCFLAGS="-D warnings" {{if check_timing == "1" { "node tools/check-step.mjs native-doc " } else { "" }}}cargo doc --workspace --no-deps --locked

[private]
wasm:
    CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-$(( ($(nproc 2>/dev/null || echo 4) + 1) / 2 ))}" {{if check_timing == "1" { "node tools/check-step.mjs wasm-clippy " } else { "" }}}cargo clippy --workspace --target wasm32-unknown-unknown --target-dir target/wasm-check --locked -- -D warnings
