use ariadyne_ui::ui::CodeComparison;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let before = "fn delay(attempt: u32) -> u32 {\n    100 * attempt\n}";
    let after = "fn delay(attempt: u32) -> u32 {\n    let capped = attempt.min(6);\n    100 * (1 << capped)\n}";
    rsx! {
        div { style: "display:grid;gap:var(--s-4);width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            CodeComparison {
                label: "retry.rs",
                before: before,
                after: after,
            }
            CodeComparison {
                label: "New route",
                before: "",
                after: "/reports/2026/quarterly/comparisons/departmental-breakdown/index.html\n",
            }
            CodeComparison { label: "Unchanged", before: "ready", after: "ready" }
            CodeComparison { label: "Empty", before: "", after: "" }
        }
    }
}
