//! SSR markup tests for [`MetaBalls`].

use cojeev_ui::ui::{MetaBalls, ReferenceFieldTone};
use dioxus::prelude::*;

fn render<P: Clone + 'static>(component: fn(P) -> Element, props: P) -> String {
    let mut dom = VirtualDom::new_with_props(component, props);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn meta_balls_renders_default_surface_and_canvas() {
    #[component]
    fn App() -> Element {
        rsx! { MetaBalls {} }
    }
    let html = render(|()| rsx! { App {} }, ());
    assert!(html.contains("v-meta-balls"), "html: {html}");
    assert!(html.contains(r#"data-slot="meta-balls""#), "html: {html}");
    assert!(html.contains(r#"data-tone="pink""#), "html: {html}");
    assert!(html.contains(r#"aria-hidden="true""#), "html: {html}");
    assert!(html.contains("<canvas"), "html: {html}");
}

#[test]
fn meta_balls_paused_tone_height_and_caller_attributes() {
    #[component]
    fn App() -> Element {
        rsx! {
            MetaBalls {
                id: "mb-study",
                class: "extra",
                paused: true,
                tone: ReferenceFieldTone::Blue,
                height: 80.0,
                span { "Overlay" }
            }
        }
    }
    let html = render(|()| rsx! { App {} }, ());
    assert!(html.contains(r#"id="mb-study""#), "html: {html}");
    assert!(html.contains("v-meta-balls"), "html: {html}");
    assert!(html.contains("extra"), "html: {html}");
    assert!(html.contains(r#"data-running="false""#), "html: {html}");
    assert!(html.contains(r#"data-tone="blue""#), "html: {html}");
    assert!(html.contains("min-height:120px"), "html: {html}");
    assert!(html.contains("Overlay"), "html: {html}");
}

#[test]
fn meta_balls_clamps_height_upper_bound() {
    #[component]
    fn App() -> Element {
        rsx! { MetaBalls { height: 2400.0 } }
    }
    let html = render(|()| rsx! { App {} }, ());
    assert!(html.contains("min-height:1000px"), "html: {html}");
}
