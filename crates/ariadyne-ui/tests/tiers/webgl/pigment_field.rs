//! PigmentField server-rendered decoration, normalization and attribute forwarding.

use crate::common;

use ariadyne_ui::ui::{PigmentField, living_shader::FieldTone};
use common::{assert_has, render};
use dioxus::prelude::*;

#[test]
fn server_renders_accessible_decoration_with_still_artwork() {
    let html = render(|| {
        rsx! {
            PigmentField {
                speed: f64::NAN,
                intensity: f64::INFINITY,
                tone: FieldTone::Cool,
                paused: true,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-pigment-field""#,
            r#"data-slot="pigment-field""#,
            r#"data-tone="cool""#,
            r#"data-renderer="pending""#,
            r#"data-moving="false""#,
            r#"aria-hidden="true""#,
            "inert",
            "--field-intensity:1",
            r#"data-slot="field-fallback""#,
            r#"data-slot="field-canvas""#,
        ],
    );
    assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 2);
    assert!(!html.contains("NaN"));
    assert!(!html.contains("Infinity"));
    assert!(!html.contains("undefined"));
    let second = render(|| {
        rsx! {
            PigmentField {
                speed: f64::NAN,
                intensity: f64::INFINITY,
                tone: FieldTone::Cool,
                paused: true,
            }
        }
    });
    assert_eq!(html, second);
}

#[test]
fn merges_caller_class_style_and_attributes() {
    let html = render(|| {
        rsx! {
            PigmentField {
                intensity: 0.5,
                tone: FieldTone::Warm,
                class: "hero-wash",
                id: "wash",
                style: "opacity:0.75",
                "data-custom": "yes",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-pigment-field hero-wash""#,
            r#"id="wash""#,
            r#"data-tone="warm""#,
            r#"data-custom="yes""#,
            "--field-intensity:0.5",
            "opacity:0.75",
        ],
    );
}
