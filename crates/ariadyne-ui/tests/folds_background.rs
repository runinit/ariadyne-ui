//! SSR markup tests for [`FoldsBackground`].

use ariadyne_ui::ui::FoldsBackground;
use dioxus::prelude::*;

fn render<P: Clone + PartialEq + 'static>(app: fn(P) -> Element, props: P) -> String {
    let mut dom = VirtualDom::new_with_props(app, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[derive(Clone, PartialEq, Props)]
struct WrapperProps {
    spacing: Option<f64>,
    opacity: Option<f64>,
    color: Option<String>,
    class: Option<String>,
    style: Option<String>,
    id: Option<String>,
}

fn default_case(_: ()) -> Element {
    rsx! {
        FoldsBackground {}
    }
}

fn custom_case(props: WrapperProps) -> Element {
    let spacing = props.spacing.unwrap_or(24.0);
    let opacity = props.opacity.unwrap_or(0.12);
    let color = props.color.unwrap_or_else(|| "var(--v-text-3)".to_string());
    rsx! {
        FoldsBackground {
            spacing,
            opacity,
            color,
            id: props.id,
            class: props.class,
            style: props.style,
        }
    }
}

#[test]
fn renders_folds_pattern_defaults() {
    let html = render(default_case, ());
    assert!(html.contains(r#"data-slot="pattern-background""#));
    assert!(html.contains(r#"data-pattern="folds""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains("--pattern-spacing:24px"));
    assert!(html.contains("--pattern-color:var(--v-text-3)"));
    assert!(html.contains("opacity:0.12"));
}

#[test]
fn forwards_spacing_opacity_color_and_merges_caller_attributes() {
    let html = render(
        custom_case,
        WrapperProps {
            spacing: Some(36.0),
            opacity: Some(0.25),
            color: Some("#112233".to_string()),
            id: Some("custom-folds".to_string()),
            class: Some("extra-class".to_string()),
            style: Some("z-index: 2".to_string()),
        },
    );
    assert!(html.contains(r#"data-slot="pattern-background""#));
    assert!(html.contains(r#"data-pattern="folds""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains(r#"id="custom-folds""#));
    assert!(html.contains("v-pattern-background"));
    assert!(html.contains("extra-class"));
    assert!(html.contains("--pattern-spacing:36px"));
    assert!(html.contains("--pattern-color:#112233"));
    assert!(html.contains("opacity:0.25"));
    assert!(html.contains("z-index: 2"));
}
