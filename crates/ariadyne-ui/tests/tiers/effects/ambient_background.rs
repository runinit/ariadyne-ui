//! Server-rendered markup contract for AmbientBackground.

use crate::common;

use ariadyne_ui::ui::{AmbientBackground, AmbientBackgroundVariant};
use common::*;
use dioxus::prelude::*;

#[test]
fn drift_starts_paused_until_visible_and_keeps_content_outside_decoration() {
    let html = render(|| rsx! { AmbientBackground { button { "Begin" } } });
    assert_has(
        &html,
        &[
            r#"data-slot="ambient-background""#,
            r#"class="v-ambient-background -drift""#,
            r#"data-variant="drift""#,
            r#"data-motion="paused""#,
            r#"data-slot="ambient-background-decoration""#,
            r#"aria-hidden="true""#,
            "inert",
            "v-ambient-background__field",
            "v-shape -blob-4",
            "v-shape -star-8",
            "v-shape -circle",
            r#"data-slot="ambient-background-content""#,
            "<button>Begin</button>",
        ],
    );
    assert_lacks(&html, &["role=", "tabindex=", "<svg"]);
}

#[test]
fn orbit_accepts_pause_and_omits_an_empty_content_surface() {
    let html = render(
        || rsx! { AmbientBackground { paused: true, variant: AmbientBackgroundVariant::Orbit } },
    );
    assert_has(
        &html,
        &[
            r#"class="v-ambient-background -orbit""#,
            r#"data-variant="orbit""#,
            r#"data-motion="paused""#,
            "v-ambient-background__piece -three",
        ],
    );
    assert_lacks(&html, &["ambient-background-content", "<svg"]);
}

#[test]
fn contour_has_four_hidden_outlines_instead_of_shapes() {
    let html = render(|| rsx! { AmbientBackground { variant: AmbientBackgroundVariant::Contour } });
    assert_has(
        &html,
        &[
            r#"class="v-ambient-background -contour""#,
            r#"data-variant="contour""#,
            r#"viewBox="0 0 600 600""#,
            r#"fill="none""#,
            r#"rx="260""#,
            r#"ry="88""#,
        ],
    );
    assert!(
        html.split_once(r#"data-slot="ambient-background-decoration""#)
            .is_some_and(|(_, dec)| dec.contains(r#"aria-hidden="true""#))
    );
    assert!(
        html.split_once("<svg")
            .is_some_and(|(_, svg)| !svg.contains(r#"aria-hidden="true""#))
    );
    assert_eq!(html.matches("<ellipse").count(), 4);
    assert_lacks(&html, &["v-ambient-background__field", "v-shape"]);
}

#[test]
fn caller_classes_join_and_caller_attributes_win() {
    let html = render(|| {
        rsx! {
            AmbientBackground { class: "welcome", style: "padding:0", "data-motion": "static", role: "region", aria_label: "Welcome" }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-ambient-background -drift welcome""#,
            "padding:0",
            r#"data-motion="static""#,
            r#"role="region""#,
            r#"aria-label="Welcome""#,
        ],
    );
    assert_lacks(&html, &[r#"data-motion="paused""#]);
}
