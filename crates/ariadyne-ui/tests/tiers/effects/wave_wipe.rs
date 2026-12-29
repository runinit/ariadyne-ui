//! SSR contract for the selected scene, outgoing controls, clip path and caller attributes.

use crate::common;

use ariadyne_ui::ui::WaveWipe;
use common::*;
use dioxus::prelude::*;

fn scenes<const ACTIVE: bool>() -> Element {
    rsx! {
        WaveWipe {
            active: ACTIVE,
            first: rsx! { button { "First action" } },
            second: rsx! { button { "Second action" } },
        }
    }
}

#[test]
fn only_the_outgoing_scene_is_hidden_and_inert() {
    for (active, html) in [
        (false, render(scenes::<false>)),
        (true, render(scenes::<true>)),
    ] {
        assert_has(
            &html,
            &[
                r#"data-slot="wave-wipe""#,
                &format!(r#"data-active="{active}""#),
                r#"aria-hidden="false""#,
                r#"clipPathUnits="objectBoundingBox""#,
                "First action",
                "Second action",
            ],
        );
        assert_lacks(&html, &["v-wave-wipe__field", "<polyline"]);
        assert_eq!(html.matches(" inert=true").count(), 1, "{html}");
        assert_eq!(
            html.matches(r#"<div class="v-wave-wipe__layer" aria-hidden="true""#)
                .count(),
            1,
            "{html}"
        );
        let hidden = html
            .split("<div")
            .find(|tag| tag.contains(r#"class="v-wave-wipe__layer" aria-hidden="true""#))
            .unwrap_or_default()
            .split("</div>")
            .next()
            .unwrap_or_default();
        let (outgoing, incoming) = if active {
            ("First action", "Second action")
        } else {
            ("Second action", "First action")
        };
        assert_has(hidden, &[" inert=true", outgoing]);
        assert_lacks(hidden, &[incoming]);
    }
}

#[test]
fn settled_layers_match_upstream_clip_and_opacity() {
    let inactive = render(scenes::<false>);
    assert_has(
        &inactive,
        &["transform:translateY(0%);opacity:1", "clip-path:url(#wave-"],
    );
    let active = render(scenes::<true>);
    assert_has(&active, &["transform:translateY(-8%);opacity:0"]);
    assert_lacks(&active, &["clip-path:url(#"]);
}

#[test]
fn forwards_caller_attributes_and_combines_styles() {
    let html = render(|| {
        rsx! {
            WaveWipe {
                active: false,
                first: rsx! { "First" },
                second: rsx! { "Second" },
                id: "study",
                class: "custom",
                padding: "8px",
                style: "margin:auto",
                "data-study": "one",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="study""#,
            r#"class="v-wave-wipe custom""#,
            r#"style="padding:8px;margin:auto""#,
            r#"data-study="one""#,
        ],
    );
}
