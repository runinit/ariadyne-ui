//! Server-rendered markup contract for `AspectRatio`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_single_root_with_default_ratio_and_upstream_attrs() {
    let html = render(|| {
        rsx! {
            AspectRatio {
                span { "16:9 frame" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="aspect-ratio""#,
            r#"data-part="root""#,
            r#"class="v-ratio""#,
            "--ar:1.7777777777777777",
            "<span>16:9 frame</span>",
        ],
    );
    assert_lacks(&html, &["padding-bottom", " -default"]);
    assert_eq!(html.matches("<div").count(), 1);
}

#[test]
fn renders_all_variants_with_exact_modifier_classes() {
    let html = render(|| {
        rsx! {
            AspectRatio { id: "v-default", variant: AspectRatioVariant::Default }
            AspectRatio { id: "v-pink", variant: AspectRatioVariant::Pink }
            AspectRatio { id: "v-yellow", variant: AspectRatioVariant::Yellow }
            AspectRatio { id: "v-blue", variant: AspectRatioVariant::Blue }
            AspectRatio { id: "v-olive", variant: AspectRatioVariant::Olive }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-ratio" data-part="root" data-slot="aspect-ratio" id="v-default""#,
            r#"class="v-ratio -pink" data-part="root" data-slot="aspect-ratio" id="v-pink""#,
            r#"class="v-ratio -yellow" data-part="root" data-slot="aspect-ratio" id="v-yellow""#,
            r#"class="v-ratio -blue" data-part="root" data-slot="aspect-ratio" id="v-blue""#,
            r#"class="v-ratio -olive" data-part="root" data-slot="aspect-ratio" id="v-olive""#,
        ],
    );
    assert_eq!(html.matches(r#"data-slot="aspect-ratio""#).count(), 5);
}

#[test]
fn supports_custom_ratio_and_falls_back_on_invalid_values() {
    let square = render(|| rsx! { AspectRatio { ratio: 1.0 } });
    assert_has(&square, &["--ar:1"]);

    let cinema = render(|| rsx! { AspectRatio { ratio: 21.0 / 9.0 } });
    assert_has(&cinema, &["--ar:2.3333333333333335"]);

    let invalid = render(|| {
        rsx! {
            AspectRatio { ratio: 0.0 }
            AspectRatio { ratio: -2.0 }
            AspectRatio { ratio: f64::NAN }
            AspectRatio { ratio: f64::INFINITY }
            AspectRatio { ratio: f64::NEG_INFINITY }
        }
    });
    assert_eq!(invalid.matches("--ar:1.7777777777777777").count(), 5);
}

#[test]
fn merges_caller_class_style_and_attribute_overrides() {
    let html = render(|| {
        rsx! {
            AspectRatio {
                variant: AspectRatioVariant::Blue,
                ratio: 4.0 / 3.0,
                class: "extra-frame",
                id: "hero-ratio",
                "data-slot": "custom-ratio",
                role: "img",
                "aria-label": "Preview frame",
                style: "--ar:2;max-width:320px",
                span { "Preview" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-ratio -blue extra-frame""#,
            r#"id="hero-ratio""#,
            r#"data-slot="custom-ratio""#,
            r#"data-part="root""#,
            r#"role="img""#,
            r#"aria-label="Preview frame""#,
            "--ar:1.3333333333333333;--ar:2;max-width:320px",
        ],
    );
}
