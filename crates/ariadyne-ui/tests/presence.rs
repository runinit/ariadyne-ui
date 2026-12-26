//! Server-rendered markup of `MotionPresence` and `MotionSurface`.

mod common;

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
