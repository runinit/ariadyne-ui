//! Markup tests for [`ParticleText`](ariadyne_ui::ui::ParticleText).

use crate::common;

use ariadyne_ui::ui::{ParticleText, ReferenceTextSize};
use dioxus::prelude::*;

#[test]
fn renders_readable_still_markup_before_browser_apis() {
    let html = common::render(|| {
        rsx! {
            ParticleText { text: "A 👩‍🚀 thought", paused: true }
        }
    });
    assert!(html.contains(r#"data-slot="particle-text""#), "{html}");
    assert!(html.contains(r#"data-size="default""#), "{html}");
    assert!(html.contains(r#"data-running="false""#), "{html}");
    assert!(!html.contains("data-ready="), "{html}");
    assert!(html.contains("A 👩‍🚀 thought"), "{html}");
    assert!(html.contains(r#"class="v-particle-text__words""#), "{html}");
    assert!(html.contains("<canvas"), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(!html.contains("NaN"), "{html}");
    assert!(!html.contains("Infinity"), "{html}");
}

#[test]
fn renders_sizes_and_merges_caller_overrides() {
    let sm = common::render(|| {
        rsx! {
            ParticleText {
                text: "Small",
                size: ReferenceTextSize::Sm,
                density: 3.0,
                particle_size: 1.0,
                repel_radius: 100.0,
                replay_key: 2_u64,
                id: "pt-sm",
                class: "extra",
                style: "color: red;",
                aria_label: "Particle headline",
            }
        }
    });
    assert!(sm.contains(r#"data-size="sm""#), "{sm}");
    assert!(sm.contains(r#"id="pt-sm""#), "{sm}");
    assert!(sm.contains("v-particle-text extra"), "{sm}");
    assert!(sm.contains("color: red;"), "{sm}");
    assert!(sm.contains(r#"aria-label="Particle headline""#), "{sm}");
    assert!(sm.contains(r#"data-running="false""#), "{sm}");

    let lg = common::render(|| {
        rsx! {
            ParticleText { text: "Large", size: ReferenceTextSize::Lg, paused: false }
        }
    });
    assert!(lg.contains(r#"data-size="lg""#), "{lg}");
    assert!(lg.contains(r#"data-running="false""#), "{lg}");
}
