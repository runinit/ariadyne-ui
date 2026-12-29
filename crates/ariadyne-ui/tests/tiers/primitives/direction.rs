//! Server-rendered markup and context propagation of [`Direction`] and [`DirectionProvider`].

use crate::common;

use ariadyne_ui::ui::{Direction, DirectionProvider, TextDirection, use_direction};
use common::*;
use dioxus::prelude::*;

#[component]
fn ReadDir(id: &'static str) -> Element {
    let dir = use_direction();
    rsx! {
        span { id, "data-dir": dir.as_str(), "{dir.as_str()}" }
    }
}

#[test]
fn defaults_to_rtl_and_propagates_context() {
    let html = render(|| {
        rsx! {
            Direction { id: "default-dir",
                ReadDir { id: "inside-default" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="default-dir""#,
            r#"data-slot="direction""#,
            r#"dir="rtl""#,
            r#"id="inside-default""#,
            r#"data-dir="rtl""#,
            ">rtl</span>",
        ],
    );
}

#[test]
fn supports_ltr_provider_nesting_and_root_fallback() {
    let html = render(|| {
        rsx! {
            ReadDir { id: "root" }
            DirectionProvider { dir: TextDirection::Rtl,
                ReadDir { id: "outer" }
                Direction { dir: TextDirection::Ltr, id: "nested",
                    ReadDir { id: "inner" }
                }
                ReadDir { id: "after" }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="root" data-dir="ltr">ltr</span>"#,
            r#"id="outer" data-dir="rtl">rtl</span>"#,
            r#"id="nested""#,
            r#"dir="ltr""#,
            r#"id="inner" data-dir="ltr">ltr</span>"#,
            r#"id="after" data-dir="rtl">rtl</span>"#,
        ],
    );
    // DirectionProvider must not insert its own wrapper element.
    assert_eq!(
        html.matches(r#"data-slot="direction""#).count(),
        1,
        "{html}"
    );
}

#[test]
fn merges_caller_attributes_and_lang() {
    let html = render(|| {
        rsx! {
            Direction {
                dir: TextDirection::Rtl,
                id: "custom",
                class: "extra",
                lang: "ar",
                style: "padding:12px",
                "data-test": "yes",
                "مرحبًا"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="direction""#,
            r#"dir="rtl""#,
            r#"id="custom""#,
            r#"class="extra""#,
            r#"lang="ar""#,
            r#"style="padding:12px""#,
            r#"data-test="yes""#,
            "مرحبًا",
        ],
    );
}
