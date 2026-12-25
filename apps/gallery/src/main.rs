//! Every ported component on one page. Section ids match upstream component names.
//!
//! `/?only=button&mode=dark` shows one specimen and nothing else; `just parity` compares that page
//! with upstream.

mod parity;
mod specimens;

use cojeev_ui::CojeevStyles;
use dioxus::prelude::*;
use specimens::Specimen;

fn main() {
    // Before the first render, or everything would start with a transition out of the light theme.
    parity::set_mode(starts_dark());
    dioxus::launch(App);
}

fn starts_dark() -> bool {
    parity::query("mode").as_deref() == Some("dark")
}

#[component]
fn App() -> Element {
    let only = use_hook(|| parity::query("only"));
    let mut dark = use_signal(starts_dark);
    rsx! {
        CojeevStyles {}
        main { padding: "var(--s-8)",
            if let Some(name) = only {
                section { id: "{name}", Specimen { name: name.clone() } }
            } else {
                button {
                    onclick: move |_| {
                        dark.toggle();
                        parity::set_mode(dark());
                    },
                    "Toggle theme"
                }
                for name in specimens::NAMES {
                    section { key: "{name}", id: "{name}",
                        h2 { "{name}" }
                        Specimen { name: name.to_string() }
                    }
                }
            }
        }
    }
}
