//! Markup tests for [`GhostCursor`].

use cojeev_ui::ui::{GhostCursor, ReferenceFieldTone};
use dioxus::prelude::*;

fn render(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|props: Element| props, element);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn ghost_cursor_renders_default_markup() {
    let html = render(rsx! {
        GhostCursor {
            paused: true,
        }
    });

    assert!(
        html.contains(r#"class="v-reference-field v-ghost-cursor""#),
        "missing class: {html}"
    );
    assert!(
        html.contains(r#"data-slot="ghost-cursor""#),
        "missing data-slot: {html}"
    );
    assert!(
        html.contains(r#"data-running="false""#),
        "missing data-running: {html}"
    );
    assert!(
        html.contains(r#"data-tone="pink""#),
        "missing data-tone: {html}"
    );
    assert!(
        html.contains(r#"aria-hidden="true""#),
        "missing canvas aria-hidden: {html}"
    );
    assert!(
        html.contains("height:320px"),
        "missing default height: {html}"
    );
}

#[test]
fn ghost_cursor_respects_tone_height_clamping_and_caller_attributes() {
    let html = render(rsx! {
        GhostCursor {
            id: "my-ghost",
            class: "extra-field",
            tone: ReferenceFieldTone::Blue,
            height: 2000.0,
            paused: true,
            style: "margin-top:8px",
        }
    });

    assert!(html.contains(r#"id="my-ghost""#), "missing id: {html}");
    assert!(
        html.contains("v-reference-field v-ghost-cursor extra-field"),
        "missing merged class: {html}"
    );
    assert!(
        html.contains(r#"data-tone="blue""#),
        "missing blue tone: {html}"
    );
    assert!(
        html.contains("height:1000px"),
        "height not clamped to 1000px: {html}"
    );
    assert!(
        html.contains("margin-top:8px"),
        "missing merged style: {html}"
    );

    let low = render(rsx! {
        GhostCursor {
            height: 40.0,
            paused: true,
        }
    });
    assert!(
        low.contains("height:120px"),
        "height not clamped to 120px: {low}"
    );
}
