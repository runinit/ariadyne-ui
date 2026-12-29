//! Resting scene accessibility and caller attributes for GrainDissolve.

use crate::common;

use ariadyne_ui::ui::{GrainDissolve, ReferenceFieldTone};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn scenes(active: bool) -> Element {
    rsx! {
        GrainDissolve {
            active,
            first: rsx! { button { "First action" } },
            second: rsx! { button { "Second action" } },
        }
    }
}

#[test]
fn only_the_outgoing_scene_is_hidden_and_inert_for_both_targets() {
    for (active, html, outgoing, selected) in [
        (
            false,
            render(|| scenes(false)),
            "Second action",
            "First action",
        ),
        (
            true,
            render(|| scenes(true)),
            "First action",
            "Second action",
        ),
    ] {
        assert_has(
            &html,
            &[
                r#"data-slot="grain-dissolve""#,
                &format!(r#"data-active="{active}""#),
                "--gallery-pigment:var(--v-pink)",
                r#"aria-hidden="false""#,
                selected,
            ],
        );
        assert_lacks(&html, &["<svg", "v-grain-dissolve__field"]);
        assert_eq!(html.matches(" inert=").count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 1, "{html}");
        let hidden = html
            .split("<div")
            .find(|layer| layer.contains(r#"aria-hidden="true""#))
            .unwrap();
        assert_has(hidden, &[" inert=true", outgoing]);
        assert_lacks(hidden, &[selected]);
    }
}

#[test]
fn caller_attributes_and_style_survive_the_pigment() {
    let html = render(|| {
        rsx! {
            GrainDissolve {
                active: false,
                first: rsx! { "One" },
                second: rsx! { "Two" },
                tone: ReferenceFieldTone::Blue,
                id: "study",
                class: "custom",
                style: "max-width:32rem",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="study""#,
            r#"class="v-grain-dissolve custom""#,
            "max-width:32rem",
            "--gallery-pigment:var(--v-blue)",
        ],
    );
}
