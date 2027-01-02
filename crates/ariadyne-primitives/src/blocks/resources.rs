//! Search a small collection and inspect a saved allocation. Applications own records and drafts.

use super::{DashboardToolbar, ReviewRow, ReviewSummaryList, focus_element_by_id};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    ui::{
        AnimatedIcon, Button, ButtonSize, ButtonVariant, Card, CardTitle, IconSize, Meter,
        SearchHighlight, icons, matches_search,
    },
};
use dioxus::prelude::*;

/// A searchable label and its stable application key. Keys must be unique within the collection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordSummary {
    /// Value returned by `on_select`, independent of filtering and display order.
    pub id: String,
    /// Visible name and search target.
    pub label: String,
}

impl RecordSummary {
    /// Pairs an application key with a human-readable label.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Controlled record picker with a persistent detail pane. Filtering never changes selection.
///
/// For short lists only. Each matching record is a native button in the tab order.
#[component]
pub fn RecordsWorkspace(
    /// Collection name, also used to label the search field.
    #[props(into)]
    title: String,
    /// Unique DOM ID for the search field and clear action's focus target.
    #[props(into)]
    search_id: String,
    /// Current collection in display order.
    records: ReadSignal<Vec<RecordSummary>>,
    /// Whether the caller already filtered the collection before passing it here.
    #[props(default)]
    has_active_filters: ReadSignal<bool>,
    /// Literal filter, shared by matching and highlighting.
    query: ReadSignal<String>,
    /// Receives the edited query, including the empty string on clear.
    on_query_change: Callback<String>,
    /// Selected key, or `None` when nothing is selected.
    selected_id: ReadSignal<Option<String>>,
    /// Receives the activated record's key.
    on_select: Callback<String>,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let records = records.read();
    let filter = query.read();
    let selected = selected_id();
    let results: Vec<_> = records
        .iter()
        .filter(|record| matches_search(&record.label, &filter))
        .collect();
    let summary = match results.len() {
        0 if filter.is_empty() && !has_active_filters() => "No records yet".to_string(),
        0 => "No matching records".to_string(),
        1 => "1 result".to_string(),
        count => format!("{count} results"),
    };
    let outside = selected
        .as_ref()
        .is_some_and(|id| !results.iter().any(|r| &r.id == id));
    let search_label = format!("Search {title}");
    let base = attributes!(section {
        class: "v-block-records",
        "data-slot": "records-workspace",
        aria_label: title.clone(),
    });
    rsx! {
        section { ..merge(vec![base, attributes]),
            Card { class: "v-block-card",
                CardTitle { "{title}" }
                DashboardToolbar {
                    search_id: search_id.clone(),
                    search_aria_label: search_label.clone(),
                    search_placeholder: search_label,
                    search_value: query,
                    on_search_change: on_query_change,
                    trailing: rsx! {
                        if !filter.is_empty() {
                            Button {
                                size: ButtonSize::Lg,
                                variant: ButtonVariant::Outline,
                                "data-part": "clear-search",
                                onclick: move |_| {
                                    focus_element_by_id(&search_id, false);
                                    on_query_change.call(String::new());
                                },
                                "Clear search"
                            }
                        }
                    },
                }
                p { role: "status", class: "v-block-status-line",
                    "{summary}"
                    if outside { " · Selection outside results" }
                }
                if !results.is_empty() {
                    ul { class: "v-block-record-list",
                        for record in results {
                            {
                                let current = selected.as_ref() == Some(&record.id);
                                let id = record.id.clone();
                                rsx! {
                                    li { key: "{record.id}",
                                        Button {
                                            full_width: true,
                                            variant: if current { ButtonVariant::Accent } else { ButtonVariant::Ghost },
                                            "data-record-id": record.id.clone(),
                                            aria_label: record.label.clone(),
                                            aria_current: current.then_some("true"),
                                            onclick: move |_| on_select.call(id.clone()),
                                            SearchHighlight { text: record.label.clone(), query }
                                            if current { AnimatedIcon { icon: icons::CHECK, size: IconSize::Sm, "aria-hidden": "true" } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            {children}
        }
    }
}

/// Shows saved usage, remaining capacity and optional record details alongside caller-owned actions.
///
/// Zero capacity has no defined ratio and renders as text. Overages retain the true reading
/// in the label while the meter saturates at its upper bound.
#[component]
pub fn CapacityInspector(
    /// Name of the allocation being inspected.
    #[props(into)]
    title: String,
    /// Measurement name, such as "Storage" or "Assigned seats".
    #[props(into)]
    label: String,
    /// Units displayed after the reading, such as "GB".
    #[props(into)]
    unit: String,
    /// Current usage in whole units.
    used: ReadSignal<u32>,
    /// Allocated capacity in the same units.
    limit: ReadSignal<u32>,
    /// Additional context, such as account owner and plan.
    #[props(default)]
    details: Vec<ReviewRow>,
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let used = used();
    let limit = limit();
    let (state, status) = if used > limit {
        ("over", format!("{} {unit} over capacity", used - limit))
    } else if limit == 0 {
        ("unallocated", "No capacity allocated".to_string())
    } else if used == limit {
        ("full", "At capacity".to_string())
    } else {
        ("available", format!("{} {unit} available", limit - used))
    };
    let base = attributes!(section {
        "data-slot": "capacity-inspector",
        "data-state": state,
        aria_label: title.clone(),
    });
    rsx! {
        section { ..merge(vec![base, attributes]),
            Card { class: "v-block-card",
                CardTitle { "{title}" }
                if !details.is_empty() {
                    ReviewSummaryList { rows: details }
                }
                if limit > 0 {
                    Meter {
                        label, value: f64::from(used), max: f64::from(limit),
                        value_text: format!("{used} of {limit} {unit}"),
                    }
                } else {
                    p { "{label} · {used} {unit} used" }
                }
                p { class: "v-block-status-line", "{status}" }
                {children}
            }
        }
    }
}
