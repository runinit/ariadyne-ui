//! Server-rendered markup of `Toggle` and `ToggleWell`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn default_toggle_emits_radix_attributes_and_omits_optional_markers() {
    let html = render(|| rsx! { Toggle { "Bold" } });
    assert_has(
        &html,
        &[
            r#"class="v-toggle""#,
            r#"type="button""#,
            r#"aria-pressed="false""#,
            r#"data-slot="toggle""#,
            r#"data-part="root""#,
            r#"data-toggle="""#,
            r#"data-state="off""#,
            "Bold</button>",
        ],
    );
    assert_lacks(
        &html,
        &[
            " disabled",
            "data-disabled",
            "data-appearance",
            "data-morph",
            "data-r=",
            "--v-control-radius",
        ],
    );
}

#[test]
fn pressed_and_controlled_states_match_aria_and_data_state() {
    let default_on = render(|| rsx! { Toggle { default_pressed: true, "Pin" } });
    assert_has(
        &default_on,
        &[r#"aria-pressed="true""#, r#"data-state="on""#],
    );

    let controlled_on = render(|| rsx! { Toggle { pressed: true, "Pin" } });
    assert_has(
        &controlled_on,
        &[r#"aria-pressed="true""#, r#"data-state="on""#],
    );

    let controlled_off =
        render(|| rsx! { Toggle { pressed: false, default_pressed: true, "Pin" } });
    assert_has(
        &controlled_off,
        &[r#"aria-pressed="false""#, r#"data-state="off""#],
    );
}

#[test]
fn variants_appearances_and_radius_apply_expected_classes_and_attributes() {
    let pressed = render(|| rsx! { Toggle { variant: ToggleVariant::Pressed, "Pressed" } });
    assert_has(&pressed, &[r#"class="v-toggle -pressed""#]);

    let pink = render(|| rsx! { Toggle { variant: ToggleVariant::Pink, "Pink" } });
    assert_has(&pink, &[r#"class="v-toggle -pink""#]);

    let circle = render(|| {
        rsx! {
            Toggle {
                variant: ToggleVariant::Circle,
                aria_label: "Pin note",
                "P"
            }
        }
    });
    assert_has(
        &circle,
        &[r#"class="v-toggle -circle""#, r#"aria-label="Pin note""#],
    );

    let tool = render(|| {
        rsx! {
            Toggle {
                appearance: ToggleAppearance::Tool,
                radius: ControlRadius::Soft,
                "Tool"
            }
        }
    });
    assert_has(
        &tool,
        &[
            r#"data-appearance="tool""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            "--v-control-radius:8px",
        ],
    );

    let bookmark = render(|| {
        rsx! {
            Toggle {
                appearance: ToggleAppearance::Bookmark,
                radius: ControlRadius::Round,
                "Bookmark"
            }
        }
    });
    assert_has(
        &bookmark,
        &[
            r#"data-appearance="bookmark""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            "--v-control-radius:20px",
        ],
    );

    let preference = render(|| {
        rsx! {
            Toggle {
                appearance: ToggleAppearance::Preference,
                radius: ControlRadius::Square,
                "Preference"
            }
        }
    });
    assert_has(
        &preference,
        &[
            r#"data-appearance="preference""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            "--v-control-radius:0px",
        ],
    );
}

#[test]
fn disabled_sets_native_and_data_disabled_and_caller_overrides_win() {
    let html = render(|| {
        rsx! {
            Toggle {
                disabled: true,
                default_pressed: true,
                radius: ControlRadius::Pill,
                class: "mine",
                style: "margin-top:4px",
                "data-slot": "custom-toggle",
                "Off"
            }
        }
    });
    assert_has(
        &html,
        &[
            " disabled",
            r#"data-disabled="true""#,
            r#"aria-pressed="true""#,
            r#"data-state="on""#,
            r#"class="v-toggle mine""#,
            r#"data-slot="custom-toggle""#,
            "--v-control-radius:999px;",
            "margin-top:4px",
        ],
    );
}

#[test]
fn toggle_well_wraps_children_and_merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            ToggleWell { class: "track", "data-testid": "well",
                Toggle { "One" }
                Toggle { "Two" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-togglewell track""#,
            r#"data-slot="toggle-well""#,
            r#"data-testid="well""#,
            "One</button>",
            "Two</button>",
        ],
    );
}
