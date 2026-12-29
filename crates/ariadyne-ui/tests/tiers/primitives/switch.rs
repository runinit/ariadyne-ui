//! Server-rendered markup of `Switch` and `SwitchRow`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn switch_exposes_role_aria_and_capsule_thumb() {
    let html = render(|| {
        rsx! {
            Switch { "aria-label": "Alerts", default_checked: true }
        }
    });
    assert_has(
        &html,
        &[
            r#"type="button""#,
            r#"role="switch""#,
            r#"aria-label="Alerts""#,
            r#"aria-checked="true""#,
            r#"data-slot="switch""#,
            r#"data-part="root""#,
            r#"data-appearance="capsule""#,
            r#"data-state="checked""#,
            r#"data-slot="switch-face""#,
            r#"data-slot="switch-thumb""#,
            r#"data-part="thumb""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &["data-disabled", "data-motion-quiet", r#"<input"#]);
}

#[test]
fn switch_renders_rocker_and_latch_faces_with_radius_and_modifiers() {
    let html = render(|| {
        rsx! {
            Switch {
                appearance: SwitchAppearance::Rocker,
                radius: ControlRadius::Soft,
                class: "custom -olive -sm",
                "aria-label": "Rocker",
            }
            Switch {
                appearance: SwitchAppearance::Latch,
                default_checked: true,
                class: "-ink",
                "aria-label": "Latch",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-appearance="rocker""#,
            r#"data-slot="switch-rocker""#,
            r#"<span>O</span><span>I</span>"#,
            "--v-control-radius:8px",
            r#"class="v-switch -olive -sm""#,
            r#"data-appearance="latch""#,
            r#"data-slot="switch-latch""#,
            r#"data-mark="off""#,
            r#"data-mark="on""#,
            r#"class="v-switch -ink""#,
        ],
    );
}

#[test]
fn switch_disabled_and_required_attributes_match_contract() {
    let html = render(|| {
        rsx! {
            Switch {
                disabled: true,
                required: true,
                default_checked: true,
                "aria-label": "Managed",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-checked="true""#,
            r#"aria-required="true""#,
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
            r#"data-motion="off""#,
            "disabled=true",
        ],
    );
}

#[test]
fn switch_with_name_renders_hidden_form_input() {
    let html = render(|| {
        rsx! {
            Switch {
                name: "alerts",
                value: "yes",
                default_checked: true,
                "aria-label": "Alerts",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"type="checkbox""#,
            r#"name="alerts""#,
            r#"value="yes""#,
            r#"tabindex=-1"#,
            r#"aria-hidden="true""#,
        ],
    );
}

#[test]
fn switch_row_forwards_attributes_and_wraps_switch() {
    let html = render(|| {
        rsx! {
            SwitchRow { r#for: "quiet", class: "-card", "data-test": "row",
                b { "Quiet hours" }
                small { "Pause alerts" }
                Switch { id: "quiet", default_checked: true }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="switch-row""#,
            r#"class="v-switchrow -card""#,
            r#"for="quiet""#,
            r#"data-test="row""#,
            r#"id="quiet""#,
        ],
    );
}
