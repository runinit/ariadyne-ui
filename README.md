# ariadyne-ui (cojeev-dioxus)

A Rust port of [cojeev-ui](https://github.com/luv-jeri/cojeev-ui) for [Dioxus](https://dioxuslabs.com): organic shapes, purposeful motion and accessible controls, with no React or Tailwind.

42 of 172 components ported (Phases 0–2 done). See the [inventory](docs/INVENTORY.md) for component status, the [plan](docs/PLAN.md) for decisions, and the [roadmap](docs/ROADMAP.md) for upcoming waves and the planned pure-Rust/Dioxus live documentation site built and deployed via GitHub Actions and Pages.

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

Set `data-mode="dark"` on the `<html>` element for dark mode.

## Develop

You need Rust, [just](https://just.systems), Python 3, and the Dioxus CLI (`dx`) 0.7. Porting also uses Node.js.

```sh
just upstream   # fetch the pinned React source
just gallery    # serve every component
just check      # run before each commit
```

[AGENTS.md](AGENTS.md) is the working guide for people and coding agents.

## Licence

MIT, like the original. Copyright and third-party notices are in [LICENSE](LICENSE) and [NOTICES.txt](NOTICES.txt). DM Sans and Bricolage Grotesque keep their SIL Open Font Licences, stored beside the fonts.
