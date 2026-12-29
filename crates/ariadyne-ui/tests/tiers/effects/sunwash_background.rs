//! Markup and forwarding contract for the decorative Sunwash layer.

use crate::common;

use ariadyne_ui::ui::SunwashBackground;
use common::{assert_has, render};
use dioxus::prelude::*;

#[test]
fn defaults_to_a_decorative_sunwash() {
    let html = render(|| rsx! { SunwashBackground {} });
    let host = html.split_once('>').unwrap().0;
    assert_has(
        host,
        &[
            r#"data-slot="pattern-background""#,
            r#"data-pattern="sunwash""#,
            r#"aria-hidden="true""#,
            "--pattern-spacing:24px",
            "--pattern-color:var(--v-text-3)",
            "opacity:0.12",
        ],
    );
    assert_has(&html, &["<radialGradient", r#"width="384""#]);
}

#[test]
fn forwards_paint_settings_and_merges_span_attributes() {
    let html = render(|| {
        rsx! {
            SunwashBackground {
                spacing: 20.0,
                opacity: 0.16,
                color: "var(--v-accent)".to_string(),
                id: "wash",
                class: "custom",
                style: "z-index:0",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="wash""#,
            r#"class="v-pattern-background custom""#,
            "z-index:0",
            "--pattern-spacing:20px",
            "--pattern-color:var(--v-accent)",
            "opacity:0.16",
            r#"width="320""#,
        ],
    );
}
