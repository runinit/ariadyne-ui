use ariadyne_ui::ui::Meta;
#[allow(deprecated)]
use ariadyne_ui::ui::compact_dashboard::CompactDashboard;
use dioxus::prelude::*;

#[allow(deprecated)]
#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:440px;min-width:0;margin-inline:auto",
            Meta { "Historical sample · use WorkSidePanel for a compact task list." }
            CompactDashboard {}
        }
    }
}
