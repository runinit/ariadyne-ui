//! Identical initial component tree for the native renderer and the hydrating client.

use crate::specimens::{button, login_block, select};
use ariadyne_ui::{
    AriadyneStyles,
    blocks::{CapacityInspector, RecordSummary, RecordsWorkspace},
    prelude::{
        Density, MotionPolicy, PresentationPreset, SurfaceStyle, ThemeScope, use_persisted_preset,
    },
    ui::{
        ActivityCalendar, BorderBeam, Button, CalendarDate, Card, CardSize, CircuitBoard,
        CodeComparison, ColorField, Input, Label, Rating,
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

#[component]
fn Expansion() -> Element {
    let preset_a = use_persisted_preset("hydrate-a", hydrate_preset);
    let preset_b = use_persisted_preset("hydrate-b", hydrate_preset);
    let mut query = use_signal(String::new);
    let mut selected_id = use_signal(|| Some("design".to_string()));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        use web_sys::wasm_bindgen::JsCast;

        // Adopt the server-rendered input's draft without disturbing its focus or selection.
        if !query.peek().is_empty() {
            return;
        }
        if let Some(input) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("hydrate-resource-search"))
            .and_then(|el| el.dyn_into::<web_sys::HtmlInputElement>().ok())
        {
            let value = input.value();
            if !value.is_empty() {
                query.set(value);
            }
        }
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
