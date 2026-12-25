//! Full 172-component catalog grouped by category and driven by `docs/inventory.json`.

use crate::{
    examples,
    inventory::{
        ComponentStatus, display_title, done_count, grouped_entries, phase_label, total_count,
    },
    route::Route,
};
use cojeev_ui::ui::{
    Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Icon, IconSize, InputGroup,
    InputGroupAddon, InputGroupButton, InputGroupInput, Progress, ProgressIndicator, icons,
};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    All,
    Live,
    Upcoming,
}

#[component]
pub(crate) fn Catalog() -> Element {
    let mut filter = use_signal(String::new);
    let mut status = use_signal(|| StatusFilter::All);
    let mut phase_filter = use_signal(|| None::<u8>);

    let live = done_count();
    let total = total_count();
    let upcoming = total.saturating_sub(live);
    let pct = (live as f64 / total.max(1) as f64) * 100.0;
    let groups = use_hook(grouped_entries);

    let needle = filter().trim().to_lowercase();
    let active_status = status();
    let active_phase = phase_filter();

    rsx! {
        div { class: "docs-article",
            header { class: "docs-catalog-header",
                div { class: "docs-title-row",
                    h1 { "Components" }
                    Badge { variant: BadgeVariant::PinkSoft, "{live} / {total} live" }
                }
                p { style: "font-size:var(--fs-lead);color:var(--v-text-2);max-width:62ch",
                    "Every component from the pinned cojeev-ui catalog, synced at build time from docs/inventory.json. Live entries link directly to interactive playgrounds and copyable Rust/RSX; upcoming phases show their roadmap slot."
                }
                Progress {
                    value: Some(pct),
                    max: 100.0,
                    aria_label: "Overall port completion",
                    ProgressIndicator { style: "width:{pct:.1}%" }
                }
            }

            div { class: "docs-catalog-filters",
                InputGroup {
                    InputGroupAddon {
                        Icon { icon: icons::SEARCH, size: IconSize::Sm }
                    }
                    InputGroupInput {
                        aria_label: "Filter components",
                        placeholder: "Filter all {total} components by name, category, or export…",
                        value: filter(),
                        oninput: move |e: FormEvent| filter.set(e.value()),
                    }
                    if !filter().is_empty() {
                        InputGroupAddon {
                            InputGroupButton {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                aria_label: "Clear filter",
                                onclick: move |_| filter.set(String::new()),
                                Icon { icon: icons::X, size: IconSize::Sm }
                            }
                        }
                    }
                }
                div { class: "docs-filter-pills", role: "group", aria_label: "Status filter",
                    Button {
                        size: ButtonSize::Sm,
                        variant: if active_status == StatusFilter::All { ButtonVariant::Default } else { ButtonVariant::Outline },
                        onclick: move |_| status.set(StatusFilter::All),
                        "All ({total})"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: if active_status == StatusFilter::Live { ButtonVariant::Accent } else { ButtonVariant::Outline },
                        onclick: move |_| status.set(StatusFilter::Live),
                        "Live ({live})"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: if active_status == StatusFilter::Upcoming { ButtonVariant::Default } else { ButtonVariant::Outline },
                        onclick: move |_| status.set(StatusFilter::Upcoming),
                        "Upcoming ({upcoming})"
                    }
                }
                div { class: "docs-filter-pills", role: "group", aria_label: "Phase filter",
                    Button {
                        size: ButtonSize::Sm,
                        variant: if active_phase.is_none() { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        onclick: move |_| phase_filter.set(None),
                        "All phases"
                    }
                    for phase in 1u8..=7u8 {
                        Button {
                            key: "{phase}",
                            size: ButtonSize::Sm,
                            variant: if active_phase == Some(phase) { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            onclick: move |_| {
                                if active_phase == Some(phase) {
                                    phase_filter.set(None);
                                } else {
                                    phase_filter.set(Some(phase));
                                }
                            },
                            "Phase {phase}"
                        }
                    }
                }
            }

            for (group_name, entries) in groups.iter() {
                {
                    let visible: Vec<_> = entries
                        .iter()
                        .copied()
                        .filter(|entry| match active_status {
                            StatusFilter::All => true,
                            StatusFilter::Live => entry.status == ComponentStatus::Done,
                            StatusFilter::Upcoming => entry.status != ComponentStatus::Done,
                        })
                        .filter(|entry| active_phase.is_none_or(|p| entry.phase == p))
                        .filter(|entry| {
                            if needle.is_empty() {
                                return true;
                            }
                            let title = display_title(entry.name).to_lowercase();
                            entry.name.contains(&needle)
                                || title.contains(&needle)
                                || entry.category.to_lowercase().contains(&needle)
                                || entry.exports.iter().any(|ex| ex.to_lowercase().contains(&needle))
                        })
                        .collect();

                    if visible.is_empty() {
                        rsx! {}
                    } else {
                        rsx! {
                            section { key: "{group_name}", class: "docs-catalog-group",
                                div { class: "docs-catalog-group-head",
                                    h2 { "{group_name}" }
                                    span { style: "font-size:var(--fs-meta);color:var(--v-text-2);font-variant-numeric:tabular-nums",
                                        "{visible.len()} items"
                                    }
                                }
                                div { class: "docs-catalog-grid",
                                    for entry in visible {
                                        {
                                            let is_done = entry.status == ComponentStatus::Done;
                                            let title = display_title(entry.name);
                                            let desc = examples::guide(entry.name)
                                                .map(|g| g.description.to_string())
                                                .unwrap_or_else(|| format!("Scheduled for Phase {}, Wave {}.", entry.phase, entry.wave));
                                            let export_count = entry.exports.len();
                                            let slug = entry.name.to_string();
                                            rsx! {
                                                Link {
                                                    key: "{entry.name}",
                                                    to: Route::Component { name: slug },
                                                    class: "docs-catalog-card",
                                                    "data-status": if is_done { "done" } else { "upcoming" },
                                                    div { class: "docs-catalog-card-top",
                                                        h3 { "{title}" }
                                                        if is_done {
                                                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Live" }
                                                        } else {
                                                            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{phase_label(entry.phase)}" }
                                                        }
                                                    }
                                                    p { "{desc}" }
                                                    div { class: "docs-catalog-card-meta",
                                                        span { "{entry.name}" }
                                                        span { "{export_count} exports" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
