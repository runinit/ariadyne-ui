# ariadyne-ui

A Rust and Dioxus port of the React library [cojeev-ui](https://github.com/luv-jeri/cojeev-ui). Same look, motion and behaviour; no React, no Tailwind.

Read before you start: [docs/PLAN.md](docs/PLAN.md) for decisions and phases, [docs/ROADMAP.md](docs/ROADMAP.md) for the upcoming wave schedule and docs site plan, [docs/CODING_STANDARDS.md](docs/CODING_STANDARDS.md) for how to write code, [docs/INVENTORY.md](docs/INVENTORY.md) for what is next.

**ADRs:** no — architectural decisions (D1–D21) and intentional upstream divergences live in [docs/PLAN.md](docs/PLAN.md).

## Layout

| Path | Contents |
| --- | --- |
| `crates/ariadyne-ui/src/ui` | Components, one module per upstream file |
| `crates/ariadyne-ui/src/motion` | Springs, contours, clock, browser driver (Phase 1) |
| `crates/ariadyne-ui/styles` | `x.css` copied from upstream, `x.base.css` written here |
| `crates/ariadyne-ui/assets` | Fonts and the generated `ariadyne.css` |
| `apps/gallery/src/specimens` | One specimen per component. `?only=button` shows it alone |
| `apps/docs` | Live Rust/Dioxus documentation site deployed to GitHub Pages (separate from `apps/gallery` parity specimens) |
| `apps/docs-embed` | Embedded iframe examples binary served under `/embed/` |
| `.github/workflows` | GitHub Actions CI and Pages deployment workflows |
| `tools/parity` | Auto-discovered React specimens in `specimens/<name>.tsx`, states in `states.mjs`, and comparison |
| `tools` | Development scripts; nothing here ships |
| `upstream` | Pinned React source. Git-ignored and read-only |

## Commands

`just` lives in `~/.cargo/bin` and `dx` lives in `~/.local/bin`; add both to `PATH` if not found.

| Command | Use |
| --- | --- |
| `just upstream` | Clone the pinned source. Run once per checkout |
| `just check` | Format, lint (native and wasm), test, rustdoc, generated files. Must pass before every commit |
| `just check-features` | Clippy across all 7 Cargo feature tiers on native and wasm32 |
| `just doc` | Zero-warning rustdoc across the workspace (`--all-features`) |
| `just quick <component>` | Fast native minimum-tier tests + minimum-tier `wasm32` check for one component/area (prints what ran; fails closed on empty/unknown/0-test selection) |
| `just dev <name>` | Build and serve minimum-tier gallery specimens (`dev-web`). See `just dev --list`. Combine `button`, `input`, `select` and `login-block`, or run `hydration` alone. Use `--build-only` to package or `--smoke` to test interactions |
| `just smoke <component>` | Fast focused Playwright/Chromium smoke reusing verified `dev-web` bundles (`--fast`, `--release`, `--skip-build`; prints what ran; fails closed on empty/unknown selection or invalid/stale bundle) |
| `just css` | Rebuild the stylesheet after touching `styles/` |
| `just tw button` | Show the CSS behind a component's Tailwind classes |
| `just status button=done` | Record progress. Statuses: `todo`, `wip`, `done`, `dropped` |
| `just gallery` | Serve the gallery with hot reload |
| `just docs` | Serve the docs host (`apps/docs`) |
| `just docs-build-dev [base_path]` | Incremental local Wasm build with `[profile.dev-web]` (`opt-level = 0`, `lto = "off"`, `incremental = true`, `codegen-units = 128`, no `wasm-opt`, skips `gzip -9` unless `--measure-gzip`); local edit-build loop only, never for release, size, or perf budgets |
| `just docs-build-fast [base_path]` | Fast release-like build with `[profile.release-fast]` (thin LTO, 16 codegen units, no debug symbols, no `wasm-opt`) for quick perf/size checks |
| `just docs-build [base_path]` | Full release build with fat-LTO `[profile.release]` (`opt-level = "z"`, `wasm-opt -Oz` when installed, raw + `gzip -9` reporting) for CI/Pages and final release verification |
| `just docs-smoke` | Full headless Chromium desktop + touch-mobile docs-site smoke (`--dev`, `--fast`, `--skip-build`, `--base-path=<bp>`, `--only=<selector>`) |
| `just perf-test-release` | Release perf suite; requires `DOCS_PUBLIC_DIR`, enforces `DOCS_REQUIRED=1` and `DOCS_ALLOWED_PROFILES` (`release,release-fast` by default), fails closed on skipped tests |
| `just verify` | Root and `/ariadyne-ui` smoke, SSR hydration and gallery-backed release regressions including Composition menu clipping. Requires zero skips. Defaults to `release` and `--resume` (`--profile=release\|release-fast`, rejects `dev-web`). `--fresh` or `--no-resume` reruns all stages while allowing verified bundle reuse |
| `just wasm-budget` | Build minimal primitives, core and LoginBlock consumers separately. Report raw and gzip -9 release sizes for Wasm and CSS, plus Wasm after `-Oz` when available. Use `--require-wasm-opt` to require optimization, `--json` for data or `--dry-run` to list builds without measuring |
| `just parity button` | Compare with upstream in a browser. `--state=hover` runs one state, `--skip-build` reuses the last build |
| `just integrate <sha>...` | Cherry-pick component commits, auto-regenerating generated-only conflicts |
| `just mirror <cmd>` | Run a command in a short Btrfs mirror with bounded LRU cache retention and per-mirror locking (`--status`, `--no-sync`, `--prune-target`, `--clean`) |

**Bundles and reuse.** Bundles live under `target/bundles/{apps,sites}/.../<profile>/<slug>/public/` by base path or specimen selection. Keep the sibling `provenance.json` private. Valid Cargo `.d` dep-info narrows the Rust sources hashed per app. Missing, stale, incomplete or ambiguous records fall back to broad source hashing. Local consumers reject invalid manifests, stale inputs, missing indexes, mismatched Wasm hashes and wrong profiles, paths or worktrees. Unchanged sites need no repackaging. Host-only or embed-only edits rebuild the affected app and site. The gallery builds separately on request.

## Rules

1. **Upstream is the specification.** Read the component's TSX, CSS, helpers and tests before writing Rust. If the port and upstream disagree, the port is wrong unless a decision in the plan says otherwise.
2. **Port in order.** Lowest phase, then lowest wave. Never stub a dependency to get ahead.
3. **Wrap `dioxus-primitives`, never fork it.** Check the pinned source, not memory: `~/.cargo/git/checkouts/components-*/8db95e8`.
4. **Never edit generated files:** `assets/ariadyne*.css`, `docs/INVENTORY.md`, generated icons. The only hand-edited field in `docs/inventory.json` is `note`.
5. **Look up Dioxus APIs before using them.** This is 0.7.10. Much online material covers 0.5, 0.6 or 0.8 pre-releases.
6. **Do not mark a component done** until every point below holds. Say what you did not verify.
7. **Worker vs. coordinator verification.** Follow [docs/DEVELOPER_WORKFLOW.md](docs/DEVELOPER_WORKFLOW.md). Workers iterate with focused checks (`just quick <component>`, `just dev <name> --smoke`, `just smoke <component>`, or targeted `node --test`) and never run concurrent builds or benchmarks. The coordinator owns shared builds, serial benchmarks, `just wasm-budget` and full pre-commit/release gates (`just check`, `just check-features`, `just check-snippets`, `just verify`).

## Done

- The public names match the inventory's `exports`, or the module doc says what was dropped and why.
- The markup test covers roles, ARIA, state attributes and caller overrides.
- The gallery shows every variant, size and state.
- `just parity <name>` passes in light and dark.
- Keyboard, focus and reduced motion were tried in a real browser.
- `just check` passes.

## Git

- Work on a branch per phase, such as `phase-1-engine`. Fast-forward `main` when the phase meets its exit criteria.
- One component per commit, including its styles, test, gallery section and status: `button: port with morph and press motion`. Engine changes get their own commit.
- `origin` is `https://github.com/runinit/ariadyne-ui.git`; do not push or modify `main` unless asked.

## Gotchas

- A `false` boolean on a `data-*` attribute renders as `"false"`. See the Markup section of the standards.
- `merge_attributes` replaces `style` strings, clears properties set on their own, and lets caller `Option<&str>` = `None` overwrite base `class`. `attributes::merge` joins styles and preserves base `class`/`style` on `None`; always use it.
- For ad-hoc Chromium scripts, import `launchBrowser` and `serveDir` from `./tools/browser.mjs` (never bare `playwright`); prefer `just docs-smoke` for docs-site verification.
- `asset!` rejects paths outside the crate, including `OUT_DIR`, and hashes file names unless told not to. CSS can only refer to files that keep their name; see `src/styles.rs`.
- Cascade layers put unlayered application CSS above ours. That is intended.
- Headless Chromium and `dx` need to run outside a restrictive command sandbox.
- `dx build` output in debug mode logs a failed `/_dioxus` WebSocket when served as static files. Harmless.
- Long git worktree paths exceed `manganis-core 0.7.10`'s 256-byte `ConstStr` limit (`E0080`); run builds in a short Btrfs reflink mirror under `/home/chris/.cache/cojeev/` via `just mirror` (bounded LRU cache retention and safe per-mirror locking; use `--status`, `--no-sync`, `--prune-target`, and `--clean` to inspect or reclaim disk).
- Batch parallel integration with `just integrate <sha>...` and parity with `just parity <a b c...>` (builds once). Native recipes use standardized compiler flags matching default local LLD so Cargo fingerprints stay unified across `just check`, `check-features`, `check-snippets`, `quick`, and plain `cargo` (compatible with `sccache`).

## Skills

In `.agents/skills` (also linked at `.claude/skills`):

| Skill | Use |
| --- | --- |
| `port-component` | The steps for porting one component. Start here |
| `dioxus-knowledge-patch` | Dioxus API changes by version. Ignore entries marked 0.8 or prerelease |
| `rust-best-practices` | Rust idioms and review |
| `accessibility` | WCAG 2.2 checks |

This file, the plan and the standards override a skill when they conflict.
