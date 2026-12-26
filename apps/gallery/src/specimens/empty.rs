use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px;width:100%;min-width:0",
                Empty {
                    EmptyTitle { "Room for your first idea" }
                    EmptyDescription { "Add a note to start collecting what matters." }
                }
                Empty { class: "v-card",
                    EmptyTitle { "Saved as a card" }
                    EmptyDescription { "Combines empty spacing with the card surface." }
                    Button { id: "empty-action", size: ButtonSize::Sm, "Create a note" }
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px;width:100%;min-width:0",
                EmptyState {
                    EmptyStateTitle { "Default" }
                    EmptyStateDescription { "Nothing has been saved here yet." }
                }
                EmptyState { variant: EmptyStateVariant::Partial,
                    EmptyStateTitle { "Partial" }
                    EmptyStateDescription { "Some notes are still loading." }
                }
                EmptyState { variant: EmptyStateVariant::Error,
                    EmptyStateTitle { "Error" }
                    EmptyStateDescription { "Could not load notes right now." }
                }
                EmptyState { variant: EmptyStateVariant::Filtered,
                    EmptyStateTitle { "Filtered" }
                    EmptyStateDescription { "Try another search." }
                }
            }
        }
    }
}
