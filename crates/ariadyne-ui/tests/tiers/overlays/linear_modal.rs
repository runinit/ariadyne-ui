//! Markup contract tests for `LinearModal`.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const TEST_IMG: &str = "/art.svg";

#[test]
fn closed_linear_modal_renders_accessible_dialog_trigger_and_variant() {
    fn app() -> Element {
        rsx! {
            LinearModal {
                title: "A study",
                description: "Explore its details",
                src: TEST_IMG,
                alt: "Art study",
                eyebrow: "Notebook ·01",
                class: "custom-card",
                id: "study-host",
                "data-test": "card",
                "Long content"
            }
        }
    }
    let html = common::render(app);

    assert!(html.contains("data-slot=\"linear-modal\""), "{html}");
    assert!(html.contains("data-variant=\"card\""), "{html}");
    assert!(html.contains("custom-card"), "{html}");
    assert!(html.contains("id=\"study-host\""), "{html}");
    assert!(html.contains("data-test=\"card\""), "{html}");
    assert!(html.contains("aria-haspopup=\"dialog\""), "{html}");
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(!html.contains("aria-label=\"Read A study\""), "{html}");
    assert!(html.contains("data-state=\"closed\""), "{html}");
    assert!(html.contains("data-slot=\"dialog-trigger\""), "{html}");
    assert!(html.contains("data-part=\"trigger\""), "{html}");
    assert!(html.contains("data-dialog-open=\"\""), "{html}");
    assert!(html.contains("data-morph=\"none\""), "{html}");
    assert!(html.contains("data-flow=\"off\""), "{html}");
    assert!(html.contains("alt=\"Art study\""), "{html}");
    assert!(html.contains("Notebook ·01"), "{html}");
    assert!(html.contains("Take a closer look"), "{html}");
    assert!(!html.contains("role=\"dialog\""), "{html}");
}

#[test]
fn open_linear_modal_renders_top_layer_overlay_before_detail_dialog() {
    fn app() -> Element {
        rsx! {
            LinearModal {
                title: "Room for good ideas",
                description: "A quiet place to collect, connect and continue.",
                src: TEST_IMG,
                alt: "Pink sun",
                variant: LinearModalVariant::Centered,
                default_open: true,
                p { "Story paragraph" }
            }
        }
    }
    let html = common::render(app);

    let overlay_pos = html
        .find("class=\"v-linear-modal__overlay\"")
        .expect("overlay");
    let detail_pos = html
        .find("class=\"v-linear-modal__detail\"")
        .expect("detail");
    assert!(
        overlay_pos < detail_pos,
        "overlay must render strictly before detail"
    );

    assert!(html.contains("role=\"dialog\""), "{html}");
    assert!(html.contains("aria-modal=\"true\""), "{html}");
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(html.contains("aria-labelledby=\""), "{html}");
    assert!(html.contains("aria-describedby=\""), "{html}");
    assert!(html.contains("data-slot=\"dialog-title\""), "{html}");
    assert!(html.contains("data-slot=\"dialog-description\""), "{html}");
    assert!(html.contains("data-slot=\"dialog-close\""), "{html}");
    assert!(html.contains("aria-label=\"Close detail\""), "{html}");
    assert!(html.contains("data-variant=\"centered\""), "{html}");
    assert!(html.contains("data-aria-hidden=\"true\""), "{html}");
    assert!(html.contains("popover=\"manual\""), "{html}");
    assert!(html.contains("Story paragraph"), "{html}");
    assert!(html.contains("data-slot=\"scroll-area\""), "{html}");
    assert!(html.contains("aria-label=\"Study detail\""), "{html}");
}

#[test]
fn compact_variant_and_optional_eyebrow_omit_cleanly() {
    fn app() -> Element {
        rsx! {
            LinearModal {
                title: "Compact note",
                description: "Short summary",
                src: TEST_IMG,
                alt: "Thumb",
                variant: LinearModalVariant::Compact,
                "Body"
            }
        }
    }
    let html = common::render(app);

    assert!(html.contains("data-variant=\"compact\""), "{html}");
    assert!(!html.contains("v-linear-modal__edition"), "{html}");
}

#[test]
fn controlled_open_reflects_caller_state() {
    fn closed_app() -> Element {
        rsx! {
            LinearModal {
                title: "Controlled",
                description: "Desc",
                src: TEST_IMG,
                alt: "Alt",
                open: Some(false),
                default_open: true,
                "Body"
            }
        }
    }
    let closed_html = common::render(closed_app);
    assert!(!closed_html.contains("role=\"dialog\""), "{closed_html}");
    assert!(
        closed_html.contains("aria-expanded=\"false\""),
        "{closed_html}"
    );

    fn open_app() -> Element {
        rsx! {
            LinearModal {
                title: "Controlled",
                description: "Desc",
                src: TEST_IMG,
                alt: "Alt",
                open: Some(true),
                "Body"
            }
        }
    }
    let open_html = common::render(open_app);
    assert!(open_html.contains("role=\"dialog\""), "{open_html}");
    assert!(open_html.contains("aria-expanded=\"true\""), "{open_html}");
}
