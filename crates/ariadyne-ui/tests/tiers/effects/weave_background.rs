//! Markup and caller overrides for the decorative weave background.

use crate::common;

use ariadyne_ui::ui::WeaveBackground;
use common::{assert_has, render};
use dioxus::prelude::*;

#[test]
fn renders_a_decorative_weave_with_default_ink_and_spacing() {
    let html = render(|| rsx! { WeaveBackground {} });
    let (root, paint) = html.split_once('>').unwrap();
    assert_has(
        root,
        &[
            r#"data-slot="pattern-background""#,
            r#"data-pattern="weave""#,
            r#"aria-hidden="true""#,
            "--pattern-spacing:24px",
            "--pattern-color:var(--v-text-3)",
            "opacity:0.12",
        ],
    );
    assert_has(
        paint,
        &[r#"data-thread="horizontal""#, r#"data-thread="vertical""#],
    );
}

#[test]
fn forwards_pattern_settings_and_merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            WeaveBackground {
                spacing: 32.0,
                opacity: 0.25,
                color: "#1256a8".to_string(),
                id: "sample",
                class: "custom-bg",
                style: "z-index:0",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="sample""#,
            r#"class="v-pattern-background custom-bg""#,
            "--pattern-spacing:32px",
            "--pattern-color:#1256a8",
            "opacity:0.25",
            "z-index:0",
            r#"width="128""#,
        ],
    );
}
