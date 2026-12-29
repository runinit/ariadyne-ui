//! SSR markup tests for `MagicRings`.

use ariadyne_ui::ui::{MagicRings, ReferenceFieldTone};
use dioxus::prelude::*;

fn render(element: Element) -> String {
    dioxus_ssr::render_element(element)
}

#[test]
fn magic_rings_default_markup() {
    let html = render(rsx! { MagicRings {} });
    assert!(html.contains("v-magic-rings"), "html: {html}");
    assert!(html.contains(r#"data-slot="magic-rings""#), "html: {html}");
    assert!(html.contains(r#"data-tone="pink""#), "html: {html}");
    assert!(html.contains(r#"aria-hidden="true""#), "html: {html}");
    assert!(html.contains("<canvas"), "html: {html}");
}

#[test]
fn magic_rings_paused_and_tone() {
    let html = render(rsx! {
        MagicRings {
            paused: true,
            tone: ReferenceFieldTone::Blue,
            height: 240.0,
        }
    });
    assert!(html.contains(r#"data-running="false""#), "html: {html}");
    assert!(html.contains(r#"data-tone="blue""#), "html: {html}");
    assert!(html.contains("240px"), "html: {html}");
}

#[test]
fn magic_rings_clamps_height() {
    let low = render(rsx! { MagicRings { height: 20.0 } });
    assert!(low.contains("120px"), "low: {low}");

    let high = render(rsx! { MagicRings { height: 5000.0 } });
    assert!(high.contains("1000px"), "high: {high}");
}

#[test]
fn magic_rings_merges_caller_attributes() {
    let html = render(rsx! {
        MagicRings {
            id: "rings-demo",
            class: "custom-rings",
            "data-testid": "rings",
        }
    });
    assert!(html.contains(r#"id="rings-demo""#), "html: {html}");
    assert!(html.contains("v-magic-rings"), "html: {html}");
    assert!(html.contains("custom-rings"), "html: {html}");
    assert!(html.contains(r#"data-testid="rings""#), "html: {html}");
}
