# ariadyne-ui

A Rust port of [cojeev-ui](https://github.com/luv-jeri/cojeev-ui) for [Dioxus](https://dioxuslabs.com): organic shapes, purposeful motion and accessible controls, with no React or Tailwind.

All 172 of 172 components ported (Phases 0–8 done), plus data-driven themes (`ariadyne_ui::theme`), cut/asymmetric surfaces (`ariadyne_ui::surface`), and reusable workflow preset blocks (`ariadyne_ui::blocks`). Explore the **[live documentation site](https://runinit.github.io/ariadyne-ui/)**, or see the [API migration guide](docs/API_MIGRATION.md), [inventory](docs/INVENTORY.md) for component status, [plan](docs/PLAN.md) for architectural decisions, and [roadmap](docs/ROADMAP.md) for site & CI architecture.

> **Distribution status (D1):** `ariadyne-ui` keeps `publish = false` while `dioxus-primitives` is pinned to the `DioxusLabs/components` `v0.7` branch (`rev = 8db95e8d`) because crates.io only hosts a `0.0.0` placeholder for `dioxus-primitives`. Use the Git dependency below until Dioxus 0.8 and a published `dioxus-primitives` release are available.

```toml
[dependencies]
ariadyne-ui = { git = "https://github.com/runinit/ariadyne-ui", branch = "main" }
dioxus = { version = "=0.7.10", default-features = false, features = ["web"] }
```

> **Version note:** Track `branch = "main"` (or pin a commit `rev`) to include `ariadyne_ui::theme`, `ariadyne_ui::surface`, and `ariadyne_ui::blocks`. The `v0.1.0` tag (`6cf8ec5`) is the initial Phase 8 port snapshot predating those modules.

```rust
use ariadyne_ui::{
    AriadyneStyles,
    ui::{Button, ButtonType, ButtonVariant, Separator},
};
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        AriadyneStyles {}
        Separator {}
        form {
            Button {
                variant: ButtonVariant::Accent,
                r#type: ButtonType::Submit,
                "Save"
            }
        }
    }
}
```

### Cargo feature tiers & tiered CSS bundles

Mount `AriadyneStyles {}` once. It automatically loads only the enabled tier stylesheets, including dependencies, in cascade order. The default `full` feature combines them into one file. To opt in individually, set `default-features = false`. If you previously relied on an overlay, chart, effect or WebGL feature to bring in organisms, enable `organisms` or `core` explicitly.

Reusable workflow preset blocks in `ariadyne_ui::blocks` (`login`, `form_wizard`, `order`, and `dashboard`) are included in `primitives` with no dependency on `overlays`, `charts`, or `webgl`.

| Feature | Components included | Stylesheets loaded by `AriadyneStyles {}` |
| --- | --- | --- |
| `primitives` | Controls, forms, layout, typography, cards, basic tables, and `ariadyne_ui::blocks` | `ariadyne-primitives.css` |
| `organisms` | Primitives plus composed components such as data tables, trees and dashboards | Primitives + `ariadyne-organisms.css` |
| `core` | Existing combination of primitives and organisms | Same as `organisms` |
| `overlays` | Primitives plus dialogs, menus, popovers, tooltips and toasts | Primitives + `ariadyne-overlays.css` |
| `charts` | Overlays plus area, bar, line, pie, radar and radial charts | Primitives + overlays + `ariadyne-charts.css` |
| `effects` | Primitives plus Canvas 2D, SVG, pointer and text effects | Primitives + `ariadyne-effects.css` |
| `webgl` | Overlays and effects plus WebGL2 shader fields, sculptures and preview | Primitives + overlays + effects + `ariadyne-webgl.css` |
| `full` *(default)* | All 172 components | `ariadyne.css` |

Set `data-mode="dark"` on the `<html>` element for dark mode, or isolate subtrees with `ThemeScope`.

## Develop

You need Rust, [just](https://just.systems), Python 3, and the Dioxus CLI (`dx`) matching the `dioxus` version in `Cargo.lock` (currently 0.7.10). Porting also uses Node.js.

```sh
just upstream        # fetch the pinned React source
just gallery         # serve every component
just check           # run before each commit
just doc             # zero-warning rustdoc across the workspace
just docs-build      # build and optimize both static docs bundles
just check-features  # verify all Cargo feature tiers on native + wasm32
```

See [docs/DEVELOPER_WORKFLOW.md](docs/DEVELOPER_WORKFLOW.md) and [docs/CODING_STANDARDS.md](docs/CODING_STANDARDS.md) for the development workflow and coding standards.

## Licence

MIT, like the original Cojeev UI. Copyright and third-party notices (including Cojeev UI, Rosé Pine, Lucide/Feather, ThreeUI, and Tailwind CSS preflight) are in [LICENSE](LICENSE) and [NOTICES.txt](NOTICES.txt). DM Sans and Bricolage Grotesque keep their SIL Open Font Licences, stored beside the fonts.