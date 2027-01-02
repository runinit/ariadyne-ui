//! Full component & block catalog grouped by category.

use crate::{
    examples,
    inventory::{
        ComponentStatus, EntryOrigin, InventoryEntry, block_count, display_title, done_count,
        extension_count, grouped_entries, phase_label, total_count,
    },
    route::Route,
};
use ariadyne_ui::ui::{
    AnimatedIcon, Badge, BadgeSize, BadgeVariant, Button, ButtonGroup, ButtonGroupItem, ButtonSize,
    ButtonVariant, Card, CardDescription, CardFooter, CardHeader, CardSize, CardTitle, CardVariant,
    EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant, IconSize, InputGroup,
    InputGroupAddon, InputGroupButton, InputGroupInput, ItemAdornment, ItemAdornmentSize, Progress,
    ProgressAppearance, Separator, icons,
};
use dioxus::prelude::*;
use std::sync::LazyLock;

#[derive(PartialEq, Eq)]
struct IndexedCatalogEntry {
    entry: &'static InventoryEntry,
    title: String,
    desc: String,
    lower_name: String,
    lower_title: String,
    lower_category: String,
    lower_exports: Vec<String>,
}

static CATALOG_GROUPS: LazyLock<Vec<(&'static str, Vec<IndexedCatalogEntry>)>> =
    LazyLock::new(|| {
        grouped_entries()
            .into_iter()
            .map(|(group_name, entries)| {
                let indexed = entries
                    .into_iter()
                    .map(|entry| {
                        let title = display_title(entry.name);
                        let desc = examples::guide(entry.name)
                            .map(|g| g.description.to_string())
                            .unwrap_or_else(|| {
                                format!(
                                    "Ported in Phase {}, Wave {}. Playground coming in Docs M5.",
                                    entry.phase, entry.wave
                                )
                            });
                        IndexedCatalogEntry {
                            entry,
                            lower_name: entry.name.to_lowercase(),
                            lower_title: title.to_lowercase(),
                            lower_category: entry.category.to_lowercase(),
                            lower_exports: entry
                                .exports
                                .iter()
                                .map(|ex| ex.to_lowercase())
                                .collect(),
                            title,
                            desc,
                        }
                    })
                    .collect();
                (group_name, indexed)
            })
            .collect()
    });

#[component]
fn CatalogCard(entry: &'static InventoryEntry, title: String, desc: String) -> Element {
    let is_done = entry.status == ComponentStatus::Done;
    let export_count = entry.exports.len();
    let slug = entry.name.to_string();
    rsx! {
        Link {
            to: Route::Component { name: slug },
            class: "docs-catalog-link",
            Card {
                variant: if is_done { CardVariant::Default } else { CardVariant::Cream },
                size: CardSize::Sm,
                lift: is_done,
                class: "docs-catalog-card",
                "data-status": if is_done { "done" } else { "upcoming" },
                CardHeader { class: "docs-catalog-card-top",
                    div { class: "docs-catalog-card-lead",
                        if is_done {
                            ItemAdornment {
                                identity: entry.name,
                                size: ItemAdornmentSize::Sm,
                            }
                        }
                        CardTitle { "{title}" }
                    }
                    if is_done {
                        if entry.origin == EntryOrigin::Ariadyne {
                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "{phase_label(entry)}" }
                        } else {
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Live" }
                        }
                    } else {
                        Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{phase_label(entry)}" }
                    }
                }
                CardDescription { "{desc}" }
                CardFooter { class: "docs-catalog-card-meta",
                    span { "{entry.name}" }
                    span { "{export_count} exports" }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScopeFilter {
    All,
    Ariadyne,
    Blocks,
}

impl ScopeFilter {
    fn as_str(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Ariadyne => "ariadyne",
            Self::Blocks => "blocks",
        }
    }
}

#[component]
pub(crate) fn Catalog() -> Element {
    let mut filter = use_signal(String::new);
    let mut scope = use_signal(|| ScopeFilter::All);
    let mut phase_filter = use_signal(|| None::<u8>);

    let live = done_count();
    let total = total_count();
    let extensions = extension_count();
    let blocks = block_count();
    let pct = (live as f64 / total.max(1) as f64) * 100.0;

    let active_scope = scope();
    let active_phase = phase_filter();
    let phase_value = active_phase.map_or_else(|| "all".to_string(), |p| p.to_string());

    let visible_groups = use_memo(move || {
        let needle = filter.read().trim().to_lowercase();
        let active_scope = scope();
        let active_phase = phase_filter();
        CATALOG_GROUPS
            .iter()
            .filter_map(|(group_name, entries)| {
                let visible: Vec<&'static IndexedCatalogEntry> = entries
                    .iter()
                    .filter(|item| match active_scope {
                        ScopeFilter::All => true,
                        ScopeFilter::Ariadyne => item.entry.origin == EntryOrigin::Ariadyne,
                        ScopeFilter::Blocks => item.entry.category == "Blocks",
                    })
                    .filter(|item| active_phase.is_none_or(|p| item.entry.phase == p))
                    .filter(|item| {
                        needle.is_empty()
                            || item.lower_name.contains(&needle)
                            || item.lower_title.contains(&needle)
                            || item.lower_category.contains(&needle)
                            || item.lower_exports.iter().any(|ex| ex.contains(&needle))
                    })
                    .collect();
                (!visible.is_empty()).then_some((*group_name, visible))
            })
            .collect::<Vec<_>>()
    });
    let groups_snapshot = visible_groups.read();
    let total_visible: usize = groups_snapshot.iter().map(|(_, items)| items.len()).sum();

    rsx! {
        div { class: "docs-article",
            header { class: "docs-catalog-header",
                div { class: "docs-title-row",
                    ariadyne_ui::ui::Display { "Components" }
                    Badge { variant: BadgeVariant::PinkSoft, "{live} / {total} live" }
                }
                p { style: "font-size:var(--fs-lead);color:var(--v-text-2);max-width:62ch",
                    "Browse all {total} components in ariadyne-ui. Each page lists exports and dependencies. Interactive guides include a playground and copyable Rust examples."
                }
                Progress {
                    value: Some(pct),
                    max: 100.0,
                    appearance: ProgressAppearance::Organic,
                    aria_label: "Overall port completion",
                }
            }

            Card { variant: CardVariant::Panel, class: "docs-catalog-filters",
                InputGroup {
                    InputGroupAddon {
                        AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                    }
                    InputGroupInput {
                        aria_label: "Filter components",
                        placeholder: "Filter all {total} components by name, category, or export…",
                        value: filter,
                        oninput: move |e: FormEvent| filter.set(e.value()),
                    }
                    if !filter().is_empty() {
                        InputGroupAddon {
                            InputGroupButton {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                aria_label: "Clear filter",
                                onclick: move |_| filter.set(String::new()),
                                AnimatedIcon { icon: icons::X, size: IconSize::Sm }
                            }
                        }
                    }
                }
                div { class: "docs-filter-pills",
                    ButtonGroup {
                        value: Some(active_scope.as_str().to_string()),
                        aria_label: "Library filter",
                        on_value_change: move |next: Option<String>| {
                            scope.set(match next.as_deref() {
                                Some("ariadyne") => ScopeFilter::Ariadyne,
                                Some("blocks") => ScopeFilter::Blocks,
                                _ => ScopeFilter::All,
                            });
                        },
                        ButtonGroupItem { value: "all", "All ({total})" }
                        ButtonGroupItem { value: "ariadyne", "Ariadyne ({extensions})" }
                        ButtonGroupItem { value: "blocks", "Blocks ({blocks})" }
                    }
                }
                div { class: "docs-filter-pills",
                    ButtonGroup {
                        class: "docs-phase-group",
                        value: Some(phase_value),
                        aria_label: "Phase filter",
                        on_value_change: move |next: Option<String>| {
                            let next = next.as_deref().unwrap_or("all");
                            if next == "all" {
                                phase_filter.set(None);
                            } else if let Ok(phase) = next.parse::<u8>() {
                                if *phase_filter.peek() == Some(phase) {
                                    phase_filter.set(None);
                                } else {
                                    phase_filter.set(Some(phase));
                                }
                            }
                        },
                        ButtonGroupItem { value: "all", "All phases" }
                        for phase in 1u8..=7u8 {
                            ButtonGroupItem {
                                key: "{phase}",
                                value: phase.to_string(),
                                "Phase {phase}"
                            }
                        }
                    }
                }
            }

            if total_visible == 0 {
                EmptyState { variant: EmptyStateVariant::Filtered, role: "status",
                    EmptyStateTitle { "No matching components" }
                    EmptyStateDescription {
                        "No components match your active query and filters."
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            filter.set(String::new());
                            scope.set(ScopeFilter::All);
                            phase_filter.set(None);
                        },
                        "Reset filters"
                    }
                }
            } else {
                for (group_name, visible) in groups_snapshot.iter() {
                    section { key: "{group_name}", class: "docs-catalog-group",
                        Separator { decorative: true, class: "docs-section-sep" }
                        div { class: "docs-catalog-group-head",
                            h2 { "{group_name}" }
                            span { style: "font-size:var(--fs-meta);color:var(--v-text-2);font-variant-numeric:tabular-nums",
                                "{visible.len()} items"
                            }
                        }
                        div { class: "docs-catalog-grid",
                            for item in visible.iter().copied() {
                                CatalogCard {
                                    key: "{item.entry.name}",
                                    entry: item.entry,
                                    title: item.title.clone(),
                                    desc: item.desc.clone(),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
