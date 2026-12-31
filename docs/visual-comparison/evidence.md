# Shared component audit index

The [register](one-offs.md) preserves the original observations and the outcome of each finding.
The audit covered the intersection of both catalogs. Additional regression checks, evidence gaps
and overlapping systematic work were tracked separately from the 167 findings.

## What was checked

| Stage | Archived revision | Coverage |
|---|---|---|
| Original comparison | `0064240b` | Source of the finding IDs |
| Integrated start | `f3365c0a` | Initial register on `42094528`, including both systematic fixes. 128 page pairs, 1,145 states, 149 action steps |
| Full replay | `c2af48d6` | 128 page pairs, 1,170 states, 48 action sequences and 149 steps |
| Final layout pass | `c55c4c91` | Recaptured 11 changed pages. All 102 pages passed focused interaction checks and viewport checks at 1536 and 390 px |

Those revisions identify the original local runs. The full replay and final layout pass together supply
the paired evidence. For example, the last pass checked that Swapy artwork fills its cards after the
earlier comparison showed a fixed 100 px illustration. The final run also compiled 609 distinct Code
tab samples for WebAssembly, varying one control at a time.

## Locating the optional archive

Screenshots, manifests and logs stay outside Git. If you have the audit checkout, start in its
`docs/visual-comparison/` directory. Use the directory names below as paths relative to that location.

| Stage | Archive directory |
|---|---|
| Original | `runs/0064240b/` |
| Integrated start | `one-offs/f3365c0abbc30179b325ee37d4d9f30c6f128cc6-before-20261231T125228Z/` |
| Full replay | `one-offs/c2af48d647c59b73e64f46eb62dc46ae598e8b20-after-20261231T140915Z/` |
| Final layout pass | `one-offs/c55c4c91a058a0b6b54e44fb3cf969fc3cdda2a2-final-20261231T142907Z/` |

1. Search the original `one-offs.md` and the final `acceptance.md` for an ID such as `VC-258`.
   The final directory also contains machine-readable results in `acceptance.json`.
2. For a page such as `scroll-area`, open `scroll-area/README.md` in the original directory and
   `scroll-area/evidence.md` in the final directory. The latter links to the corresponding paired captures.
3. See the final `verification.md` for commands and logs, `controls.md` for separate checks and each
   comparison directory's `run.json` for build and browser details.
