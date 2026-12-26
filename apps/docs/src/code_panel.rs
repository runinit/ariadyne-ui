//! Copyable source with clipboard success and failure feedback.
use ariadyne_ui::ui::CodeBlock;
use dioxus::prelude::*;

#[component]
pub(crate) fn CodePanel(
    #[props(default = "rust".to_string())] label: String,
    code: String,
) -> Element {
    let language = match label.as_str() {
        "Cargo.toml" => "toml",
        "terminal" | "shell" | "bash" => "bash",
        _ => "rust",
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
