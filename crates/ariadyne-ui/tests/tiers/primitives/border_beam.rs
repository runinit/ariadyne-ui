//! Resting server markup, attribute forwarding and child semantics.

use crate::common;
use ariadyne_ui::ui::BorderBeam;
use common::*;
use dioxus::prelude::*;

#[test]
fn an_initial_key_never_starts_a_trace_or_hides_content() {
    let html = render(|| {
        rsx! {
            BorderBeam { replay_key: 42_u64,
                button { r#type: "button", "Inspect release" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="border-beam""#,
            r#"<button type="button">Inspect release</button>"#,
        ],
    );
    assert_lacks(
        &html,
        &["aria-hidden", "tabindex", "data-replay", "<svg", "role="],
    );
}

#[test]
fn the_caller_names_and_styles_the_panel() {
    let html = render(|| {
        rsx! {
            BorderBeam {
                replay_key: 0_u64,
                class: "review",
                role: "group",
                aria_label: "Candidate",
                style: "--beam-radius:12px",
                "data-slot": "release",
                "Ready"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-border-beam review""#,
            r#"role="group""#,
            r#"aria-label="Candidate""#,
            "--beam-radius:12px",
            r#"data-slot="release""#,
            "Ready",
        ],
    );
    assert_lacks(&html, &["data-replay", r#"data-slot="border-beam""#]);
}
