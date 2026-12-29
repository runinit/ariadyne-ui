//! Server-rendered markup contract for `Tooltip` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_closed_state_and_omits_content_and_describedby() {
    let html = render(|| {
        rsx! {
            TooltipProvider {
                Tooltip {
                    TooltipTrigger { id: "tip-trigger", "Hover me" }
                    TooltipContent { "Helpful note" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<button"#,
            r#"id="tip-trigger""#,
            r#"data-state="closed""#,
            r#"data-slot="tooltip-trigger""#,
            r#"data-part="trigger""#,
            "Hover me",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"type="button""#,
            "aria-describedby=",
            r#"role="tooltip""#,
            "Helpful note",
        ],
    );
}

#[test]
fn open_tooltip_links_aria_describedby_and_renders_wrapper_and_content() {
    let html = render(|| {
        rsx! {
            TooltipProvider {
                Tooltip { default_open: true,
                    TooltipTrigger { "Save" }
                    TooltipPortal {
                        TooltipContent {
                            side: Side::Bottom,
                            align: Align::End,
                            class: "extra-tip",
                            "Save the current note"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="instant-open""#,
            "aria-describedby=",
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"role="tooltip""#,
            r#"data-slot="tooltip-content""#,
            r#"data-part="content""#,
            r#"data-side="bottom""#,
            r#"data-align="end""#,
            "v-tip",
            "-show",
            "extra-tip",
            "Save the current note",
        ],
    );
    assert_lacks(&html, &["data-appearance=", "v-tooltip-paint"]);
}

#[test]
fn appearance_variants_render_data_appearance_and_morph_paint_layer() {
    let html = render(|| {
        rsx! {
            TooltipProvider {
                Tooltip { default_open: true,
                    TooltipTrigger { "Callout trigger" }
                    TooltipContent { appearance: TooltipAppearance::Callout, "Callout details" }
                }
                Tooltip { default_open: true,
                    TooltipTrigger { "Shortcut trigger" }
                    TooltipContent { appearance: TooltipAppearance::Shortcut, "Shortcut details" }
                }
                Tooltip { default_open: true,
                    TooltipTrigger { "Annotation trigger" }
                    TooltipContent { appearance: TooltipAppearance::Annotation, "Annotation details" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-appearance="callout""#,
            r#"data-appearance="shortcut""#,
            r#"data-appearance="annotation""#,
            r#"class="v-tooltip-paint""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_eq!(html.matches("v-tooltip-paint").count(), 3);
}

#[test]
fn as_child_inline_mode_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            TooltipProvider {
                Tooltip { open: Some(true),
                    TooltipTrigger {
                        r#as: |slot: Slot| rsx! { a { href: "#help", ..slot.attributes, {slot.children} } },
                        "Help"
                    }
                    TooltipContent {
                        id: "custom-tip",
                        portal: false,
                        class: "caller-class",
                        "data-side": "left",
                        "Inline tip"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"<a href="#help""##,
            r#"data-slot="tooltip-trigger""#,
            r#"id="custom-tip""#,
            "v-tip",
            "caller-class",
            r#"data-side="left""#,
            "Inline tip",
        ],
    );
    assert_lacks(&html, &[r#"popover="manual""#, r#"type="button""#]);
}

#[test]
fn works_without_explicit_provider() {
    let html = render(|| {
        rsx! {
            Tooltip { default_open: true,
                TooltipTrigger { "Solo" }
                TooltipContent { "Standalone hint" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="tooltip-trigger""#,
            r#"data-slot="tooltip-content""#,
            r#"role="tooltip""#,
            "Standalone hint",
        ],
    );
}
