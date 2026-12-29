//! Server-rendered markup contract for `AnimatedIcon` and `StateChevron`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn animated_icon_renders_still_markup_and_maps_auto_to_semantic() {
    let html = render(|| {
        rsx! {
            AnimatedIcon {
                icon: icons::CHECK,
                class: "custom-icon",
                id: "check-svg",
                stroke_width: 2.5,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="animated-icon""#,
            r#"data-preset="semantic""#,
            r#"class="v-animated-icon""#,
            r#"data-slot="icon""#,
            r#"data-icon-name="check""#,
            r#"class="v-icon custom-icon""#,
            r#"id="check-svg""#,
            r#"aria-hidden="true""#,
            "stroke-width:2.5",
        ],
    );
    assert_lacks(&html, &["data-animated", "data-icon-replay"]);
}

#[test]
fn animated_icon_emits_explicit_preset_and_forwards_treatments() {
    let html = render(|| {
        rsx! {
            AnimatedIcon {
                icon: icons::CAMERA,
                preset: IconMotion::Draw,
                size: IconSize::Lg,
                treatment: IconTreatment::Duotone,
                tone: IconTone::Pink,
                active: true,
            }
            AnimatedIcon {
                icon: icons::STAR,
                preset: IconMotion::None,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-preset="draw""#,
            r#"data-icon-name="camera""#,
            r#"data-icon-treatment="duotone""#,
            r#"class="v-icon -lg""#,
            "stroke:var(--v-pink)",
            r#"data-preset="none""#,
        ],
    );
    // On SSR there is no browser visibility/eligibility, so data-animated stays omitted.
    assert_lacks(&html, &["data-animated", "data-icon-replay"]);
}

#[test]
fn state_chevron_renders_direction_open_state_and_overrides() {
    let html = render(|| {
        rsx! {
            StateChevron { id: "down-closed" }
            StateChevron { id: "down-open", open: true, class: "extra" }
            StateChevron { id: "right-open", direction: StateChevronDirection::Right, open: true }
            button { "aria-expanded": "false",
                StateChevron { id: "native-follow" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="state-chevron""#,
            r#"aria-hidden="true""#,
            r#"id="down-closed""#,
            r#"data-open=false"#,
            r#"data-icon-name="chevron-down""#,
            r#"id="down-open""#,
            r#"data-open=true"#,
            r#"class="v-state-chevron extra""#,
            "transform:rotate(180deg)",
            r#"id="right-open""#,
            r#"data-icon-name="chevron-right""#,
            "transform:rotate(90deg)",
            r#"id="native-follow""#,
        ],
    );
}
