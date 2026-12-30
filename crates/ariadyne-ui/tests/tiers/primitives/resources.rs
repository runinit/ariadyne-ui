//! Minimum-tier markup and composition of independent resource administration blocks.

use crate::common;

use ariadyne_ui::{
    blocks::{CapacityInspector, RecordSummary, RecordsWorkspace, ReviewRow},
    prelude::{Density, PresentationPreset, SurfaceStyle, ThemeScope, use_persisted_preset},
    ui::Input,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn filtered_records_include_current_item_and_caller_editor() {
    let html = render(|| {
        let mut query = use_signal(|| "ops".to_string());
        let mut selected = use_signal(|| Some("a".to_string()));
        rsx! {
            RecordsWorkspace {
                title: "Accounts",
                search_id: "account-filter",
                class: "custom",
                aria_label: "Manage accounts",
                records: vec![RecordSummary::new("a", "Ops [EU]"), RecordSummary::new("b", "Lab")],
                query,
                on_query_change: move |q| query.set(q),
                selected_id: selected,
                on_select: move |id| selected.set(Some(id)),
                CapacityInspector {
                    id: "allocation", title: "Ops [EU]", label: "Assigned", unit: "seats",
                    used: 12u32, limit: 10u32, details: vec![ReviewRow::new("Plan", "Studio")],
                    Input { aria_label: "Request seats", default_value: "14" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-block-records custom""#,
            r#"aria-label="Manage accounts""#,
            r#"id="account-filter""#,
            r#"value="ops""#,
            r#"aria-label="Search Accounts""#,
            "Clear search",
            r#"role="status""#,
            "1 result",
            "<mark>Ops</mark>",
            r#"data-record-id="a""#,
            r#"aria-current="true""#,
            r#"id="allocation""#,
            r#"data-state="over""#,
            "<dt>Plan</dt>",
            "<dd>Studio</dd>",
            r#"aria-valuetext="12 of 10 seats""#,
            r#"value="10""#,
            "2 seats over capacity",
            r#"aria-label="Request seats""#,
        ],
    );
    assert_lacks(&html, &[r#"data-record-id="b""#, "Lab"]);
}

#[test]
fn zero_matches_keep_the_inspector_and_zero_capacity_has_no_ratio() {
    let html = render(|| {
        rsx! {
            RecordsWorkspace {
                title: "Archives", search_id: "archive-filter",
                records: vec![RecordSummary::new("a", "Ops")],
                query: "[", on_query_change: |_| {},
                selected_id: Some("a".to_string()), on_select: |_| {},
                CapacityInspector { title: "Ops", label: "Storage", unit: "GB", used: 0u32, limit: 0u32 }
            }
        }
    });
    assert_has(
        &html,
        &[
            "No matching records",
            "Selection outside results",
            "Clear search",
            r#"data-state="unallocated""#,
            "Storage · 0 GB used",
            "No capacity allocated",
        ],
    );
    assert_lacks(&html, &["<meter", "data-record-id"]);
}

#[test]
fn empty_collection_and_no_selection_leave_the_caller_placeholder_visible() {
    let html = render(|| {
        rsx! {
            RecordsWorkspace {
                title: "Accounts", search_id: "new-account-filter",
                records: Vec::<RecordSummary>::new(),
                query: "", on_query_change: |_| {},
                selected_id: None::<String>, on_select: |_| {},
                p { "Add an account to start" }
            }
        }
    });
    assert_has(
        &html,
        &[r#"value="""#, "No records yet", "Add an account to start"],
    );
    assert_lacks(
        &html,
        &["Clear search", "aria-current", "Selection outside results"],
    );
}

#[test]
fn an_external_filter_can_hide_all_records_without_emptying_the_source() {
    let html = render(|| {
        rsx! {
            RecordsWorkspace {
                title: "Teams", search_id: "team-search",
                records: Vec::<RecordSummary>::new(), has_active_filters: true,
                query: "", on_query_change: |_| {},
                selected_id: Some("design".to_string()), on_select: |_| {},
                p { "Draft for Design Ops" }
            }
        }
    });
    assert_has(
        &html,
        &[
            "No matching records",
            "Selection outside results",
            "Draft for Design Ops",
        ],
    );
    assert_lacks(&html, &["No records yet", "Clear search"]);
}

#[test]
fn preset_inherits_on_the_server_before_browser_storage_is_available() {
    let html = render(|| {
        let choice = use_persisted_preset("seats", |_| Some(PresentationPreset::default()));
        rsx! {
            ThemeScope { density: Some(Density::Compact), surface: Some(SurfaceStyle::square()),
                ThemeScope { preset: choice.preset,
                    CapacityInspector { title: "Engineering", label: "Licences", unit: "seats",
                        used: 5u32, limit: 5u32 }
                }
            }
        }
    });
    assert_eq!(html.matches(r#"data-density="compact""#).count(), 2);
    assert_has(
        &html,
        &[
            r#"data-surface-corners="square""#,
            r#"data-state="full""#,
            "At capacity",
        ],
    );
}
