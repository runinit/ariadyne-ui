//! Identical initial component tree for the native renderer and the hydrating client.

use crate::specimens::{button, login_block, select};
use ariadyne_ui::{
    AriadyneStyles,
    blocks::{CapacityInspector, RecordSummary, RecordsWorkspace, SavedViewPicker},
    prelude::{
        Density, MotionPolicy, PresentationPreset, SurfaceStyle, ThemeScope, use_persisted_preset,
    },
    ui::{
        ActivityCalendar, AppliedFilter, AppliedFilters, BorderBeam, BulkAction, BulkActionBar,
        BulkActionRequest, BulkSelectAllCheckbox, BulkSelectableItem, BulkSelection, Button,
        CalendarDate, Card, CardSize, Checkbox, CheckboxState, CircuitBoard, CodeComparison,
        ColorField, Input, Label, Rating,
    },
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
            Expansion {}
        }
    }
}

fn hydrate_preset(id: &str) -> Option<PresentationPreset> {
    let base = PresentationPreset::default();
    match id {
        "ledger" => Some(
            base.with_density(Density::Compact)
                .with_surface(SurfaceStyle::square()),
        ),
        "quiet" => Some(
            base.with_motion(MotionPolicy::Reduced)
                .with_surface(SurfaceStyle::soft()),
        ),
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
fn search_draft() -> Option<String> {
    use web_sys::wasm_bindgen::JsCast;

    let input = web_sys::window()?
        .document()?
        .get_element_by_id("hydrate-resource-search")?
        .dyn_into::<web_sys::HtmlInputElement>()
        .ok()?;
    let text = input.value();
    (!text.is_empty()).then_some(text)
}

#[component]
fn Expansion() -> Element {
    let preset_a = use_persisted_preset("hydrate-a", hydrate_preset);
    let preset_b = use_persisted_preset("hydrate-b", hydrate_preset);
    let mut query = use_signal(String::new);
    let view = use_memo(move || match query.read().as_str() {
        "" => Some("all".to_string()),
        "ops" => Some("ops".to_string()),
        _ => None,
    });
    let filters = use_memo(move || {
        let text = query.read();
        if text.is_empty() {
            Vec::new()
        } else {
            vec![AppliedFilter::new("query", format!("Search: {text}"))]
        }
    });
    let mut selected_id = use_signal(|| Some("design".to_string()));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        if query.peek().is_empty()
            && let Some(text) = search_draft()
        {
            query.set(text);
        }
    });
    let select_view = use_callback(move |id: String| {
        // A pending search draft takes precedence over an early native view choice.
        #[cfg(target_arch = "wasm32")]
        if query.peek().is_empty() && search_draft().is_some() {
            return;
        }
        query.set(if id == "ops" {
            "ops".into()
        } else {
            String::new()
        });
    });

    rsx! {
        section {
            id: "hydrate-expansion-section",
            style: "display:grid;grid-template-columns:minmax(0,1fr);gap:16px;min-width:0",
            ThemeScope { id: "hydrate-preset-a", preset: preset_a.preset,
                output { id: "hydrate-preset-a-id",
                    {(preset_a.id)().unwrap_or_else(|| "inherit".to_string())}
                }
                Button {
                    id: "hydrate-preset-a-ledger",
                    onclick: move |_| preset_a.select.call(Some("ledger".to_string())),
                    "Ledger A"
                }
                Button {
                    id: "hydrate-preset-a-inherit",
                    onclick: move |_| preset_a.select.call(None),
                    "Inherit A"
                }
            }
            ThemeScope { id: "hydrate-preset-b", preset: preset_b.preset,
                output { id: "hydrate-preset-b-id",
                    {(preset_b.id)().unwrap_or_else(|| "inherit".to_string())}
                }
            }
            ColorField { id: "hydrate-color-a", label: "Accent A", default_value: "#265d83" }
            ColorField { id: "hydrate-color-b", label: "Accent B", default_value: "#20654a" }
            SavedViewPicker {
                select_id: "hydrate-view", label: "Team view",
                views: vec![RecordSummary::new("all", "All teams"), RecordSummary::new("ops", "Operations")],
                selected_id: view,
                on_select: select_view,
            }
            AppliedFilters {
                id: "hydrate-filters", label: "Team filters", items: filters,
                return_focus_id: "hydrate-resource-search",
                on_remove: move |_| query.set(String::new()),
            }
            RecordsWorkspace {
                id: "hydrate-records",
                title: "Teams",
                search_id: "hydrate-resource-search",
                records: vec![
                    RecordSummary::new("design", "Design Ops"),
                    RecordSummary::new("archive", "Café Archive"),
                ],
                query,
                on_query_change: move |value| query.set(value),
                selected_id,
                on_select: move |id| selected_id.set(Some(id)),
                CapacityInspector {
                    id: "hydrate-capacity",
                    title: "Team capacity",
                    label: "Storage used",
                    unit: "GB",
                    used: 72_u32,
                    limit: 100_u32,
                }
            }
            HydratedBulkSelection {}
            Rating {
                id: "hydrate-readonly-rating",
                label: "Hydrated score",
                default_value: 4,
                read_only: true,
            }
            ActivityCalendar {
                id: "hydrate-activity-calendar",
                label: "Hydrated builds".to_string(),
                start: CalendarDate { year: 2026, month: 6, day: 1 },
                counts: vec![2_u32, 5, 7, 4, 3, 0, 0, 1, 3, 8, 6, 4, 2, 0],
            }
            CodeComparison {
                id: "hydrate-code-comparison",
                label: "config.toml",
                before: "[build]\njobs = 2\ncache = true",
                after: "[build]\njobs = 4\ncache = true",
            }
            BorderBeam { id: "hydrate-border-beam", replay_key: 0_u64,
                Card { size: CardSize::Sm,
                    CircuitBoard {
                        id: "hydrate-circuit-board",
                        label: "Hydration route",
                        inputs: vec!["Build".to_string()],
                        hub: "Release".to_string(),
                        outputs: vec!["Live".to_string()],
                        replay_key: 0_u64,
                    }
                }
            }
        }
    }
}

#[component]
fn HydratedBulkSelection() -> Element {
    let mut selection = use_signal(BulkSelection::empty);
    let mut archived = use_signal(|| 0usize);
    let visible = use_signal(|| {
        vec![
            BulkSelectableItem::new("a"),
            BulkSelectableItem::new("b"),
            BulkSelectableItem::new("locked").with_disabled(true),
        ]
    });
    rsx! {
        section { aria_label: "Team selection",
            BulkSelectAllCheckbox {
                id: "hydrate-bulk-select-all", show_label: true,
                summary: selection.read().summarize(&visible.read(), Some(4)),
                on_toggle: move |_| selection.with_mut(|s| *s = s.toggle_visible(&visible.peek(), Some(4))),
            }
            for item in visible.read().iter() {
                {
                    let id = item.id.clone();
                    let locked = item.disabled;
                    rsx! {
                        Checkbox {
                            key: "{item.id}", id: "hydrate-bulk-row-{item.id}", disabled: locked,
                            checked: if selection.read().contains(&item.id, locked) { CheckboxState::Checked } else { CheckboxState::Unchecked },
                            on_checked_change: move |_| selection.with_mut(|s| *s = s.toggle_item(&id, locked, Some(4))),
                            "Team {item.id}"
                        }
                    }
                }
            }
            BulkActionBar {
                id: "hydrate-bulk-bar", visible_items: visible, matching_count: Some(4usize),
                item_singular: "team", item_plural: "teams", return_focus_id: "hydrate-bulk-select-all",
                selection, on_selection_change: move |next| selection.set(next),
                actions: vec![BulkAction::destructive("archive", "Archive")],
                on_action: move |request: BulkActionRequest| {
                    if request.confirmed {
                        archived.set(request.summary.selected_count);
                    }
                },
            }
            output { id: "hydrate-bulk-result", "Archived {archived} teams" }
        }
    }
}
