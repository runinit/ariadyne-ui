//! SSR contract for the decorative ripple canvas and its host.

use crate::common;

use ariadyne_ui::ui::{ReferenceFieldTone, RippleDistortion};
use dioxus::prelude::*;

#[test]
fn default_print_is_still_and_decorative() {
    let html = common::render(|| rsx! { RippleDistortion {} });
    common::assert_has(
        &html,
        &[
            r#"class="v-ripple-distortion""#,
            r#"data-slot="ripple-distortion""#,
            r#"data-running="false""#,
            r#"data-tone="pink""#,
            "height:320px",
            r#"<canvas aria-hidden="true""#,
        ],
    );
}

#[test]
fn paused_print_merges_host_attributes_and_keeps_overlay_content() {
    let html = common::render(|| {
        rsx! {
            RippleDistortion {
                paused: true,
                tone: ReferenceFieldTone::Blue,
                height: 80.0,
                id: "print",
                class: "study",
                style: "margin:4px",
                span { "Overlay" }
            }
        }
    });
    common::assert_has(
        &html,
        &[
            r#"class="v-ripple-distortion study""#,
            r#"id="print""#,
            r#"data-tone="blue""#,
            r#"data-running="false""#,
            "height:120px",
            "margin:4px",
            "<span>Overlay</span>",
        ],
    );
}

#[test]
fn oversized_print_is_capped() {
    let html = common::render(|| rsx! { RippleDistortion { height: 1200.0 } });
    common::assert_has(&html, &["height:1000px"]);
}
