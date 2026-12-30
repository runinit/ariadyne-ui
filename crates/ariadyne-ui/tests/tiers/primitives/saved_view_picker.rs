//! Controlled saved view markup, invalid catalogs and caller composition.

use crate::common;

use ariadyne_ui::blocks::{RecordSummary, SavedViewPicker};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn unexpected_selection(_: String) {
    panic!("render must not dispatch");
}

fn selected_option(html: &str) -> &str {
    let mut selected = html.split("<option ").skip(1).filter_map(|part| {
        let (option, _) = part.split_once("</option>")?;
        let (attrs, _) = option.split_once('>')?;
        attrs.contains(" selected").then_some(option)
    });
    match (selected.next(), selected.next()) {
        (Some(option), None) => option,
        _ => panic!("Expected one selected option in {html}"),
    }
}

#[test]
fn named_view_has_a_label_and_accepts_actions_and_attributes() {
    let html = render(|| {
        rsx! {
            SavedViewPicker {
                select_id: "team-view", label: "Team view", class: "custom", id: "picker",
                views: vec![RecordSummary::new("all", "All teams"), RecordSummary::new("ops", "Operations")],
                selected_id: Some("ops".to_string()), on_select: unexpected_selection,
                button { r#type: "button", "Rename" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-block-saved-view-picker custom""#,
            r#"data-slot="saved-view-picker""#,
            r#"id="picker""#,
            r#"for="team-view""#,
            "Team view",
            r#"id="team-view""#,
            "Rename",
            "All teams",
        ],
    );
    assert_has(selected_option(&html), &[r#"value="ops""#, "Operations"]);
    assert_lacks(&html, &[" name="]);
}

#[test]
fn stale_and_ambiguous_views_do_not_fall_back_to_the_first_record() {
    let html = render(|| {
        rsx! {
            SavedViewPicker {
                select_id: "orders", label: "Orders",
                views: vec![
                    RecordSummary::new("open", "Open orders"), RecordSummary::new("old", "First"),
                    RecordSummary::new("old", "Second"), RecordSummary::new("  ", "Blank"),
                    RecordSummary::new("x\ny", "Control"), RecordSummary::new("unnamed", " "),
                ],
                selected_id: Some("old".to_string()), on_select: unexpected_selection,
            }
        }
    });
    assert_has(
        selected_option(&html),
        &[r#"value="""#, "disabled", "Custom"],
    );
    assert_has(&html, &["Open orders"]);
    assert_lacks(&html, &["First", "Second", "Blank", "Control", "unnamed"]);
    assert_lacks(html.split("<option").next().unwrap(), &["disabled"]);
}

#[test]
fn empty_and_locked_pickers_disable_the_select() {
    let html = render(|| {
        rsx! {
            SavedViewPicker {
                select_id: "empty", label: "Empty", views: Vec::<RecordSummary>::new(),
                selected_id: None::<String>, on_select: |_| {},
            }
            SavedViewPicker {
                select_id: "locked", label: "Locked", views: vec![RecordSummary::new("all", "All teams")],
                selected_id: Some("all".to_string()), disabled: true, on_select: |_| {},
            }
        }
    });
    let selects: Vec<_> = html.split("<select ").skip(1).collect();
    assert_eq!(selects.len(), 2);
    for select in &selects {
        assert_has(select.split('>').next().unwrap(), &["disabled"]);
    }
    assert_has(selected_option(selects[0]), &["Custom"]);
    assert_has(selected_option(selects[1]), &["All teams"]);
}
