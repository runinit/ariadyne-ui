//! Server-rendered markup contract for `HoldButton`.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::ui::{ButtonSize, ButtonType, ButtonVariant, HoldButton};
use dioxus::prelude::*;

#[test]
fn hold_button_renders_idle_state_progress_and_optional_instant_confirm() {
    let plain_html = render(|| {
        rsx! {
            HoldButton {
                variant: ButtonVariant::Danger,
                size: ButtonSize::Lg,
                duration_ms: 1200,
                "Hold to delete"
            }
        }
    });
    assert_has(
        &plain_html,
        &[
            r#"class="v-btn v-hold-button -danger -lg""#,
            r#"type="button""#,
            r#"data-slot="hold-button""#,
            r#"data-hold-state="idle""#,
            r#"data-hold-duration="1200""#,
            "--v-hold-progress:0%",
            r#"data-slot="hold-button-fill""#,
            r#"data-slot="hold-button-label""#,
            "Hold to delete",
        ],
    );
    assert_lacks(
        &plain_html,
        &[
            r#"data-slot="hold-button-group""#,
            r#"data-slot="hold-button-instant""#,
            " disabled",
        ],
    );

    let accessible_html = render(|| {
        rsx! {
            HoldButton {
                instant_label: "Delete immediately",
                "Hold to delete"
            }
        }
    });
    assert_has(
        &accessible_html,
        &[
            r#"data-slot="hold-button-group""#,
            r#"data-slot="hold-button""#,
            r#"data-slot="hold-button-instant""#,
            "Delete immediately</button>",
        ],
    );
}

#[test]
fn hold_button_disabled_aria_label_and_attribute_merging() {
    let html = render(|| {
        rsx! {
            HoldButton {
                disabled: true,
                r#type: ButtonType::Submit,
                aria_label: "Hold to confirm wipe",
                instant_label: "Confirm wipe",
                class: "extra",
                style: "margin-top:4px",
                "data-testid": "wipe-btn",
                "Wipe"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-btn v-hold-button extra""#,
            r#"type="submit""#,
            r#"aria-label="Hold to confirm wipe""#,
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
            r#"data-testid="wipe-btn""#,
            "--v-hold-progress:0%;margin-top:4px",
            "Confirm wipe</button>",
        ],
    );
    assert_eq!(html.matches(" disabled").count(), 2, "{html}");
    assert_eq!(html.matches(r#"aria-disabled="true""#).count(), 2, "{html}");
}
