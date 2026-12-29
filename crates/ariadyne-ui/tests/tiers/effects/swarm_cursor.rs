//! Server-rendered markup of the swarm field and its optional content.

use crate::common;

use ariadyne_ui::ui::{ReferenceFieldTone, SwarmCursor};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn default_field_is_still_and_decorative() {
    let html = render(|| rsx! { SwarmCursor {} });
    assert_has(
        &html,
        &[
            r#"class="v-swarm-cursor""#,
            r#"data-slot="swarm-cursor""#,
            r#"data-running="false""#,
            r#"data-tone="pink""#,
            "height:320px",
            r#"<canvas aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &["tabindex", "z-index:1"]);
}

#[test]
fn forwards_tone_content_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            SwarmCursor {
                paused: true,
                tone: ReferenceFieldTone::Blue,
                class: "study",
                style: "margin:8px",
                id: "flock",
                button { "Scatter" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-swarm-cursor study""#,
            r#"id="flock""#,
            r#"data-tone="blue""#,
            r#"data-running="false""#,
            "height:320px",
            "margin:8px",
            "<button>Scatter</button>",
        ],
    );
}

#[test]
fn clamps_the_field_height() {
    let short = render(|| rsx! { SwarmCursor { height: 10.0 } });
    let tall = render(|| rsx! { SwarmCursor { height: 1200.0 } });
    assert_has(&short, &["height:120px"]);
    assert_has(&tall, &["height:1000px"]);
}
