//! SSR markup tests for [`ContoursBackground`].

use ariadyne_ui::ui::ContoursBackground;
use dioxus::prelude::*;

fn render_default() -> String {
    let mut dom = VirtualDom::new(|| rsx! { ContoursBackground {} });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn renders_contours_pattern_background_defaults() {
    let html = render_default();
    assert!(html.contains(r#"data-slot="pattern-background""#));
    assert!(html.contains(r#"data-pattern="contours""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains("--pattern-spacing:24px"));
    assert!(html.contains("--pattern-color:var(--v-text-3)"));
    assert!(html.contains("opacity:0.12"));
}

#[test]
fn forwards_spacing_opacity_color_and_merges_caller_attributes() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ContoursBackground {
                spacing: 32.0,
                opacity: 0.25,
                color: "var(--v-accent)".to_string(),
                id: "my-contours",
                class: "extra-class",
                style: "z-index:0",
            }
        }
    });
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);

    assert!(html.contains(r#"data-slot="pattern-background""#));
    assert!(html.contains(r#"data-pattern="contours""#));
    assert!(html.contains(r#"id="my-contours""#));
    assert!(html.contains("v-pattern-background"));
    assert!(html.contains("extra-class"));
    assert!(html.contains("--pattern-spacing:32px"));
    assert!(html.contains("--pattern-color:var(--v-accent)"));
    assert!(html.contains("opacity:0.25"));
    assert!(html.contains("z-index:0"));
}
