use ariadyne_ui::{
    blocks::{RecordSummary, SavedViewPicker},
    ui::{Button, ButtonSize},
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let views = use_signal(|| {
        vec![
            RecordSummary::new("all", "All teams"),
            RecordSummary::new("ops", "Operations"),
        ]
    });
    let mut current = use_signal(|| Some("all".to_string()));
    let mut stale = use_signal(|| Some("retired".to_string()));
    let mut requested = use_signal(|| "none".to_string());
    rsx! {
        div { style: "display:grid;gap:var(--s-4);min-width:0",
            form { id: "view-form",
                SavedViewPicker {
                    select_id: "view-normal", label: "Team view", views,
                    selected_id: current, on_select: move |id| current.set(Some(id)),
                    Button { id: "view-custom", size: ButtonSize::Lg, onclick: move |_| current.set(None), "Use custom filters" }
                }
            }
            SavedViewPicker {
                select_id: "view-stale", label: "Retired view", views,
                selected_id: stale, on_select: move |id| stale.set(Some(id)),
            }
            SavedViewPicker {
                select_id: "view-declined", label: "Changes declined", views,
                selected_id: Some("all".to_string()), on_select: move |id| requested.set(id),
                span { role: "status", "Requested " span { id: "view-request", "{requested}" } }
            }
            SavedViewPicker {
                select_id: "view-disabled", label: "Locked view", views,
                selected_id: Some("ops".to_string()), disabled: true, on_select: move |id| requested.set(id),
            }
            SavedViewPicker {
                select_id: "view-empty", label: "No views available", views: Vec::<RecordSummary>::new(),
                selected_id: None::<String>, on_select: move |id| requested.set(id),
            }
        }
    }
}
