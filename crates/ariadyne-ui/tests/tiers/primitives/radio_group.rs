//! Server-rendered markup of `RadioGroup`, `RadioGroupItem`, and `RadioGroupBody`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn radio_group_emits_radix_aria_and_omits_false_data_disabled() {
    let html = render(|| {
        rsx! {
            RadioGroup {
                default_value: "weekly",
                orientation: RadioGroupOrientation::Horizontal,
                aria_label: "Digest cadence",
                required: true,
                RadioGroupItem {
                    value: "daily",
                    RadioGroupBody {
                        b { "Daily" }
                        small { "Short note" }
                    }
                }
                RadioGroupItem { value: "weekly", "Weekly" }
                RadioGroupItem { value: "monthly", disabled: true, "Monthly" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="radiogroup""#,
            r#"aria-label="Digest cadence""#,
            r#"aria-required="true""#,
            r#"aria-orientation="horizontal""#,
            r#"data-orientation="horizontal""#,
            r#"data-slot="radio-group""#,
            r#"data-part="root""#,
            r#"data-flow="off""#,
            r#"role="radio""#,
            r#"aria-checked="true""#,
            r#"aria-checked="false""#,
            r#"data-state="checked""#,
            r#"data-state="unchecked""#,
            r#"data-disabled="true""#,
            r#"data-radix-collection-item="""#,
            r#"data-slot="radio-group-item""#,
            r#"data-part="item""#,
            r#"data-slot="radio-group-indicator""#,
            r#"data-slot="radio-group-body""#,
        ],
    );
    assert!(
        !html.contains(r#"data-disabled="false""#),
        "enabled radio items must omit data-disabled, got:\n{html}"
    );
}

#[test]
fn pictographic_mode_enables_flow_group_and_16px_default() {
    let html = render(|| {
        rsx! {
            RadioGroup {
                pictographic: true,
                default_value: "learn",
                shape: SelectorShape::Pebble,
                tone: SelectorTone::Blue,
                RadioGroupItem { value: "learn", "Learn" }
                RadioGroupItem { value: "make", appearance: RadioGroupAppearance::Chip, "Make" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"v-iradios"#,
            r#"data-flow-group="""#,
            r#"data-pictographic="true""#,
            r#"v-iradio"#,
            "--selector-size:16px",
            "--selector-accent:var(--v-blue)",
            r#"data-selector-shape="pebble""#,
            r#"data-appearance="chip""#,
        ],
    );
    // Item with explicit appearance overrides pictographic mode and reverts to default 28px.
    assert_has(&html, &["--selector-size:28px"]);
}

#[test]
fn appearance_overrides_pictographic_and_forwards_caller_attributes() {
    let html = render(|| {
        rsx! {
            RadioGroup {
                class: "custom-group",
                style: "gap:12px",
                pictographic: true,
                appearance: RadioGroupAppearance::Card,
                radius: ControlRadius::Soft,
                id: "mode-group",
                RadioGroupItem {
                    value: "a",
                    class: "custom-item",
                    indicator: SelectorIndicator::Check,
                    show_indicator: false,
                    "Alpha"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="mode-group""#,
            r#"data-appearance="card""#,
            r#"data-flow="off""#,
            "custom-group",
            "custom-item",
            "--v-control-radius:8px",
            "gap:12px",
            r#"data-selector-indicator="none""#,
        ],
    );
    assert!(
        !html.contains("v-iradios"),
        "appearance must override pictographic on the group, got:\n{html}"
    );
}
