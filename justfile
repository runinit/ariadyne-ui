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
mirror *CMD:
    tools/mirror.sh {{ CMD }}

# Check all Cargo feature tiers on both native and wasm32 targets
check-features:
    @for tier in primitives organisms core overlays charts effects webgl; do \
        echo "=== native clippy ($tier) ==="; \
        cargo clippy -p ariadyne-ui --all-targets --no-default-features --features "$tier" --locked -- -D warnings || exit 1; \
        echo "=== wasm32 clippy ($tier) ==="; \
        cargo clippy -p ariadyne-ui --target wasm32-unknown-unknown --target-dir target/wasm-check --no-default-features --features "$tier" --locked -- -D warnings || exit 1; \
    done

# Serve the gallery
gallery:
    dx serve --package gallery

# Serve the documentation site
docs:
    dx serve --package docs

# Everything that must pass before a commit
[parallel]
check: generated fmt native wasm

[private]
generated:
    python3 tools/css.py --check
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
    cargo test --workspace --locked

[private]
wasm:
    cargo clippy --workspace --target wasm32-unknown-unknown --target-dir target/wasm-check --locked -- -D warnings
