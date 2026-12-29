//! Waypoint selection and server-rendered contract for the decorative guided pointer.

use crate::common;

use ariadyne_ui::ui::{
    GuidedPointer, GuidedPointerGlyph, GuidedPointerPoint, normalize_pointer_points,
    resolve_pointer_point,
};
use common::*;
use dioxus::prelude::*;

fn point(id: &str, x: f64, y: f64) -> GuidedPointerPoint {
    GuidedPointerPoint {
        id: id.into(),
        x,
        y,
        ..Default::default()
    }
}

#[test]
fn first_valid_id_wins_without_mutating_the_input() {
    let input = vec![
        point("bad", f64::NAN, 0.0),
        GuidedPointerPoint {
            click: true,
            ..point("edge", -5.0, 4.0)
        },
        point("edge", 0.5, 0.5),
        point(" ", 0.0, 0.0),
        GuidedPointerPoint {
            pressed: true,
            ..point("held", 0.2, 0.8)
        },
    ];
    let original = input.clone();
    assert_eq!(
        normalize_pointer_points(&input),
        vec![
            GuidedPointerPoint {
                click: true,
                ..point("edge", 0.0, 1.0)
            },
            GuidedPointerPoint {
                pressed: true,
                ..point("held", 0.2, 0.8)
            },
        ]
    );
    // NaN is not equal to itself.
    assert!(input[0].x.is_nan());
    assert_eq!(input[0].id, original[0].id);
    assert_eq!(input[0].y, original[0].y);
    assert_eq!(input[1..], original[1..]);
    assert_eq!(
        normalize_pointer_points(&[point("retry", 0.0, f64::INFINITY), point("retry", 0.1, 0.6)]),
        vec![point("retry", 0.1, 0.6)]
    );
}

#[test]
fn omitted_and_unknown_selections_differ() {
    let input = [point("first", 0.2, 0.3), point("second", 0.7, 0.9)];
    assert_eq!(
        resolve_pointer_point(&input, None).as_ref(),
        Some(&input[0])
    );
    assert_eq!(
        resolve_pointer_point(&input, Some("second")).as_ref(),
        Some(&input[1])
    );
    assert_eq!(resolve_pointer_point(&input, Some("missing")), None);
    assert_eq!(resolve_pointer_point(&[], None), None);
    assert_eq!(resolve_pointer_point(&[], Some("first")), None);
}

#[test]
fn overlay_is_inert_decorative_and_visible_by_default_with_a_point() {
    let html = render(|| rsx! { GuidedPointer { points: vec![point("one", 0.5, 0.5)] } });
    assert_has(
        &html,
        &[
            "<div",
            " inert=true",
            r#"aria-hidden="true""#,
            r#"data-slot="guided-pointer""#,
            r#"data-glyph="arrow""#,
            r#"data-icon-name="mouse-pointer-2""#,
            r#"data-slot="guided-pointer-position""#,
            r#"data-slot="guided-pointer-ring""#,
            r#"data-slot="guided-pointer-glyph""#,
            "visibility:visible",
            "--guided-pointer-size:28px",
            "pointer-events:none",
        ],
    );
    assert_lacks(&html, &["role=", "tabindex=", "data-quiet", "data-state="]);
}

#[test]
fn empty_and_unknown_selections_are_hidden() {
    let empty = render(
        || rsx! { GuidedPointer { points: Vec::<GuidedPointerPoint>::new(), size: f64::NAN } },
    );
    let unknown = render(
        || rsx! { GuidedPointer { points: vec![point("one", 0.5, 0.5)], active_id: Some("missing".to_owned()), size: 4.0 } },
    );
    assert_has(&empty, &["visibility:hidden", "--guided-pointer-size:28px"]);
    assert_has(
        &unknown,
        &["visibility:hidden", "--guided-pointer-size:12px"],
    );
}

#[test]
fn hand_and_caller_attributes_survive_size_clamping() {
    let html = render(|| {
        rsx! {
            GuidedPointer {
                inert: false, "aria-hidden": "false", role: "button", tabindex: "0", "data-quiet": "false",
                id: "story", class: "accent", style: "color:red", "data-label": "preview",
                points: vec![point("one", 0.1, 0.5)], glyph: GuidedPointerGlyph::Hand, size: 120.0,
            }
        }
    });
    assert_has(
        &html,
        &[
            " inert=true",
            r#"aria-hidden="true""#,
            r#"id="story""#,
            r#"data-label="preview""#,
            "v-guided-pointer accent",
            "color:red",
            "--guided-pointer-size:64px",
            "pointer-events:none",
            r#"data-glyph="hand""#,
            r#"data-icon-name="pointer""#,
        ],
    );
    assert_lacks(
        &html,
        &["role=", "tabindex=", "data-quiet", r#"aria-hidden="false""#],
    );
}
