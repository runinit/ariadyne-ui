//! Server-rendered markup of `MotionPresence` and `MotionSurface`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn only_present_content_renders_and_it_is_at_rest() {
    let html = render(|| {
        rsx! {
            MotionPresence { present: true,
                MotionSurface { preset: PresencePreset::Focus, class: "mine", "Here" }
            }
            MotionPresence { present: false, MotionSurface { "Gone" } }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-motion-surface mine""#,
            r#"data-slot="motion-surface""#,
            r#"data-motion-surface="focus""#,
            "Here</div>",
        ],
    );
    assert_lacks(&html, &["Gone", "inert", "opacity", "data-motion-exiting"]);
}

#[test]
fn another_element_can_take_its_place() {
    let html = render(|| {
        rsx! {
            MotionSurface {
                r#as: |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                "Text"
            }
        }
    });
    assert_has(&html, &["<p ", "Text</p>"]);
    assert_lacks(&html, &["data-slot"]);
}

#[test]
fn typed_overrides_accept_builders_and_render_at_rest_in_ssr() {
    let html = render(|| {
        rsx! {
            MotionPresence { present: true,
                MotionSurface {
                    preset: PresencePreset::Rise,
                    initial: MotionInitial::Target(MotionTarget::new().y(24.0).opacity(0.0)),
                    animate: MotionTarget::new().opacity(1.0).scale(1.0),
                    exit: MotionExit::new(MotionTarget::new().x(-12.0))
                        .transition(MotionTransition::tween(0.24, [0.4, 0.0, 1.0, 1.0])),
                    transition: MotionTransition::spring(260.0, 24.0, 1.0).delay(0.04),
                    "Custom surface"
                }
                MotionSurface {
                    preset: PresencePreset::Fade,
                    initial: MotionInitial::Disabled,
                    exit: MotionExit::new(MotionTarget::new().scale(0.95)),
                    "Instant mount"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-motion-surface="rise""#,
            "Custom surface",
            r#"data-motion-surface="fade""#,
            "Instant mount",
        ],
    );
    assert_lacks(&html, &["opacity", "data-motion-exiting"]);
}
