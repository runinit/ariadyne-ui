use ariadyne_ui::ui::SearchHighlight;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:var(--s-3)",
            SearchHighlight { id: "search-highlight-matches", text: "Ops and DevOps", query: "ops" }
            SearchHighlight { id: "search-highlight-unicode", text: "Café [ops]", query: "fé [OPS]" }
            SearchHighlight { id: "search-highlight-empty", text: "No query", query: "" }
            SearchHighlight { id: "search-highlight-none", text: "No match", query: "missing" }
        }
    }
}
