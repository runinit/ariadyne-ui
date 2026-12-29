//! Server-rendered markup contract for `HoverCard` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_renders_anchor_with_closed_state_and_omits_content() {
    let html = render(|| {
        rsx! {
            HoverCard {
                HoverCardTrigger { id: "hc-trigger", href: "#author", "Mira Sen" }
                HoverCardContent { "Author biography" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<a"#,
            r#"id="hc-trigger""#,
            r##"href="#author""##,
            r#"data-state="closed""#,
            r#"data-slot="hover-card-trigger""#,
            r#"data-part="trigger""#,
            "Mira Sen",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"role="button""#,
            r#"role="tooltip""#,
            r#"data-slot="hover-card-content""#,
            "Author biography",
        ],
    );
}

#[test]
fn open_plain_hover_card_renders_popover_wrapper_and_content_without_scroll_area() {
    let html = render(|| {
        rsx! {
            HoverCard { default_open: true,
                HoverCardTrigger { "About" }
                HoverCardPortal {
                    HoverCardContent {
                        side: Side::Top,
                        align: Align::End,
                        class: "extra-card",
                        "data-testid": "card",
                        "Preview summary"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="open""#,
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"data-slot="hover-card-content""#,
            r#"data-part="content""#,
            r#"data-side="top""#,
            r#"data-align="end""#,
            "v-popover",
            "extra-card",
            r#"data-testid="card""#,
            "Preview summary",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"role="tooltip""#,
            r#"role="dialog""#,
            "data-appearance=",
            "data-morph=",
            "data-r=",
            "data-scrollable=",
            r#"data-slot="scroll-area""#,
        ],
    );
}

#[test]
fn appearance_variants_enable_morph_and_organic_scroll_area() {
    let html = render(|| {
        rsx! {
            HoverCard { open: Some(true),
                HoverCardTrigger { "Identity trigger" }
                HoverCardContent { appearance: HoverCardAppearance::Identity, "Identity details" }
            }
            HoverCard { open: Some(true),
                HoverCardTrigger { "Preview trigger" }
                HoverCardContent { appearance: HoverCardAppearance::Preview, "Preview details" }
            }
            HoverCard { open: Some(true),
                HoverCardTrigger { "Media trigger" }
                HoverCardContent { appearance: HoverCardAppearance::Media, "Media details" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-appearance="identity""#,
            r#"data-appearance="preview""#,
            r#"data-appearance="media""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            r#"data-scrollable="true""#,
            r#"data-slot="scroll-area""#,
            "v-hovercard-scroll",
            "v-scroll",
            "-plain",
            r#"data-slot="scroll-area-viewport""#,
            r#"aria-label="Preview details""#,
        ],
    );
    assert_eq!(html.matches(r#"data-scrollable="true""#).count(), 3);
    assert_eq!(html.matches(r#"data-slot="scroll-area""#).count(), 3);
}

#[test]
fn scrollable_override_inline_mode_as_child_and_caller_overrides() {
    let html_no_scroll = render(|| {
        rsx! {
            HoverCard { default_open: true,
                HoverCardTrigger { "No scroll" }
                HoverCardContent {
                    appearance: HoverCardAppearance::Preview,
                    scrollable: false,
                    portal: false,
                    "data-side": "left",
                    "aria-label": "Custom preview",
                    "Inline preview"
                }
            }
        }
    });
    assert_has(
        &html_no_scroll,
        &[
            r#"data-appearance="preview""#,
            r#"data-side="left""#,
            r#"aria-label="Custom preview""#,
            "Inline preview",
        ],
    );
    assert_lacks(
        &html_no_scroll,
        &[
            r#"popover="manual""#,
            "data-scrollable=",
            r#"data-slot="scroll-area""#,
        ],
    );

    let html_as_child = render(|| {
        rsx! {
            HoverCard { default_open: true,
                HoverCardTrigger {
                    r#as: |slot: Slot| rsx! { button { r#type: "button", ..slot.attributes, {slot.children} } },
                    "Button trigger"
                }
                HoverCardContent {
                    appearance: HoverCardAppearance::Media,
                    r#as: |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                    "Custom surface"
                }
            }
        }
    });
    assert_has(
        &html_as_child,
        &[
            r#"<button"#,
            r#"data-slot="hover-card-trigger""#,
            r#"<article"#,
            r#"data-slot="hover-card-content""#,
            r#"data-appearance="media""#,
            "Custom surface",
        ],
    );
    assert_lacks(
        &html_as_child,
        &["data-scrollable=", r#"data-slot="scroll-area""#],
    );
}
