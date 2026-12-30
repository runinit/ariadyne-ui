//! Local quota administration. Only the presentation choice survives a page reload.

use ariadyne_ui::{
    blocks::{
        CapacityInspector, RecordSummary, RecordsWorkspace, ReviewRow, SavedViewPicker,
        parse_quantity_in_range,
    },
    prelude::{
        Density, MotionPolicy, PresentationPreset, SurfaceStyle, ThemeScope, use_persisted_preset,
    },
    ui::{
        AppliedFilter, AppliedFilters, Button, ButtonSize, ButtonVariant, Input, Label,
        SectionTitle,
    },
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

// Names and criteria belong to this application. The picker only receives keys and labels.
const VIEWS: [(&str, &str, &str, bool); 4] = [
    ("all", "All teams", "", false),
    ("ops", "Operations", "Ops", false),
    ("full", "At capacity", "", true),
    ("full-ops", "Operations at capacity", "Ops", true),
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
    let limits = use_signal(|| TEAMS.map(|team| team.limit));
    let mut query = use_signal(String::new);
    let full = use_signal(|| false);
    let records = use_memo(move || {
        let full = full();
        let limits = limits.read();
        TEAMS
            .iter()
            .enumerate()
            .filter_map(|(i, team)| (!full || team.used >= limits[i]).then_some(team))
            .map(|team| RecordSummary::new(team.id, team.name))
            .collect::<Vec<_>>()
    });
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
                "The layout is saved on this device. My view and changes to team limits last until you reload."
            }
            TeamViews { query, full }
            RecordsWorkspace {
                title: "Teams",
                search_id: "resource-search",
                records,
                has_active_filters: full,
                query,
                on_query_change: move |value| query.set(value),
                selected_id,
                on_select: move |id: String| {
                    if let Some(index) = TEAMS.iter().position(|team| team.id == id) {
                        selected.set(index);
                    }
                },
                TeamCapacity { selected, limits }
            }
        }
    }
}

#[component]
fn TeamViews(mut query: Signal<String>, mut full: Signal<bool>) -> Element {
    let mut saved = use_signal(|| None::<(String, bool)>);
    let choices = use_memo(move || {
        let mut choices = VIEWS
            .iter()
            .map(|&(id, label, ..)| RecordSummary::new(id, label))
            .collect::<Vec<_>>();
        if saved.read().is_some() {
            choices.push(RecordSummary::new("mine", "My view"));
        }
        choices
    });
    let current = use_memo(move || {
        let query = query.read();
        let full = full();
        VIEWS
            .iter()
            .find(|&&(_, _, text, at_limit)| text == *query && at_limit == full)
            .map(|&(id, ..)| id.to_string())
            .or_else(|| {
                saved
                    .read()
                    .as_ref()
                    .filter(|(text, at_limit)| *text == *query && *at_limit == full)
                    .map(|_| "mine".to_string())
            })
    });
    let filters = use_memo(move || {
        let mut filters = Vec::new();
        let text = query.read();
        if !text.is_empty() {
            filters.push(AppliedFilter::new("query", format!("Search: {text}")));
        }
        if full() {
            filters.push(AppliedFilter::new("full", "At capacity"));
        }
        filters
    });
    let apply = use_callback(move |id: String| {
        if let Some(&(_, _, text, at_limit)) = VIEWS.iter().find(|v| v.0 == id) {
            query.set(text.to_string());
            full.set(at_limit);
        } else if id == "mine"
            && let Some((text, at_limit)) = saved.peek().clone()
        {
            query.set(text);
            full.set(at_limit);
        }
    });
    let mine = current.read().as_deref() == Some("mine");
    rsx! {
        SavedViewPicker {
            select_id: "resource-view",
            label: "Saved view",
            views: choices,
            selected_id: current,
            on_select: apply,
            Button {
                size: ButtonSize::Lg, variant: ButtonVariant::Outline,
                "data-testid": "resource-save-view",
                disabled: current.read().is_some() && !mine,
                attributes: vec![dioxus::html::events::onkeydown(|event: KeyboardEvent| {
                    // Saving changes the action on this same focused button to Forget.
                    if event.key() == Key::Enter && event.is_auto_repeating() {
                        event.prevent_default();
                    }
                })],
                onclick: move |_| {
                    if mine {
                        saved.set(None);
                    } else if current.peek().is_none() {
                        saved.set(Some((query.peek().clone(), *full.peek())));
                    }
                },
                if mine { "Forget My view" }
                else if saved.read().is_some() { "Replace My view" }
                else { "Save as My view" }
            }
        }
        AppliedFilters {
            label: "Team filters",
            items: filters,
            return_focus_id: "resource-search",
            on_remove: move |key: String| match key.as_str() {
                "query" => query.set(String::new()),
                "full" => full.set(false),
                _ => {}
            },
            on_clear: move |_| {
                query.set(String::new());
                full.set(false);
            },
        }
    }
}

#[component]
fn TeamCapacity(selected: ReadSignal<usize>, mut limits: Signal<[u32; TEAMS.len()]>) -> Element {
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
