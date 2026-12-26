//! SSR markup tests for `PebblesBackground`.

use ariadyne_ui::ui::PebblesBackground;
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn renders_pebbles_pattern_with_defaults() {
    let html = render(|| rsx! { PebblesBackground {} });
    assert!(html.contains(r#"data-slot="pattern-background""#), "{html}");
    assert!(html.contains(r#"data-pattern="pebbles""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains("--pattern-spacing:24px"), "{html}");
    assert!(html.contains("--pattern-color:var(--v-text-3)"), "{html}");
    assert!(html.contains("opacity:0.12"), "{html}");
}

#[test]
fn forwards_spacing_opacity_color_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            PebblesBackground {
                spacing: 32.0,
                opacity: 0.25,
                color: "var(--v-accent)".to_string(),
                id: "pebbles-custom",
                class: "extra-layer",
                style: "pointer-events: none;",
                "data-testid": "pebbles-bg",
            }
        }
    });
    assert!(html.contains(r#"data-slot="pattern-background""#), "{html}");
    assert!(html.contains(r#"data-pattern="pebbles""#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains(r#"id="pebbles-custom""#), "{html}");
    assert!(html.contains(r#"data-testid="pebbles-bg""#), "{html}");
    assert!(html.contains("extra-layer"), "{html}");
    assert!(html.contains("v-pattern-background"), "{html}");
    assert!(html.contains("--pattern-spacing:32px"), "{html}");
    assert!(html.contains("--pattern-color:var(--v-accent)"), "{html}");
    assert!(html.contains("opacity:0.25"), "{html}");
    assert!(html.contains("pointer-events: none"), "{html}");
}
