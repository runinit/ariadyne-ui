//! Server markup and scroll geometry of the decorative organism.

use crate::common;

#[path = "../../../../ariadyne-effects/src/ui/scroll_organism/geometry.rs"]
mod geometry;

use ariadyne_ui::ui::{ScrollOrganism, SignatureShape};
use common::*;
use dioxus::prelude::*;

#[test]
fn server_renders_a_still_decorative_pebble() {
    let html = render(|| rsx! { ScrollOrganism {} });
    let root = html.split('>').next().unwrap();
    assert_has(
        root,
        &[
            r#"class="v-scroll-organism""#,
            r#"data-slot="scroll-organism""#,
            r#"data-quiet="true""#,
            r#"aria-hidden="true""#,
            "--organism-size:104px",
        ],
    );
    assert_has(
        &html,
        &[r#"data-slot="shape-morph""#, r#"data-shape="pebble-soft""#],
    );
    assert_lacks(&html, &["role=", "transform:", "tabindex="]);
}

#[test]
fn caller_can_style_and_position_the_shape() {
    let html = render(|| {
        rsx! {
            ScrollOrganism {
                id: "story", class: "edge", style: "position:absolute", shape: SignatureShape::Cloud3,
                size: 420.0, travel: 20.0, "data-slot": "companion",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="story""#,
            r#"class="v-scroll-organism edge""#,
            r#"data-slot="companion""#,
            r#"data-shape="cloud-3""#,
            "--organism-size:300px;position:absolute",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="scroll-organism""#]);
}

#[test]
fn bounds_size_and_recovers_from_non_finite_values() {
    for (size, expected) in [
        (0.0, 24.0),
        (92.5, 92.5),
        (401.0, 300.0),
        (f64::NAN, 104.0),
        (f64::INFINITY, 104.0),
        (f64::NEG_INFINITY, 104.0),
    ] {
        assert_eq!(geometry::size_px(size), expected);
    }
}

#[test]
fn interpolates_each_quarter_and_preserves_area() {
    for (p, x, sx) in [
        (0.0, 0.0, 1.0),
        (0.125, -12.0, 1.06),
        (0.25, -24.0, 1.12),
        (0.375, -7.0, 1.0),
        (0.5, 10.0, 0.88),
        (0.625, -13.0, 0.98),
        (0.75, -36.0, 1.08),
        (0.875, -18.0, 1.04),
        (1.0, 0.0, 1.0),
    ] {
        let [left, y, angle, width, height] = geometry::pose(p, 20.0);
        assert_eq!(left, x);
        assert_eq!(y, 20.0 * (p - 0.5));
        assert_eq!(angle, (1.0 - p) * -18.0 + p * 220.0);
        assert!((width - sx).abs() < 1e-12);
        assert!((height - 1.0 / sx).abs() < 1e-12);
    }
    assert_eq!(geometry::pose(-0.1, 50.0), [0.0, -25.0, -18.0, 1.0, 1.0]);
    assert_eq!(geometry::pose(1.1, 50.0), [0.0, 25.0, 220.0, 1.0, 1.0]);
}
