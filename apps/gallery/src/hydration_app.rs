//! Identical initial component tree for the native renderer and the hydrating client.

use crate::specimens::{button, login_block, select};
use ariadyne_ui::{
    AriadyneStyles,
    ui::{Input, Label},
};
use dioxus::prelude::*;

#[component]
pub(crate) fn HydrationApp() -> Element {
    let hydrated = use_signal(|| false);
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let mut hydrated = hydrated;
        hydrated.set(true);
    });

    rsx! {
        div {
            id: "hydration-root",
            "data-hydrated": if hydrated() { "true" } else { "false" },
            style: "display:grid;grid-template-columns:minmax(0,1fr);gap:24px;padding:16px",
            AriadyneStyles {}
            section { id: "hydrate-button-section", button::Specimen {} }
            section { id: "hydrate-select-section", select::Specimen {} }
            section { id: "hydrate-input-section",
                Label { r#for: "hydrate-input", "Draft note" }
                Input { id: "hydrate-input", default_value: "draft-0" }
            }
            section { id: "hydrate-login-section", login_block::Specimen {} }
        }
    }
}
