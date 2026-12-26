//! SSR markup tests for [`SproutsBackground`].

use ariadyne_ui::ui::{SproutsBackground, SproutsBackgroundProps};
use dioxus::prelude::*;

fn render<P: Clone + PartialEq + 'static>(component: fn(P) -> Element, props: P) -> String {
    let mut dom = VirtualDom::new_with_props(component, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn renders_sprouts_pattern_defaults() {
    let html = render(
        SproutsBackground,
        SproutsBackgroundProps {
            spacing: 24.0,
            opacity: 0.12,
            color: "var(--v-text-3)".to_string(),
            attributes: vec![],
        },
    );

    assert!(html.contains(r#"data-slot="pattern-background""#));
    assert!(html.contains(r#"data-pattern="sprouts""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains("--pattern-spacing:24px"));
    assert!(html.contains("--pattern-color:var(--v-text-3)"));
    assert!(html.contains("opacity:0.12"));
}

#[test]
fn forwards_spacing_opacity_color_and_merges_caller_attributes() {
    let html = render(
        SproutsBackground,
        SproutsBackgroundProps {
            spacing: 32.0,
            opacity: 0.25,
            color: "rebeccapurple".to_string(),
            attributes: vec![
                Attribute::new("id", "sprouts-layer", None, false),
                Attribute::new("class", "custom-layer", None, false),
                Attribute::new("style", "z-index: 2", None, false),
                Attribute::new("data-custom", "yes", None, false),
            ],
        },
    );

    assert!(html.contains(r#"data-slot="pattern-background""#));
    assert!(html.contains(r#"data-pattern="sprouts""#));
    assert!(html.contains(r#"id="sprouts-layer""#));
    assert!(html.contains(r#"data-custom="yes""#));
    assert!(html.contains("v-pattern-background"));
    assert!(html.contains("custom-layer"));
    assert!(html.contains("--pattern-spacing:32px"));
    assert!(html.contains("--pattern-color:rebeccapurple"));
    assert!(html.contains("opacity:0.25"));
    assert!(html.contains("z-index: 2"));
}
