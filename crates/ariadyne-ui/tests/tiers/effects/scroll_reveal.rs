//! Server-rendered markup contract of [`ScrollReveal`].

use crate::common;

use ariadyne_ui::ui::{ReferenceTextSize, ScrollReveal};
use dioxus::prelude::*;

#[test]
fn renders_readable_still_markup_before_browser_apis_exist() {
    // Ported from upstream/tests/reference-typography.test.ts
    fn app() -> Element {
        rsx! {
            ScrollReveal {
                text: "A 👩‍🚀 thought",
                paused: true,
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"data-slot="scroll-reveal""#,
            "A 👩‍🚀 thought",
            r#"data-running="false""#,
            r#"data-size="default""#,
            r#"class="v-scroll-reveal""#,
            r#"class="v-scroll-reveal__accessible""#,
            r#"aria-hidden="true""#,
            r#"class="v-scroll-reveal__words""#,
            r#"<span data-scroll-word="">A</span>"#,
            r#"<span data-scroll-word="">👩‍🚀</span>"#,
            r#"<span data-scroll-word="">thought</span>"#,
        ],
    );
    common::assert_lacks(&html, &["NaN", "data-progress="]);
}

#[test]
fn forwards_size_and_caller_attributes() {
    fn app() -> Element {
        rsx! {
            ScrollReveal {
                text: "Room to think",
                size: ReferenceTextSize::Lg,
                id: "sr-custom",
                class: "extra",
                "data-test": "ok",
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"id="sr-custom""#,
            r#"class="v-scroll-reveal extra""#,
            r#"data-size="lg""#,
            r#"data-test="ok""#,
            r#"data-running="false""#,
        ],
    );
}
