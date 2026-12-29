//! Server-rendered markup, controls, empty state, and attribute merge tests for InfiniteSpiral.

use crate::common;

use ariadyne_ui::ui::{InfiniteSpiral, InfiniteSpiralDirection, InfiniteSpiralItem};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn sample_items() -> Vec<InfiniteSpiralItem> {
    [
        ("begin", "Begin", Some("/begin")),
        ("gather", "Gather", None),
    ]
    .into_iter()
    .map(|(id, title, href)| InfiniteSpiralItem {
        id: id.into(),
        src: format!("/{id}.svg"),
        alt: format!("{title} study"),
        title: Some(title.into()),
        href: href.map(Into::into),
    })
    .collect()
}

#[test]
fn renders_default_items_controls_and_aria_pressed() {
    let html = render(|| rsx! { InfiniteSpiral { items: sample_items() } });
    assert_has(
        &html,
        &[
            r#"data-slot="infinite-spiral""#,
            r#"data-running="false""#,
            r#"class="v-infinite-spiral""#,
            r#"class="v-infinite-spiral__stage""#,
            r#"aria-hidden="true""#,
            r#"data-spiral-card="""#,
            r#"src="/begin.svg""#,
            r#"src="/gather.svg""#,
            "<strong>Begin</strong>",
            "<span>Begin study</span>",
            r#"href="/begin""#,
            "Explore this study ↗",
            r#"aria-label="Previous image""#,
            r#"aria-label="Next image""#,
            r#"role="group""#,
            r#"aria-label="Select image""#,
            r#"aria-label="01 — Show Begin""#,
            r#"aria-label="02 — Show Gather""#,
            ">01</button>",
            ">02</button>",
            r#"aria-pressed="true""#,
            r#"aria-pressed="false""#,
        ],
    );
    assert_lacks(&html, &["No images available.", "No image selected"]);
}

#[test]
fn renders_empty_state_with_disabled_controls() {
    let html = render(|| rsx! { InfiniteSpiral { items: Vec::<InfiniteSpiralItem>::new() } });
    assert_has(
        &html,
        &[
            r#"data-slot="infinite-spiral""#,
            r#"data-running="false""#,
            "No images available.",
            "<strong>Shape study</strong>",
            "<span>No image selected</span>",
            r#"aria-label="Previous image""#,
            r#"aria-label="Next image""#,
        ],
    );
    assert_lacks(&html, &["data-spiral-card", "Explore this study ↗"]);
    assert_eq!(html.matches(" disabled=true").count(), 3, "{html}");
}

#[test]
fn merges_caller_attributes_and_respects_paused_prop() {
    let html = render(|| {
        rsx! {
            InfiniteSpiral {
                items: sample_items(),
                paused: true,
                speed: 0.8,
                direction: InfiniteSpiralDirection::Down,
                id: "spiral-host",
                class: "custom",
                style: "max-width:480px",
                aria_label: "Spiral gallery",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="spiral-host""#,
            r#"class="v-infinite-spiral custom""#,
            "max-width:480px",
            r#"aria-label="Spiral gallery""#,
            r#"data-running="false""#,
            r#"disabled=true aria-pressed="true">Motion is still</button>"#,
        ],
    );
}
