# Phase 9 · Performance, Foundations & Blocks

**Status (2026-12-29)** — The Phase 9.2A–9.2F performance improvements are verified locally on `phase-9-1-performance-baseline` and ready to merge to `main`. Further work is reorganized into **three clean library tracks** plus a separate non-blocking docs track.

ARIADYNE is an independent Rust and Dioxus design system. Cojeev provides the visual and behavioural baseline while we evolve toward idiomatic Rust APIs, fast runtime rendering, extensible theming, and clean geometry. Preserve attribution, familiar defaults, and full-fidelity motion.

[Decisions D17–D20](PLAN.md#decisions) set the architectural direction. Historical Phase 9.1–9.2F benchmark notes live in [PERFORMANCE.md](PERFORMANCE.md). Keep the generated [inventory](INVENTORY.md) focused on upstream.

---

## Completed performance foundation (9.2A–9.2F)

Ready to land on `main` and deploy:

- **Overlay & menu overhaul (`crates/ariadyne-ui`):** Replaced whole-document `body { pointer-events: none }` with a ref-counted transparent shield; eliminated forced layouts in overlay positioning; fixed touch double-tap/swallowed taps, focus scroll-jumps, closing-wrapper passthrough, and short-viewport Select scroll-arrow clipping; eliminated post-settle idle rAF loops (**0 rAF/s** when idle). Desktop warm Select dropped **48 → 24 ms** and 4× CPU Select p95 dropped **608 → 136 ms**.
- **Morph resting & scroll caching (`crates/ariadyne-ui`):** Preserved live morph identity across repaints, skipped redundant rest/offscreen recomputes and stationary rect reads (500-host single-active frame p95 **32.8 → ~1.0 ms**), invalidated cached positions on sibling moves, and reused unchanged resting outlines across scroll (500-host scroll draw **28.95 → 0.10 ms**).
- **Docs startup & navigation (`apps/docs`, `apps/docs-embed`):** Deferred offscreen companion gallery iframes (`-15` to `-17 MiB` Wasm memory on load, primary ready `2.6–2.8 s → ~1.0 s`); linked static `<head>` embed CSS with shared host font URLs (`-307 KB` cold transfer); kept one persistent primary preview iframe across compatible component switches (Firefox p95 route switch `302 → 158 ms`, Chromium `245 → 169 ms`); reset route scroll immediately instead of smooth-scrolling from the footer (`1,360 → 150 ms`); deferred 583 hidden desktop-nav nodes on mobile viewports; stabilized sidebar entries (20-cycle host Wasm growth `4.3 → 1.1 MB`) and shrank detached Assembly canvases to `1×1` on unmount.

---

## Three-track roadmap

Merge each track to `main` in small batches instead of accumulating mega-branches.

| Track | Scope | Target outcome |
| --- | --- | --- |
| **Track 1** | [Active motion and rendering](#track-1--active-motion-and-rendering) (`crates/ariadyne-ui`) | Eliminate active-animation / morph stutter on mobile Firefox and modest hardware |
| **Track 2** | [Themes, surfaces and density](#track-2--themes-surfaces-and-density) (`crates/ariadyne-ui`) | Independent scoped theme resolver, custom palettes, explicit surface geometry, independent density & motion |
| **Track 3** | [Reference blocks, API polish and release](#track-3--reference-blocks-api-polish-and-release) | Four real workflows built once on Track 2 foundations, reusable blocks, idiomatic Rust/Dioxus APIs, release checks |
| **Docs (Parallel)** | [Docs-site track](#docs-site-track-non-blocking) (`apps/docs`, `apps/docs-embed`) | Delivery and UX polish for the docs site; never blocks library tracks |

---

## Track 1 · Active motion and rendering

**Goal:** Make active morphs and animated overlays consistently snappy on modest hardware and Firefox Android while keeping Full motion as the default.

1. **Separate static contour geometry from active deformation.**
   - Split a control's responsibilities cleanly: **geometry** (shape, corners, dimensions, base contour), **appearance** (paint/fill/stroke), **motion** (active springs/displacement), and **rendering** (minimum DOM/SVG writes).
   - Recalculate base geometry only when size, corners, direction, font, or layout changes—never on colour-only edits or unchanged frames.
   - Give each cached measurement/contour clear invalidation rules (including CSS-only moves where needed) without scheduling idle work.
2. **Adopt the proven fast path serialization & scratch reuse.**
   - Re-land the fast SVG path serializer (previously measured **5.5× faster**, `6.89 → 1.25 ms/tick`, with `29,500/29,500` identical paths) and reuse per-body scratch buffers instead of cloning path/point buffers every tick.
3. **Cut per-frame overlay style recalculations.**
   - Audit [Select](../crates/ariadyne-ui/src/ui/select.rs), [flow presence](../crates/ariadyne-ui/src/motion/browser/flow_presence.rs), and [flow groups](../crates/ariadyne-ui/src/motion/browser/flow_group.rs) so active enter/exit/highlight motion avoids mutating inherited custom properties across 100+ descendants every frame, preferring compositor-friendly transforms/opacity where possible.
4. **Validate simply.**
   - Run `just check`, affected parity, `just perf-test`, one fast before/after check on dense active morphs and animated menus, and a real preview check on Firefox Android (Galaxy S24 Ultra). Keep full fidelity by default; only consider an opt-in lighter decoration mode if real phone testing still shows a clear GPU/raster bottleneck.

---

## Track 2 · Themes, surfaces and density

Keep one crate, plain layered CSS, Rust geometry, the pinned primitives where they fit, and Rust-owned browser rendering. No React, Tailwind, or JS build for consuming apps.

### Colour, generation and scope

1. **Data-driven themes, not a closed enum.** Separate authored palette definitions from resolved theme roles, the Dioxus subtree scope inheriting them, and application storage. Applications supply validated Rust themes without editing a library enum. Keep Paper and Tide defaults intact and add Rosé Pine (Dawn for light; main/Moon for dark) with pinned source colours and attribution.
2. **Pure Rust role resolution with contrast diagnostics.** Resolve surfaces, readable text, action face/foreground pairs, edges, focus, statuses, and independent semantic/chart roles (categorical series, sequential/diverging scales, positive/negative/neutral). Distinguish unreachable preferred contrast from hard WCAG 2.2 minimum failures (4.5:1 text, 3:1 required graphical boundaries) on final composited colours; reject invalid overrides explicitly instead of silently clamping malformed channels.
3. **Migrate chart marks off decorative accents.** Update [chart geometry](../crates/ariadyne-ui/src/ui/chart_geometry.rs) and chart consumers together so series identity, tooltips, legends, and inactive opacities read dedicated chart roles.
4. **Scoped inheritance, portals & SSR hydration.** Resolve each scope from explicit local choices plus inherited defaults without clobbering sibling scopes or rebuilding subtrees (editing fields, open overlays, and selections survive live theme/mode switches). Bridge effective presentation across top-layer portals and docs host/embed messaging via a typed message. Keep SSR deterministic and restore browser-only preferences cleanly without hydration mismatches.
5. **Versioned preference storage.** Store compact choices (variant IDs by mode, contrast, explicit preferences)—never resolved token maps or generated paths—and support migrating legacy `cojeev-appearance` values or opting out of storage entirely.

### Surfaces, shapes and density

Keep three geometric concerns separate, built directly on Track 1's geometry layer:

| Kind | Source of truth | Derived work |
| --- | --- | --- |
| Decorative | Authored equation or canonical path ([shapes.rs](../crates/ariadyne-ui/src/motion/shapes.rs)) | Signature contours, morphs, export, WebGL extrusion |
| Interactive | Native control, semantic state, logical corners & treatment | Face, content-safe clearance, rectangular hit bounds, unclipped focus ring, press feedback |
| Layout | Validated Bento rectangles, tile identity, adjacency & seed ([bento_grid.rs](../crates/ariadyne-ui/src/ui/bento_grid.rs)) | Shared reversed seams, bounds, clearance, keyboard/tap editing |

- **Surface agreement:** Distinguish an explicit square corner from an unspecified radius across morph outlines ([morph.rs](../crates/ariadyne-ui/src/motion/browser/morph.rs)) and travelling group layers ([flow_group.rs](../crates/ariadyne-ui/src/motion/browser/flow_group.rs)). Preserve deliberate component indicator treatments (e.g. Notebook/Underline tabs).
- **Cut & asymmetric corners:** Start with a rigid non-interactive face, stable rectangular native hit bounds, conservative content padding, RTL mirroring, small-size clamping, unclipped focus rings, and 44 px touch targets.
- **Independent presets:** Compose colour theme, density (standard/compact), surface geometry, typography, and motion independently—changing one preserves the others and never resets drafts, focus, or navigation history.

---

## Track 3 · Reference blocks, API polish and release

Build the four reference workflows **once** directly on top of Track 2's theme and surface foundations so real consumer code drives the final Rust API before extraction.

| Block | Workflow & ownership |
| --- | --- |
| **Standard dashboard** | Responsive nav, summary cards, chart + table alternative, filterable rows with stable IDs and per-row action menus. Live batch updates preserve open menus, selection, focus, and scroll. |
| **Login** | Labelled identifier/password, reveal toggle, native form submission, autocomplete, validation, pending state, error focus, retry. Caller owns auth; never persist passwords. |
| **Order** | Item selection, quantity, unit price, exact application-owned scaled totals (keeping raw draft text separate from committed value), review, edit, duplicate-submit guard. |
| **Multi-step form** | Contact/address fields, selects, dates, optional steps, review and error summary. Draft lives above transient panels so back/validation/theme/density changes preserve progress. |

### Extraction, Rust API policy & release readiness

- **Extract reusable blocks** from the four working apps with replaceable slots, icons, callbacks, and minimal Cargo feature requirements (login and ordinary forms require neither charts nor WebGL).
- **Idiomatic Rust & Dioxus 0.7 APIs:** Break legacy upstream spellings whenever a clearer Rust type eliminates ambiguity, duplicate state, invalid prop combinations, or runtime overhead. Use enums for closed choices, checked constructors for invariants, composition for open-ended content, narrow reactive subscriptions, and explicit migration notes for every break.
- **Release readiness:** Verify SSR + real browser hydration, keyboard/touch/screen-reader flows, clean external Dioxus consumer builds (minimal and customized), raw/compressed CSS + Wasm budgets per feature tier, Cojeev attribution/licences, and the D1 crates.io vs pinned-Git publishing decision.

---

## Docs-site track (Non-blocking)

Docs-only work (`apps/docs` and `apps/docs-embed`) stays decoupled from library releases:
- Keep the single persistent primary preview, shared font URLs, deferred companion gallery, and prompt route scroll reset protected by `just docs-smoke` and `just perf-test`.
- Investigate smaller initial docs transfers or selective embed splitting only when it yields a clear net win across deep links and repeat visits—never as a gate on `ariadyne-ui`.

---

## Verification & shipping rules

1. **Standard check before every commit:** `just check` (fmt, CSS check, native + wasm32 Clippy, tests, zero-warning rustdoc). Run `just check-features` whenever touching Cargo features or crate modules, `just docs-smoke` and `just perf-test` when touching overlays, motion, or docs.
2. **One fast check for perf changes — no diagnostic paralysis:** Verify performance edits with one fast, focused before/after check on the target path plus real hardware testing (e.g. Firefox on Android). Do not build multi-hour synthetic benchmark suites unless debugging a specific, reproducible regression.
3. **Keep clear CPU/memory wins:** Retain optimizations that clearly cut compute, allocations, or transfer size unless they cause a reproducible correctness, visual, or UX regression—do not revert clear wins over noisy single-metric emulation variance.
4. **Ship in small batches:** Merge each completed track to `main` cleanly rather than stacking dozens of unmerged commits across phases.

**Defer** — Large palette packs, named theme collections, a universal path compiler, new 3D dependencies, a component schema compiler, and automatic quality downgrading without physical-device evidence.
