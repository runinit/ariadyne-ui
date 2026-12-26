//! SSR contract for the selected scene, outgoing controls and caller attributes.

mod common;

use cojeev_ui::ui::DitherDissolve;
use common::*;
use dioxus::prelude::*;

fn scenes<const ACTIVE: bool>() -> Element {
    rsx! {
        DitherDissolve {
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
                r#"data-slot="dither-dissolve""#,
                &format!(r#"data-active="{active}""#),
                r#"aria-hidden="false""#,
                "First action",
                "Second action",
            ],
        );
        assert_lacks(&html, &["<svg", "v-dither-dissolve__field"]);
        assert_eq!(html.matches(r#" inert="true""#).count(), 1, "{html}");
        assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 1, "{html}");
        let hidden = html
            .split("<div")
            .find(|tag| tag.contains(r#"aria-hidden="true""#))
            .unwrap_or_default()
            .split("</div>")
            .next()
            .unwrap_or_default();
        let (outgoing, incoming) = if active {
            ("First action", "Second action")
        } else {
            ("Second action", "First action")
        };
        assert_has(hidden, &[r#" inert="true""#, outgoing]);
        assert_lacks(hidden, &[incoming]);
    }
}

#[test]
fn forwards_caller_attributes_and_combines_styles() {
    let html = render(|| {
        rsx! {
            DitherDissolve {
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
            r#"class="v-dither-dissolve custom""#,
            r#"style="padding:8px;margin:auto""#,
            r#"data-study="one""#,
        ],
    );
}
