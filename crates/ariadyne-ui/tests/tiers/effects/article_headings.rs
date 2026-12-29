//! Server-rendered article semantics and decorative glyphs.
use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn linked_heading_preserves_the_complete_accessible_title() {
    let html = render(|| {
        rsx! {
            ArticleHeadings {
                items: vec![
                    ArticleHeadingItem {
                        id: "one".into(),
                        title: "A 👩‍🚀 idea".into(),
                        href: Some("#idea".into()),
                        meta: Some("6 min read".into()),
                    },
                ],
                heading_level: 3,
                paused: true,
                size: ReferenceTextSize::Sm,
                class: "custom",
                style: "color:blue",
                "aria-label": "Journal",
                "data-slot": "notes",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-article-headings custom""#,
            r#"style="color:blue""#,
            r#"aria-label="Journal""#,
            r#"data-slot="notes""#,
            r#"data-size="sm""#,
            "Field notes",
            "1 entry",
            "<article",
            ">01</span>",
            "<h3>",
            r##"href="#idea""##,
            "A 👩‍🚀 idea",
            "6 min read",
            r#"data-running="false""#,
            r#"data-state="still""#,
            r#"aria-hidden="true" data-heading-visual"#,
        ],
    );
    assert_eq!(html.matches("data-decode-value").count(), 8);
    assert_eq!(html.matches("v-article-headings__measure").count(), 8);
    assert_eq!(html.matches("v-article-headings__word").count(), 3);
}

#[test]
fn plain_entries_use_native_headings_without_empty_links_or_metadata() {
    let html = render(|| {
        rsx! {
            ArticleHeadings {
                label: "Essays",
                items: vec![
                    ArticleHeadingItem {
                        id: "a".into(),
                        title: "One".into(),
                        meta: None,
                        href: None,
                    },
                    ArticleHeadingItem {
                        id: "b".into(),
                        title: "Two".into(),
                        meta: Some(String::new()),
                        href: Some(String::new()),
                    },
                ],
            }
        }
    });
    assert_has(
        &html,
        &[
            "Essays",
            "2 entries",
            ">02</span>",
            r#"data-slot="article-headings""#,
            r#"data-size="default""#,
        ],
    );
    assert_eq!(html.matches("<h2>").count(), 2);
    assert_lacks(&html, &["<a ", "__meta", "role="]);
}
