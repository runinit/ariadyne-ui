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
        AppliedFilter, AppliedFilters, BulkAction, BulkActionBar, BulkActionRequest,
        BulkSelectAllCheckbox, BulkSelectableItem, BulkSelection, Button, ButtonSize,
        ButtonVariant, Card, CardTitle, Checkbox, CheckboxState, Input, Label, SectionTitle, Table,
        TableBody, TableCell, TableHead, TableHeader, TableRow, matches_search,
    },
};
use dioxus::prelude::*;

#[derive(Clone, Copy)]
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

const ALLOCATIONS: [Team; 6] = [
    TEAMS[0],
    TEAMS[1],
    TEAMS[2],
    TEAMS[3],
    Team {
        id: "research",
        name: "Research",
        owner: "Lee Chen",
        used: 32,
        limit: 60,
    },
    Team {
        id: "audit",
        name: "Audit Vault",
        owner: "System",
        used: 70,
        limit: 100,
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
    let limits = use_signal(|| ALLOCATIONS.map(|team| team.limit));
    let mut query = use_signal(String::new);
    let mut full = use_signal(|| false);
    let mut page = use_signal(|| 0usize);
    let mut bulk = use_signal(BulkSelection::empty);
    let change_filters = use_callback(move |(text, at_limit): (String, bool)| {
        if *query.peek() != text || *full.peek() != at_limit {
            bulk.with_mut(|s| *s = s.on_filter_change(true));
            page.set(0);
            query.set(text);
            full.set(at_limit);
        }
    });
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
            TeamViews { query, full, change_filters }
            RecordsWorkspace {
                title: "Teams",
                search_id: "resource-search",
                records,
                has_active_filters: full,
                query,
                on_query_change: move |value| change_filters.call((value, full())),
                selected_id,
                on_select: move |id: String| {
                    if let Some(index) = TEAMS.iter().position(|team| team.id == id) {
                        selected.set(index);
                    }
                },
                TeamCapacity { selected, limits }
            }
            BulkAllocations { query, full, limits, page, selected: bulk }
        }
    }
}

#[component]
fn TeamViews(
    query: Signal<String>,
    full: Signal<bool>,
    change_filters: Callback<(String, bool)>,
) -> Element {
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
            change_filters.call((text.to_string(), at_limit));
        } else if id == "mine"
            && let Some(criteria) = saved.peek().clone()
        {
            change_filters.call(criteria);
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
                "query" => change_filters.call((String::new(), full())),
                "full" => change_filters.call((query(), false)),
                _ => {}
            },
            on_clear: move |_| change_filters.call((String::new(), false)),
        }
    }
}

#[component]
fn TeamCapacity(
    selected: ReadSignal<usize>,
    mut limits: Signal<[u32; ALLOCATIONS.len()]>,
) -> Element {
    let mut drafts = use_signal(|| TEAMS.map(|_| None::<String>));
    let mut saved = use_signal(|| None::<(usize, u32)>);
    let index = selected();
    let team = &TEAMS[index];
    let draft = drafts.read()[index]
        .clone()
        .unwrap_or_else(|| limits.read()[index].to_string());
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
                    drafts.write()[index] = Some(event.value());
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
                            drafts.write()[index] = None;
                            saved.set(Some((index, value as u32)));
                        }
                    },
                    "Apply limit"
                }
                span { role: "status",
                    if saved() == Some((index, limits.read()[index])) { "Limit applied to {team.name}." }
                }
            }
        }
    }
}

#[component]
fn BulkAllocations(
    mut page: Signal<usize>,
    mut selected: Signal<BulkSelection>,
    query: Signal<String>,
    full: Signal<bool>,
    mut limits: Signal<[u32; ALLOCATIONS.len()]>,
) -> Element {
    const PAGE_SIZE: usize = 3;
    let mut status = use_signal(String::new);
    let catalog = use_signal(|| {
        ALLOCATIONS
            .iter()
            .map(|team| BulkSelectableItem::new(team.id).with_disabled(team.id == "audit"))
            .collect::<Vec<_>>()
    });
    let matching = use_memo(move || {
        let text = query.read();
        let full = full();
        let limits = limits.read();
        ALLOCATIONS
            .iter()
            .enumerate()
            .filter(|(i, team)| {
                matches_search(team.name, &text) && (!full || team.used >= limits[*i])
            })
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    });
    let matches = matching.read();
    let pages = matches.len().div_ceil(PAGE_SIZE).max(1);
    let current = page().min(pages - 1);
    let start = current * PAGE_SIZE;
    let indices = &matches[start..(start + PAGE_SIZE).min(matches.len())];
    let visible: Vec<_> = indices.iter().map(|&i| catalog.read()[i].clone()).collect();
    let visible_items = visible.clone();
    let locked = matches
        .iter()
        .filter(|&&i| catalog.read()[i].disabled)
        .count();
    let count = Some(matches.len() - locked);
    let summary = selected.read().summarize(&visible, count);
    let execute = use_callback(move |request: BulkActionRequest| {
        let catalog = catalog.peek();
        let matching: Vec<_> = matching
            .peek()
            .iter()
            .map(|&i| catalog[i].clone())
            .collect();
        let ids = request.selection.resolve_ids(&catalog, &matching);
        let mut limits = limits.write();
        for (i, team) in ALLOCATIONS.iter().enumerate() {
            if ids.iter().any(|id| id == team.id) {
                limits[i] = match request.action_id.as_str() {
                    "increase" => (limits[i] + 10).min(1000),
                    "reset" => team.limit,
                    _ => return,
                };
            }
        }
        let verb = if request.action_id == "increase" {
            "Increased"
        } else {
            "Reset"
        };
        let noun = if ids.len() == 1 {
            "allocation"
        } else {
            "allocations"
        };
        status.set(format!("{verb} limits for {} {noun}.", ids.len()));
        selected.set(BulkSelection::empty());
    });
    rsx! {
        Card { class: "wf-card wf-allocations",
            CardTitle { "Bulk team allocations" }
            p { class: "wf-status-line", "Search and saved views apply here too. Limits stop at 1000 GB. Unsaved drafts stay in the inspector." }
            Table { id: "resource-allocations", aria_label: "Team allocations",
                TableHeader { TableRow {
                    TableHead {
                        BulkSelectAllCheckbox {
                            id: "resource-select-visible", label: "Select all visible allocations",
                            summary, on_toggle: move |_| selected.with_mut(|s| *s = s.toggle_visible(&visible, count)),
                        }
                    }
                    TableHead { "Allocation" }
                    TableHead { numeric: true, "Limit" }
                } }
                TableBody {
                    if indices.is_empty() {
                        TableRow { TableCell { colspan: "3", "No allocations match the active filters." } }
                    }
                    for &i in indices {
                        {
                            let team = &ALLOCATIONS[i];
                            let disabled = catalog.read()[i].disabled;
                            let checked = selected.read().contains(team.id, disabled);
                            rsx! {
                                TableRow { key: "{team.id}", "data-allocation": team.id, "data-selected": checked,
                                    TableCell {
                                        Checkbox {
                                            id: "resource-select-{team.id}", aria_label: "Select {team.name}", disabled,
                                            checked: if checked { CheckboxState::Checked } else { CheckboxState::Unchecked },
                                            on_checked_change: move |_| selected.with_mut(|s| *s = s.toggle_item(team.id, disabled, count)),
                                        }
                                    }
                                    TableCell { "{team.name}" if disabled { " (locked)" } }
                                    TableCell { numeric: true, "{limits.read()[i]} GB" }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "wf-row-between",
                Button {
                    id: "resource-previous", size: ButtonSize::Lg, variant: ButtonVariant::Outline,
                    disabled: current == 0, onclick: move |_| page.set(current.saturating_sub(1)), "Previous"
                }
                span { "Page {current + 1} of {pages}" }
                Button {
                    id: "resource-next", size: ButtonSize::Lg, variant: ButtonVariant::Outline,
                    disabled: current + 1 >= pages, onclick: move |_| page.set(current + 1), "Next"
                }
            }
            BulkActionBar {
                id: "resource-bulk-bar", label: "Allocation actions",
                item_singular: "allocation", item_plural: "allocations", return_focus_id: "resource-search",
                selection: selected, on_selection_change: move |next| selected.set(next),
                visible_items,
                matching_count: count, locked_count: Some(locked),
                actions: vec![BulkAction::new("increase", "+10 GB"), BulkAction::destructive("reset", "Reset limits")],
                on_action: execute,
            }
            p { id: "resource-bulk-status", class: "wf-status-line", role: "status", "{status}" }
        }
    }
}
