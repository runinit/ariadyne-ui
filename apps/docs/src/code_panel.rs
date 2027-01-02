//! Copyable source with clipboard success and failure feedback.
use ariadyne_ui::ui::CodeBlock;
use dioxus::prelude::*;

#[component]
pub(crate) fn CodePanel(
    #[props(default = "rust".to_string())] label: String,
    code: String,
) -> Element {
    let language = if label == "Cargo.toml" {
        "toml"
    } else if matches!(label.as_str(), "terminal" | "shell" | "bash") {
        "bash"
    } else if label.ends_with(".css") {
        "css"
    } else if label.ends_with(".json") {
        "json"
    } else {
        "rust"
    };
    rsx! {
        CodeBlock {
            title: label,
            language: language.to_string(),
            code,
            wrap: true,
            class: "docs-code-panel",
        }
    }
}
