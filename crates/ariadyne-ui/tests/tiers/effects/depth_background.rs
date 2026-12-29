//! Server-rendered depth artwork and caller attributes.

use crate::common;

use ariadyne_ui::ui::{DepthBackground, DepthBackgroundVariant};
use dioxus::prelude::*;

#[test]
fn orbital_is_deterministic_inert_and_forwards_attributes() {
    fn app() -> Element {
        rsx! {
            DepthBackground {
                variant: DepthBackgroundVariant::Orbital,
                seed: "31",
                density: 0.5,
                class: "scene",
                id: "sky",
                style: "isolation:isolate",
                top: "2px",
            }
        }
    }
    let html = common::render(app);
    assert_eq!(html, common::render(app));
    common::assert_has(
        &html,
        &[
            r#"data-slot="depth-background""#,
            r#"data-variant="orbital""#,
            r#"data-active="false""#,
            r#"data-quiet="false""#,
            r#"aria-hidden="true""#,
            r#"inert="inert""#,
            r#"class="v-depth-background scene""#,
            r#"id="sky""#,
            "top:2px;isolation:isolate",
            r#"data-depth-layer="far""#,
            r#"data-depth-layer="middle""#,
            r#"data-depth-layer="near""#,
        ],
    );
    assert_eq!(html.matches("v-depth-background__orbital").count(), 12);
    common::assert_lacks(
        &html,
        &[
            "NaN",
            "undefined",
            "Infinity",
            "radial-gradient",
            "tabindex=",
            "role=",
        ],
    );
}

#[test]
fn zero_strength_keeps_the_default_pollen_and_contours_are_bounded() {
    fn app() -> Element {
        rsx! {
            DepthBackground { intensity: 0.0 }
            DepthBackground { variant: DepthBackgroundVariant::Contour, density: -1.0 }
        }
    }
    let html = common::render(app);
    common::assert_has(&html, &[r#"data-variant="pollen""#, r#"data-quiet="true""#]);
    assert_eq!(html.matches("v-depth-background__pollen").count(), 42);
    assert_eq!(html.matches("v-depth-background__contour").count(), 3);
    assert_eq!(html.matches("<g ").count(), 27);
}
