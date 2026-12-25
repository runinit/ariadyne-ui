//! Every ported component on one page. Section ids match upstream component names.

use cojeev_ui::{
    CojeevStyles,
    ui::{Separator, SeparatorOrientation},
};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut dark = use_signal(|| false);
    use_effect(move || {
        let mode = if dark() { "dark" } else { "light" };
        document::eval(&format!("document.documentElement.dataset.mode = '{mode}'"));
    });
    rsx! {
        CojeevStyles {}
        main { padding: "var(--s-8)",
            button { onclick: move |_| dark.toggle(), "Toggle theme" }
            Specimen { name: "separator",
                Separator {}
                div { display: "flex", height: "40px",
                    "Left"
                    Separator { orientation: SeparatorOrientation::Vertical }
                    "Right"
                }
            }
        }
    }
}

#[component]
fn Specimen(name: &'static str, children: Element) -> Element {
    rsx! {
        section { id: name,
            h2 { {name} }
            {children}
        }
    }
}
