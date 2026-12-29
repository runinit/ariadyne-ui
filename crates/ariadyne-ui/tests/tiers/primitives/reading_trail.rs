//! SSR markup contract tests for `ReadingTrail`.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_items() -> Vec<ReadingTrailItem> {
    vec![
        ReadingTrailItem {
            id: "notice".to_owned(),
            label: rsx! { "Notice what matters" },
            description: Some(rsx! { "Start with one useful detail." }),
        },
        ReadingTrailItem {
            id: "connect".to_owned(),
            label: rsx! { "Make a connection" },
            description: Some(rsx! { "Give the thought some context." }),
        },
        ReadingTrailItem {
            id: "return".to_owned(),
            label: rsx! { "Leave a way back" },
            description: Some(rsx! { "Keep the next step in sight." }),
        },
    ]
}

#[test]
fn default_toc_renders_landmark_progress_links_and_omits_descriptions() {
    fn app() -> Element {
        rsx! {
            ReadingTrail { items: sample_items() }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            "data-slot=\"reading-trail\"",
            "data-quiet=\"true\"",
            "aria-label=\"On this page\"",
            "On this page",
            "0%",
            "class=\"v-reading-trail__progress\"",
            "max=\"100\"",
            "value=\"0\"",
            "aria-label=\"On this page: reading progress\"",
            "class=\"v-reading-trail__marker\"",
            "aria-hidden=\"true\"",
            "href=\"#notice\"",
            "data-trail-index=\"0\"",
            "aria-current=\"location\"",
            "href=\"#connect\"",
            "data-trail-index=\"1\"",
            "href=\"#return\"",
            "data-trail-index=\"2\"",
            "Notice what matters",
            "Make a connection",
            "Leave a way back",
        ],
    );
    common::assert_lacks(
        &html,
        &[
            "data-presentation=",
            "v-reading-trail__description",
            "Start with one useful detail.",
            "No sections to follow.",
        ],
    );
}

#[test]
fn spine_presentation_renders_descriptions_and_marker() {
    fn app() -> Element {
        rsx! {
            ReadingTrail {
                items: sample_items(),
                label: "In this note",
                presentation: ReadingTrailPresentation::Spine,
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            "data-presentation=\"spine\"",
            "aria-label=\"In this note\"",
            "aria-label=\"In this note: reading progress\"",
            "class=\"v-reading-trail__description\"",
            "Start with one useful detail.",
            "Give the thought some context.",
            "Keep the next step in sight.",
        ],
    );
}

#[test]
fn bookmark_presentation_renders_folio_arrows_and_collapsed_collapsible() {
    fn app() -> Element {
        rsx! {
            ReadingTrail {
                items: sample_items(),
                presentation: ReadingTrailPresentation::Bookmark,
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            "data-presentation=\"bookmark\"",
            "data-slot=\"collapsible\"",
            "data-state=\"closed\"",
            "class=\"v-reading-trail__folio\"",
            "01",
            "Currently reading",
            "Notice what matters",
            "aria-label=\"Previous chapter\"",
            "disabled",
            "aria-label=\"Next chapter\"",
            "href=\"#connect\"",
            "Show contents",
            "aria-expanded=\"false\"",
            "data-morph=\"none\"",
            "data-flow=\"off\"",
            "data-slot=\"collapsible-content\"",
        ],
    );
}

#[test]
fn overview_presentation_renders_descriptions_and_current_location() {
    fn app() -> Element {
        rsx! {
            ReadingTrail {
                items: sample_items(),
                presentation: ReadingTrailPresentation::Overview,
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            "data-presentation=\"overview\"",
            "aria-current=\"location\"",
            "v-reading-trail__description",
            "Keep the next step in sight.",
        ],
    );
}

#[test]
fn empty_items_render_empty_message_and_bookmark_dash() {
    fn plain() -> Element {
        rsx! { ReadingTrail { items: vec![] } }
    }
    let html = common::render(plain);
    common::assert_has(
        &html,
        &[
            "No sections to follow.",
            "class=\"v-reading-trail__marker\"",
            "hidden",
        ],
    );
    common::assert_lacks(&html, &["aria-current=", "data-trail-index="]);

    fn bookmark() -> Element {
        rsx! {
            ReadingTrail {
                items: vec![],
                presentation: ReadingTrailPresentation::Bookmark,
            }
        }
    }
    let bm = common::render(bookmark);
    common::assert_has(
        &bm,
        &["\u{2014}", "Choose a chapter", "No sections to follow."],
    );
}

#[test]
fn duplicate_and_empty_ids_are_filtered_and_encoded() {
    fn app() -> Element {
        let items = vec![
            ReadingTrailItem {
                id: String::new(),
                label: rsx! { "Empty" },
                description: None,
            },
            ReadingTrailItem {
                id: "chapter one".to_owned(),
                label: rsx! { "First" },
                description: None,
            },
            ReadingTrailItem {
                id: "chapter one".to_owned(),
                label: rsx! { "Duplicate" },
                description: None,
            },
            ReadingTrailItem {
                id: "two".to_owned(),
                label: rsx! { "Second" },
                description: None,
            },
        ];
        rsx! { ReadingTrail { items } }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            "href=\"#chapter%20one\"",
            "data-trail-index=\"0\"",
            "First",
            "href=\"#two\"",
            "data-trail-index=\"1\"",
            "Second",
        ],
    );
    common::assert_lacks(&html, &["Empty", "Duplicate", "data-trail-index=\"2\""]);
}

#[test]
fn caller_overrides_merge_class_and_override_aria_label() {
    fn app() -> Element {
        rsx! {
            ReadingTrail {
                id: "custom-trail",
                class: "my-trail",
                aria_label: "Chapter map",
                "data-custom": "yes",
                items: sample_items(),
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            "id=\"custom-trail\"",
            "v-reading-trail my-trail",
            "aria-label=\"Chapter map\"",
            "data-custom=\"yes\"",
        ],
    );
    common::assert_lacks(&html, &["aria-label=\"On this page\""]);
}
