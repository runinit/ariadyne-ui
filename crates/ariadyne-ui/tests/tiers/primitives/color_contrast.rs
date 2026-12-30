//! Server-rendered contrast verdicts and caller attributes.

use crate::common;

use ariadyne_ui::{theme::Rgb, ui::ColorContrast};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn checks_unrounded_ratios_at_both_text_thresholds() {
    let html = render(|| {
        rsx! {
            for ink in ["#70787c", "#70787d", "#959593", "#959594"] {
                div {
                    ColorContrast { foreground: Rgb::parse_hex(ink).unwrap(), background: Rgb::WHITE }
                }
            }
        }
    });
    assert_has(&html, &[r#"data-slot="color-contrast""#]);
    let mut pairs = html.split("</div>");
    for (level, ratio, verdict) in [
        ("normal", "4.50:1", "Meets AA for normal and large text"),
        ("large-only", "4.49:1", "Meets AA for large text only"),
        ("large-only", "3.00:1", "Meets AA for large text only"),
        ("below", "2.99:1", "Below AA for all text sizes"),
    ] {
        assert_has(
            pairs.next().unwrap(),
            &[&format!(r#"data-level="{level}""#), ratio, verdict],
        );
    }
    assert_lacks(&html, &["aria-live", "role=", "style="]);
}

#[test]
fn forwards_caller_attributes_and_uses_theme_colours_even_for_identical_inputs() {
    let html = render(|| {
        rsx! {
            ColorContrast {
                foreground: Rgb::WHITE,
                background: Rgb::WHITE,
                class: "mine",
                aria_describedby: "details",
                "data-slot": "custom",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-color-contrast mine""#,
            r#"aria-describedby="details""#,
            r#"data-slot="custom""#,
            "1.00:1",
            "Below AA for all text sizes",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="color-contrast""#, "style="]);
}
