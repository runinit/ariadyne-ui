//! Local quota administration. Only the presentation choice survives a page reload.

use ariadyne_ui::{
    blocks::{
        CapacityInspector, RecordSummary, RecordsWorkspace, ReviewRow, parse_quantity_in_range,
    },
    prelude::{
        Density, MotionPolicy, PresentationPreset, SurfaceStyle, ThemeScope, use_persisted_preset,
    },
    ui::{Button, ButtonSize, ButtonVariant, Input, Label, SectionTitle},
};
use dioxus::prelude::*;

struct Team {
    id: &'static str,
    name: &'static str,
    owner: &'static str,
    used: u32,
    limit: u32,
}

const TEAMS: [Team; 4] = [
    Team {
        id: "design",
        name: "Design Ops",
        owner: "Lina Park",
        used: 72,
        limit: 100,
    },
    Team {
        id: "media",
        name: "Media Studio",
        owner: "Maya Patel",
        used: 144,
        limit: 200,
    },
    Team {
        id: "platform",
        name: "Platform Ops",
        owner: "Daniel Li",
        used: 80,
        limit: 80,
    },
    Team {
        id: "archive",
        name: "Café Archive",
        owner: "Sofia Silva",
        used: 38,
        limit: 50,
    },
];

fn preset(id: &str) -> Option<PresentationPreset> {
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
pub(super) fn ResourcesWorkflow() -> Element {
    let selection = use_persisted_preset("resources", preset);
    let active = (selection.id)();
    let records = use_signal(|| {
        TEAMS
            .iter()
            .map(|team| RecordSummary::new(team.id, team.name))
            .collect::<Vec<_>>()
    });
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| 0_usize);
    let selected_id = use_memo(move || Some(TEAMS[selected()].id.to_string()));
    rsx! {
        ThemeScope {
            class: "wf-stack",
            "data-testid": "resources",
            preset: selection.preset,
            SectionTitle { "Team storage" }
            div { class: "wf-row", role: "group", aria_label: "Resources layout",
                for (id, label) in [(None, "Inherit"), (Some("ledger"), "Compact ledger"), (Some("quiet"), "Quiet view")] {
                    Button {
                        key: "{label}",
                        size: ButtonSize::Lg,
                        variant: if active.as_deref() == id { ButtonVariant::Accent } else { ButtonVariant::Outline },
                        aria_pressed: (active.as_deref() == id).to_string(),
                        "data-preset": id.unwrap_or("inherit"),
                        onclick: move |_| selection.select.call(id.map(String::from)),
                        "{label}"
                    }
                }
            }
            p { class: "wf-status-line",
                "This layout is saved on this device. Team changes last until you reload."
            }
            RecordsWorkspace {
                title: "Teams",
                search_id: "resource-search",
                records,
                query,
                on_query_change: move |value| query.set(value),
                selected_id,
                on_select: move |id: String| {
                    if let Some(index) = TEAMS.iter().position(|team| team.id == id) {
                        selected.set(index);
                    }
                },
                TeamCapacity { selected }
            }
        }
    }
}

#[component]
fn TeamCapacity(selected: ReadSignal<usize>) -> Element {
    let mut limits = use_signal(|| TEAMS.map(|team| team.limit));
    let mut drafts = use_signal(|| TEAMS.map(|team| team.limit.to_string()));
    let mut saved = use_signal(|| None::<usize>);
    let index = selected();
    let team = &TEAMS[index];
    let draft = drafts.read()[index].clone();
    let valid = parse_quantity_in_range(&draft, i64::from(team.used), 1000).ok();
    let invalid = valid.is_none();
    rsx! {
        CapacityInspector {
            title: team.name,
            label: "Storage used",
            unit: "GB",
            used: team.used,
            limit: limits.read()[index],
            details: vec![ReviewRow::new("Owner", team.owner)],
            Label { r#for: "resource-limit", "Limit in GB" }
            Input {
                id: "resource-limit",
                inputmode: "numeric",
                aria_describedby: "resource-range",
                aria_invalid: invalid.then_some("true"),
                value: draft,
                oninput: move |event: FormEvent| {
                    drafts.write()[index] = event.value();
                    saved.set(None);
                },
            }
            p { id: "resource-range", class: if invalid { "wf-inline-error" } else { "wf-status-line" },
                "Enter a whole number from {team.used} to 1000."
            }
            div { class: "wf-row",
                Button {
                    "data-testid": "save-limit",
                    size: ButtonSize::Lg,
                    disabled: invalid,
                    onclick: move |_| {
                        if let Some(value) = valid {
                            limits.write()[index] = value as u32;
                            saved.set(Some(index));
                        }
                    },
                    "Apply limit"
                }
                span { role: "status",
                    if saved() == Some(index) { "Limit applied to {team.name}." }
                }
            }
        }
    }
}
