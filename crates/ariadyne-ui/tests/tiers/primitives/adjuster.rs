//! Server-rendered markup contract for Adjuster and MotionControls.

use crate::common;

use ariadyne_ui::ui::{Adjuster, MotionControls};
use common::*;
use dioxus::prelude::*;

#[test]
fn editor_starts_open_with_runtime_values_and_labelled_controls() {
    let html = render(|| rsx! { Adjuster { id: "panel", class: "custom" } });
    assert_has(
        &html,
        &[
            r#"id="panel""#,
            r#"class="v-adjuster custom""#,
            r#"data-slot="adjuster""#,
            r#"aria-expanded="true""#,
            r#"aria-controls="adjuster-"#,
            "Shipped runtime profile",
            r#"type="radio""#,
            r#"type="checkbox""#,
            r#"aria-label="Reach speed value""#,
            r#"value="130""#,
            r#"aria-label="Press squash value in %""#,
            r#"data-slot="adjuster-preview""#,
            r#"data-tier="pill""#,
            r#"data-morph="fill""#,
            r#"role="status""#,
            r#"aria-live="polite""#,
            "Export JSON",
            "Import JSON",
        ],
    );
    assert_eq!(html.matches(r#"type="range""#).count(), 30);
    assert_eq!(html.matches(r#"type="number""#).count(), 30);
    assert_lacks(&html, &[r#"role="alert""#, "Authored profile"]);
}

#[test]
fn closing_keeps_the_editor_mounted_and_forwards_overrides() {
    let html = render(|| rsx! { Adjuster { default_open: false, "data-slot": "custom-editor" } });
    assert_has(
        &html,
        &[
            r#"data-slot="custom-editor""#,
            r#"aria-expanded="false""#,
            r#"data-part="body""#,
            "hidden",
            "Open",
            "Body profile",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="adjuster""#]);
}

#[test]
fn selection_controls_label_the_preview_and_explain_disabled_intensity() {
    let html = render(|| rsx! { MotionControls { class: "custom", "aria-label": "Selection" } });
    assert_has(
        &html,
        &[
            r#"class="v-motion-controls custom""#,
            r#"aria-label="Selection""#,
            r#"data-slot="motion-controls""#,
            r#"role="switch""#,
            r#"aria-checked="true""#,
            r#"role="group""#,
            r#"aria-pressed="true""#,
            r#"role="tablist""#,
            r#"aria-label="Motion preview""#,
            r#"data-flow-label="land""#,
            r#"aria-label="Motion speed""#,
            r#"aria-label="Motion intensity""#,
            r#"aria-label="Pointer preview strength""#,
            r#"aria-describedby="adjuster-"#,
            "Glide has no landing to shape, so Intensity is off.",
            "Copy selection settings",
        ],
    );
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 8);
    assert_eq!(html.matches(r#"role="slider""#).count(), 3);
    assert_lacks(
        &html,
        &["Your device prefers reduced motion", "Motion is off."],
    );
}

#[test]
fn preview_is_optional() {
    let html = render(|| rsx! { MotionControls { show_preview: false } });
    assert_has(&html, &["Choose a character", "Reset motion settings"]);
    assert_lacks(&html, &["Replay selection motion", r#"role="tablist""#]);
}
