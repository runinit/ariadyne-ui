//! Server-rendered markup contract for `Collapsible` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn as_child_keeps_exactly_one_caller_owned_native_trigger() {
    let html = render(|| {
        rsx! {
            Collapsible { default_open: true,
                CollapsibleTrigger {
                    r#as: move |slot: Slot| rsx! {
                        button { r#type: "button", ..slot.attributes, "Caller summary" }
                    },
                    "Ignored"
                }
                CollapsibleContent { "Detail" }
            }
        }
    });
    assert_eq!(html.matches("<button").count(), 1, "{html}");
    assert_has(&html, &[r#"aria-expanded="true""#, "Caller summary"]);
    assert_lacks(&html, &[r#"data-slot="collapsible-indicator""#]);
}

#[test]
fn standard_trigger_includes_one_directional_indicator() {
    let html = render(|| {
        rsx! {
            Collapsible {
                CollapsibleTrigger { "Summary" }
                CollapsibleContent { "Detail" }
            }
        }
    });
    assert_eq!(
        html.matches(r#"data-slot="collapsible-indicator""#).count(),
        1,
        "{html}"
    );
    assert_has(
        &html,
        &[
            r#"data-slot="collapsible""#,
            r#"data-part="root""#,
            r#"data-state="closed""#,
            r#"data-slot="collapsible-trigger""#,
            r#"data-part="trigger""#,
            r#"aria-expanded="false""#,
            r#"aria-hidden="true""#,
            r#"data-icon-name="chevron-down""#,
            "v-icon v-chev",
            "hidden=",
        ],
    );
    assert_lacks(&html, &["aria-controls=", "Detail", r#"data-disabled="#]);
}

#[test]
fn default_open_exposes_controls_and_disclosure_inner() {
    let html = render(|| {
        rsx! {
            Collapsible { default_open: true,
                CollapsibleTrigger { "Summary" }
                CollapsibleContent { p { "Expanded body" } }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="open""#,
            r#"aria-expanded="true""#,
            r#"aria-controls=""#,
            r#"data-slot="collapsible-content""#,
            r#"data-part="content""#,
            "data-disclosure-inner",
            "Expanded body",
        ],
    );
    assert_lacks(&html, &[" hidden="]);
}

#[test]
fn controlled_open_and_disabled_attributes() {
    let html = render(|| {
        rsx! {
            Collapsible { open: Some(true), disabled: true,
                CollapsibleTrigger { "Locked" }
                CollapsibleContent { "Body" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="open""#,
            r#"data-disabled="true""#,
            r#"disabled="true""#,
            r#"aria-expanded="true""#,
        ],
    );
}

#[test]
fn appearances_emit_expected_data_attribute() {
    for (appearance, expected) in [
        (CollapsibleAppearance::Inline, r#"data-appearance="inline""#),
        (
            CollapsibleAppearance::Checklist,
            r#"data-appearance="checklist""#,
        ),
        (
            CollapsibleAppearance::Inspector,
            r#"data-appearance="inspector""#,
        ),
    ] {
        let html = render(match appearance {
            CollapsibleAppearance::Inline => || {
                rsx! {
                    Collapsible { appearance: CollapsibleAppearance::Inline,
                        CollapsibleTrigger { "Inline" }
                        CollapsibleContent { "Body" }
                    }
                }
            },
            CollapsibleAppearance::Checklist => || {
                rsx! {
                    Collapsible { appearance: CollapsibleAppearance::Checklist,
                        CollapsibleTrigger { "Checklist" }
                        CollapsibleContent { "Body" }
                    }
                }
            },
            CollapsibleAppearance::Inspector => || {
                rsx! {
                    Collapsible { appearance: CollapsibleAppearance::Inspector,
                        CollapsibleTrigger { "Inspector" }
                        CollapsibleContent { "Body" }
                    }
                }
            },
        });
        assert_has(&html, &[expected]);
    }
}

#[test]
fn force_mount_and_custom_indicator_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            Collapsible {
                class: "my-root",
                id: "root-id",
                CollapsibleTrigger {
                    class: "my-trigger",
                    indicator: rsx! { span { "data-custom-indicator": "true", "+" } },
                    "Toggle"
                }
                CollapsibleContent {
                    force_mount: true,
                    class: "my-content",
                    "Kept body"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="root-id""#,
            "v-collapsible my-root",
            "my-trigger",
            r#"data-custom-indicator="true""#,
            "v-collapsible__body my-content",
            "Kept body",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="collapsible-indicator""#, " hidden="]);
}
