//! Server-rendered field and foreground content of `Strands`.

use crate::common;

use ariadyne_ui::ui::{ReferenceFieldTone, Strands};
use common::{assert_has, render};
use dioxus::prelude::*;

#[test]
fn renders_a_decorative_canvas_at_rest() {
    let html = render(|| rsx! { Strands {} });
    assert_has(
        &html,
        &[
            r#"class="v-strands""#,
            r#"data-slot="strands""#,
            r#"data-running="false""#,
            r#"data-tone="pink""#,
            r#"<canvas aria-hidden="true""#,
            "height:320px;",
        ],
    );
}

#[test]
fn forwards_tone_content_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            Strands {
                paused: true,
                tone: ReferenceFieldTone::Blue,
                id: "study",
                class: "mine",
                style: "padding:8px",
                span { "Foreground" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="study""#,
            r#"class="v-strands mine""#,
            r#"data-tone="blue""#,
            r#"data-running="false""#,
            "height:320px;",
            "padding:8px",
            "<span>Foreground</span>",
        ],
    );
}

#[test]
fn clamps_height_at_both_bounds() {
    let short = render(|| rsx! { Strands { height: 1.0 } });
    let tall = render(|| rsx! { Strands { height: 1200.0 } });
    assert_has(&short, &["height:120px;"]);
    assert_has(&tall, &["height:1000px;"]);
}
