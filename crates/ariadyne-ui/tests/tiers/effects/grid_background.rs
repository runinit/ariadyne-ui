//! SSR markup tests for [`ariadyne_ui::ui::GridBackground`].

use ariadyne_ui::ui::GridBackground;
use dioxus::prelude::*;

fn render(element: Element) -> String {
    let mut dom = VirtualDom::new_with_props(|e: Element| e, element);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn renders_default_grid_pattern_background() {
    let html = render(rsx! { GridBackground {} });
    assert!(html.contains(r#"data-slot="pattern-background""#), "{html}");
    assert!(html.contains(r#"data-pattern="grid""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains("v-pattern-background"), "{html}");
    assert!(html.contains("--pattern-spacing:24px"), "{html}");
    assert!(html.contains("--pattern-color:var(--v-text-3)"), "{html}");
    assert!(html.contains("opacity:0.12"), "{html}");
    assert!(!html.contains("<svg"), "{html}");
}

#[test]
fn forwards_spacing_opacity_color_and_merges_attributes() {
    let html = render(rsx! {
        GridBackground {
            spacing: 32.0,
            opacity: 0.2,
            color: "currentColor".to_string(),
            id: "my-grid",
            class: "custom-grid",
            style: "pointer-events: none;",
        }
    });
    assert!(html.contains(r#"id="my-grid""#), "{html}");
    assert!(html.contains("v-pattern-background"), "{html}");
    assert!(html.contains("custom-grid"), "{html}");
    assert!(html.contains("--pattern-spacing:32px"), "{html}");
    assert!(html.contains("--pattern-color:currentColor"), "{html}");
    assert!(html.contains("opacity:0.2"), "{html}");
    assert!(html.contains("pointer-events: none"), "{html}");
}
