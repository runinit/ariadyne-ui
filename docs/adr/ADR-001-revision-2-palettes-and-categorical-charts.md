# ADR-001: Adopt Revision 2 palettes and categorical charts across all 8 built-in presets

**Status:** Accepted
**Date:** 2027-01-01
**Touches:** `crates/ariadyne-foundation/src/theme/presets.rs`, `crates/ariadyne-foundation/src/theme/resolve.rs`, `crates/ariadyne-ui/styles/tokens.css`, `crates/ariadyne-ui/tests/tiers/primitives/theme_tokens_drift.rs`, `apps/docs/src/workflows/mod.rs`

## Context

Earlier port decision D18 (`docs/PLAN.md`) kept the original six Cojeev palettes and Paper defaults as visual references while adding Rosé Pine (Dawn / Main / Moon) for eight built-in presets total (`paper`, `tide`, `grove`, `clay`, `orchid`, `graphite`, `rose-pine`, `rose-pine-moon`). Simulated color-vision-deficiency (Machado severity 1) evaluation showed tight categorical series collisions on Clay (`0.016` deuteranopia) and Orchid (`0.014` deuteranopia), uneven visual weight across `C1–C5` when `C5` defaulted to neutral ink, weak dark card surface separation on Rosé Pine/Moon (`ΔL 0.028`), and incomplete palette switcher coverage in `/workflows`.

## Decision

Adopt the full Revision 2 palette and categorical chart update (Option B) across all 8 built-in presets in both light and dark modes (implemented in commits `7c695375` and `35e410fe`), superseding D18's "six palettes and Paper defaults" constraint for chart and palette values:

- Keep `paper` as the default preset and preserve Cojeev and Rosé Pine MIT notices plus existing expected contrast diagnostics (3 lifted Dawn accent fills for 78% Bento hints; preferred text saturation on dark Tide, Grove, and Moon).
- Set per-mode Revision 2 opaque sRGB categorical overrides (`--chart-1` through `--chart-5`) across all 16 preset×mode outputs, treating `C5` as an equal peer series rather than neutral ink.
- Adopt theme-identity decorative accents on the 5 re-accented Cojeev presets (`tide`, `grove`, `clay`, `orchid`, `graphite`), light-mode teal `--chart-positive` shifts, and elevated dark card `--v-paper` on Rosé Pine (`#242234`) and Rosé Pine Moon (`#302d45`).
- Explicitly pin baseline `SemanticSeeds`, `ChartPaletteSpec.sequential`, and `ChartPaletteSpec.diverging` so `--status-*`, `--v-market-*`, `--v-exec-*`, and non-categorical chart scales remain independent of decorative accents, categorical overrides, and dark card shifts.
- Sync Paper chart tokens in `crates/ariadyne-ui/styles/tokens.css`, regenerate CSS bundles, guard all 16 outputs in `theme_tokens_drift.rs` and `tier_charts`, and expose all 8 built-in presets in `/workflows` (`apps/docs/src/workflows/mod.rs`).

## Ruled out

- **Clay-and-Orchid-only scope (Wave 1):** Rejected as the final state because the user directed completing the full Revision 2 handoff across all 8 built-in presets.
- **Revision 1 high-separation candidates (`colour-candidates` v1):** Ruled out because wider lightness spread gave individual chart series disproportionate visual weight.
- **Leaving `SemanticSeeds`, `sequential`, or `diverging` unpinned:** Ruled out because `resolve.rs` derives sequential ramps from `(paper, cat[1])`, diverging positive from `chart_pos`, and status/market/execution tokens from `accents` via `default_semantics()`.
- **Relaxing global WCAG contrast targets to clear preferred-saturation diagnostics:** Ruled out to preserve hard WCAG 2.2 minimums across all contrast stops.

## Consequences

- All 16 preset×mode outputs clear WCAG minimums across contrast stops `[0, 30, 60, 80, 100]` and improve deuteranopia separation well above the `0.035` warning boundary.
- Accepted minor tradeoffs: `paper/light` normal minimum pair distance shifts `0.1254 → 0.1236`; `rose-pine-moon/dark` simulated protanopia shifts `0.0995 → 0.0862`; light-mode `--v-beige` inset track contrast sits at `2.57–2.86:1` (up from `1.15–1.51:1`).
- Any future change to `presets.rs`, `resolve.rs`, or `tokens.css` must keep `theme_tokens_drift.rs` and regenerated `assets/ariadyne*.css` synchronized.
