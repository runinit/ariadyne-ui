# Architecture Decision Records

This directory holds architecture decision records (ADRs) for `ariadyne-ui`. Earlier port decisions `D1–D21` remain in [docs/PLAN.md](../PLAN.md); new or superseding decisions live here.

## Format

One file per decision, named `ADR-NNN-<slug>.md` in sequence:

```markdown
# ADR-NNN: <Title>

**Status:** Proposed | Accepted | Superseded by ADR-NNN
**Date:** YYYY-MM-DD
**Touches:** `path/one`, `dir/`

## Context
## Decision
## Ruled out
## Consequences
```

- `**Touches:**` lists repository-relative files, directories, or globs governed by the decision.
- Never edit an accepted record in place; add a new superseding record and update the old record's `**Status:**` to `Superseded by ADR-NNN`. Path anchor updates and typo or link fixes may be made in place.

## Index

- [ADR-001: Adopt Revision 2 palettes and categorical charts across all 8 built-in presets](ADR-001-revision-2-palettes-and-categorical-charts.md)
- [ADR-002: Split monolithic `ariadyne-ui` into acyclic feature-free internal tier subcrates](ADR-002-internal-tier-subcrates.md)
- [ADR-003: Drop `dioxus-primitives` and remove upstream parity tooling](ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md)
- [ADR-004: Opt-in feature-tier crates excluded from default bundles](ADR-004-opt-in-feature-tier-crates.md)
