//! Reusable copyable code block for Rust/RSX snippets.

use ariadyne_ui::ui::{
    AnimatedIcon, Button, ButtonSize, ButtonVariant, Card, CardVariant, IconSize, icons,
};
use dioxus::prelude::*;

/// Renders a monospace code block with a header label and clipboard copy button.
#[component]
pub(crate) fn CodePanel(
    /// Language or filename shown in the header bar.
    #[props(into, default = "rust".to_string())]
    label: String,
    /// Raw source text to display and copy.
    #[props(into)]
    code: String,
) -> Element {
    let mut copied = use_signal(|| false);
    let to_copy = code.clone();

    rsx! {
        Card { variant: CardVariant::Default, class: "docs-code-panel",
            div { class: "docs-code-bar",
                span { "{label}" }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    aria_label: if copied() { "Copied code" } else { "Copy code" },
                    onclick: move |_| {
                        copy_text(&to_copy);
                        copied.set(true);
                    },
                    if copied() {
                        AnimatedIcon { icon: icons::CHECK, size: IconSize::Sm }
                        "Copied"
                    } else {
                        AnimatedIcon { icon: icons::COPY, size: IconSize::Sm }
                        "Copy"
                    }
                }
            }
            pre { class: "docs-code-pre",
                code { "{code}" }
            }
        }
    }
}

/// Writes `text` to the browser clipboard on wasm32 targets.
pub(crate) fn copy_text(_text: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            let clipboard = window.navigator().clipboard();
            let _ = clipboard.write_text(_text);
        }
    }
}
