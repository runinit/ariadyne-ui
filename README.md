# ariadyne-ui (cojeev-dioxus)

A Rust port of [cojeev-ui](https://github.com/luv-jeri/cojeev-ui) for [Dioxus](https://dioxuslabs.com): organic shapes, purposeful motion and accessible controls, with no React or Tailwind.

All 172 of 172 components ported (Phases 0–8 done). See the [inventory](docs/INVENTORY.md) for component status, the [plan](docs/PLAN.md) for architectural decisions, and the [roadmap](docs/ROADMAP.md) for the planned pure-Rust/Dioxus live documentation site built and deployed via GitHub Actions and Pages.

```rust
use ariadyne_ui::{AriadyneStyles, ui::Separator};
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        AriadyneStyles {}
        Separator {}
    }
}
```

### Cargo feature tiers & tiered CSS bundles

Default features enable `full`. Opt out with `default-features = false` and pick only the tiers you need (matching stylesheets keep CSS payload small):

| Feature | Components included | Stylesheet component |
| --- | --- | --- |
| `core` | Primitives, forms, layout, typography, cards, tables | `AriadyneCoreStyles` |
| `overlays` | Dialogs, menus, popovers, tooltips, combobox, command, toast (implies `core`) | `AriadyneOverlaysStyles` |
| `charts` | Area, bar, line, pie, radar, radial charts and tooltips (implies `core`, `overlays`) | `AriadyneChartsStyles` |
| `effects` | Canvas 2D / SVG / pointer / text motion effects and backgrounds (implies `core`) | `AriadyneEffectsStyles` |
| `webgl` | Pure-Rust WebGL2 shader fields, 3D sculptures and preview (implies `core`, `overlays`, `effects`) | `AriadyneStyles` |
| `full` *(default)* | All 172 components | `AriadyneStyles` |

Set `data-mode="dark"` on the `<html>` element for dark mode.

## Develop

You need Rust, [just](https://just.systems), Python 3, and the Dioxus CLI (`dx`) 0.7. Porting also uses Node.js.

```sh
just upstream        # fetch the pinned React source
just gallery         # serve every component
just check           # run before each commit
just check-features  # verify all Cargo feature tiers on native + wasm32
```

[AGENTS.md](AGENTS.md) is the working guide for people and coding agents.

## Licence

MIT, like the original. Copyright and third-party notices are in [LICENSE](LICENSE) and [NOTICES.txt](NOTICES.txt). DM Sans and Bricolage Grotesque keep their SIL Open Font Licences, stored beside the fonts.
