//! Server-rendered markup and caller attributes for ScrollExpand.

use crate::common;

use ariadyne_ui::ui::ScrollExpand;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn renders_still_surface_with_children() {
    let html = render(|| {
        rsx! {
            ScrollExpand {
                strong { "A little more room." }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="scroll-expand""#,
            r#"data-running="false""#,
            r#"class="v-scroll-expand""#,
            r#"class="v-scroll-expand__surface"><strong>A little more room.</strong>"#,
        ],
    );
    assert_lacks(&html, &["data-progress=", "transform:", "tabindex="]);
}

#[test]
fn merges_caller_attributes_on_the_host() {
    let html = render(|| {
        rsx! {
            ScrollExpand {
                progress: Some(0.25),
                start_scale: 0.5,
                paused: true,
                id: "study",
                class: "custom",
                style: "margin:8px",
                "aria-label": "Expansion",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="study""#,
            r#"class="v-scroll-expand custom""#,
            r#"aria-label="Expansion""#,
            r#"data-running="false""#,
            "margin:8px",
        ],
    );
}
