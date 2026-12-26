use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            Marker { id: "marker-default",
                Icon { icon: icons::CHECK }
                "Updated a moment ago"
            }
            Marker { id: "marker-ok", variant: MarkerVariant::Ok,
                Icon { icon: icons::CHECK }
                "All changes saved"
            }
            Marker { id: "marker-danger", variant: MarkerVariant::Danger,
                Icon { icon: icons::CHECK }
                "Connection needs attention"
            }
            Marker { id: "marker-text", "Today" }
            Marker {
                id: "marker-as-p",
                variant: MarkerVariant::Ok,
                r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                "Saved as paragraph"
            }
            Marker {
                id: "marker-long",
                "Synced earlier today across three workspaces"
            }
        }
    }
}
