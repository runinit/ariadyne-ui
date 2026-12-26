//! SSR markup tests for [`ImageTrail`].

use cojeev_ui::ui::{ImageTrail, ReferenceFieldTone};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

fn render(element: Element) -> String {
    render_element(element)
}

#[test]
fn image_trail_renders_expected_structure_and_defaults() {
    let html = render(rsx! {
        ImageTrail {
            p { "Trail label" }
        }
    });

    assert!(html.contains(r#"class="v-reference-field v-image-trail""#));
    assert!(html.contains(r#"data-slot="image-trail""#));
    assert!(html.contains(r#"data-running="false""#));
    assert!(html.contains(r#"data-tone="pink""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains("<canvas"));
    assert!(html.contains("Trail label"));
}

#[test]
fn image_trail_clamps_height_and_applies_tone() {
    let low = render(rsx! {
        ImageTrail {
            tone: ReferenceFieldTone::Blue,
            height: 40.0,
        }
    });
    assert!(low.contains(r#"data-tone="blue""#));
    assert!(low.contains("min-height:120px"));

    let high = render(rsx! {
        ImageTrail {
            tone: ReferenceFieldTone::Yellow,
            height: 2000.0,
        }
    });
    assert!(high.contains(r#"data-tone="yellow""#));
    assert!(high.contains("min-height:1000px"));
}

#[test]
fn image_trail_merges_caller_attributes() {
    let html = render(rsx! {
        ImageTrail {
            id: "my-trail",
            class: "custom-trail",
            paused: true,
            "data-test": "ok",
        }
    });

    assert!(html.contains(r#"id="my-trail""#));
    assert!(html.contains("v-reference-field v-image-trail custom-trail"));
    assert!(html.contains(r#"data-running="false""#));
    assert!(html.contains(r#"data-test="ok""#));
}
