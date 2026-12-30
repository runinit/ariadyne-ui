use ariadyne_ui::ui::{AppliedFilter, AppliedFilters, Button, ButtonSize};
use dioxus::prelude::*;

fn initial_filters() -> Vec<AppliedFilter> {
    vec![
        AppliedFilter::new("region", "Region: Europe"),
        AppliedFilter {
            disabled: true,
            ..AppliedFilter::new("policy", "Policy: Required")
        },
        AppliedFilter::new("team", "Team: International infrastructure and operations"),
        AppliedFilter::new("status", "Status: Active"),
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut filters = use_signal(initial_filters);
    let mut owner = use_signal(|| vec![AppliedFilter::new("owner", "Owner: Morgan")]);
    let mut requests = use_signal(|| 0usize);

    rsx! {
        div { style: "display:grid;gap:var(--s-3);min-width:0",
            Button {
                id: "filters-reset",
                style: "justify-self:start",
                size: ButtonSize::Lg,
                onclick: move |_| {
                    filters.set(initial_filters());
                    owner.set(vec![AppliedFilter::new("owner", "Owner: Morgan")]);
                    requests.set(0);
                },
                "Reset filters"
            }
            AppliedFilters {
                id: "filters-active",
                label: "Applied filters",
                items: filters,
                return_focus_id: "filters-reset",
                on_remove: move |id| filters.write().retain(|filter| filter.id != id),
                on_clear: move |_| filters.write().retain(|filter| filter.disabled),
            }
            p { "The owner stays in place until removal is approved." }
            AppliedFilters {
                id: "filters-deferred",
                label: "Owner filters",
                items: owner,
                return_focus_id: "filters-reset",
                on_remove: move |_| {
                    requests += 1;
                    owner.set(vec![AppliedFilter::new("owner", "Owner: Morgan (pending)")]);
                },
            }
            p { id: "filters-requests", role: "status", "Removal requests: {requests}" }
            if requests() > 0 && !owner.read().is_empty() {
                Button {
                    id: "filters-approve",
                    style: "justify-self:start",
                    size: ButtonSize::Lg,
                    onclick: move |_| owner.write().clear(),
                    "Approve removal"
                }
            }
            p { "Disabled filters" }
            AppliedFilters {
                id: "filters-disabled",
                label: "Disabled filters",
                items: initial_filters(),
                return_focus_id: "filters-reset",
                disabled: true,
                on_remove: |_| {},
                on_clear: |_| {},
            }
            p { "No filters applied" }
            AppliedFilters {
                id: "filters-empty",
                label: "Empty filters",
                items: Vec::<AppliedFilter>::new(),
                return_focus_id: "filters-reset",
                on_remove: |_| {},
            }
        }
    }
}
