//! SSR markup tests for [`ContourField`].

use ariadyne_ui::ui::{ContourField, living_shader::FieldTone};
use dioxus::prelude::*;

fn render<P: Clone + 'static>(component: fn(P) -> Element, props: P) -> String {
    let mut dom = VirtualDom::new_with_props(component, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn contour_field_server_renders_accessible_decoration_with_still_artwork() {
    #[component]
    fn App() -> Element {
        rsx! {
            ContourField {
                speed: f64::NAN,
                intensity: f64::INFINITY,
                tone: FieldTone::Cool,
                paused: true,
            }
        }
    }

    let html = render(|()| rsx! { App {} }, ());
    assert!(html.contains(r#"aria-hidden="true""#), "html: {html}");
    assert!(html.contains("inert"), "html: {html}");
    assert!(html.contains(r#"data-renderer="pending""#), "html: {html}");
    assert!(html.contains(r#"data-tone="cool""#), "html: {html}");
    assert!(html.contains(r#"data-moving="false""#), "html: {html}");
    assert!(
        html.contains(r#"data-slot="contour-field""#),
        "html: {html}"
    );
    assert!(
        html.contains(r#"data-slot="field-fallback""#),
        "html: {html}"
    );
    assert!(html.contains(r#"data-slot="field-canvas""#), "html: {html}");
    assert!(
        !html.contains("NaN") && !html.contains("Infinity") && !html.contains("undefined"),
        "html: {html}"
    );
    assert_eq!(html, render(|()| rsx! { App {} }, ()));
}

#[test]
fn contour_field_merges_caller_class_style_and_attributes() {
    #[component]
    fn App() -> Element {
        rsx! {
            ContourField {
                id: "cf-hero",
                class: "custom-layer",
                style: "z-index:2;",
                "data-testid": "cf-test",
                intensity: 0.5,
                tone: FieldTone::Warm,
            }
        }
    }

    let html = render(|()| rsx! { App {} }, ());
    assert!(html.contains(r#"id="cf-hero""#), "html: {html}");
    assert!(html.contains("v-contour-field"), "html: {html}");
    assert!(html.contains("custom-layer"), "html: {html}");
    assert!(html.contains("--field-intensity:0.5"), "html: {html}");
    assert!(html.contains("z-index:2"), "html: {html}");
    assert!(html.contains(r#"data-testid="cf-test""#), "html: {html}");
    assert!(html.contains(r#"data-tone="warm""#), "html: {html}");
}
