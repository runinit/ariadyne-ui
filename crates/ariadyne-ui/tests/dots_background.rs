//! SSR markup tests for [`DotsBackground`].

use ariadyne_ui::ui::DotsBackground;
use dioxus::prelude::*;

fn render(vnode: fn() -> Element) -> String {
    dioxus_ssr::render_element(vnode())
}

#[test]
fn renders_dots_pattern_with_defaults() {
    fn app() -> Element {
        rsx! { DotsBackground {} }
    }
    let html = render(app);
    assert!(html.contains(r#"data-slot="pattern-background""#), "{html}");
    assert!(html.contains(r#"data-pattern="dots""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains("--pattern-spacing:24px"), "{html}");
    assert!(html.contains("--pattern-color:var(--v-text-3)"), "{html}");
    assert!(html.contains("opacity:0.12"), "{html}");
}

#[test]
fn forwards_spacing_opacity_color_and_merges_attributes() {
    fn app() -> Element {
        rsx! {
            DotsBackground {
                spacing: 32.0,
                opacity: 0.25,
                color: "currentColor".to_string(),
                id: "hero-dots",
                class: "extra-class",
                style: "pointer-events: none;",
            }
        }
    }
    let html = render(app);
    assert!(html.contains(r#"data-slot="pattern-background""#), "{html}");
    assert!(html.contains(r#"data-pattern="dots""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains("--pattern-spacing:32px"), "{html}");
    assert!(html.contains("--pattern-color:currentColor"), "{html}");
    assert!(html.contains("opacity:0.25"), "{html}");
    assert!(html.contains(r#"id="hero-dots""#), "{html}");
    assert!(html.contains("extra-class"), "{html}");
    assert!(html.contains("pointer-events: none"), "{html}");
}
