use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let example = "const label: string = \"Save note\";\nreturn <Button onClick={onSave}>{label}</Button>;";
    let settings = r#"{"wrap": true, "limit": 24}"#;
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            CodeBlock { id: "source", title: "save.tsx", language: "tsx", code: example, pattern: PatternBackgroundVariant::Dots }
            CodeBlock { variant: CodeBlockVariant::Terminal, language: "sh", code: "echo \"$HOME\" && git status", wrap: true, copy_label: "Copy command" }
            CodeBlock { embedded: true, language: "json", code: settings, wrap: true }
            div { style: "display:flex;gap:8px;flex-wrap:wrap",
                CopyButton { id: "copy", code: "echo hi" }
                CopyButton { disabled: true, code: "", variant: ButtonVariant::Outline, size: ButtonSize::Default, "Disabled" }
            }
        }
    }
}
