//! Server markup and semantic content of the decorative portal.

use crate::common;

use ariadyne_ui::ui::{PortalField, PortalSize, living_shader::FieldTone, portal_contour};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn bare_portal_is_decorative() {
    let html = render(|| rsx! { PortalField {} });
    assert_has(
        &html,
        &[
            r#"class="v-portal-field""#,
            r#"data-slot="portal-field""#,
            r#"data-tone="balanced""#,
            r#"data-size="default""#,
            r#"data-renderer="pending""#,
            r#"data-running="false""#,
            r#"viewBox="0 0 640 440""#,
            "v-portal-field__fallback",
            "v-portal-field__fringe",
            "v-portal-field__core",
            "v-portal-field__canvas",
            &format!(r#"d="{}""#, portal_contour(0.0, 0.7, 14.0)),
            &format!(r#"d="{}""#, portal_contour(0.0, 0.7, 0.0)),
        ],
    );
    for tag in ["<svg", "<canvas"] {
        assert!(
            html.split_once(tag)
                .and_then(|(_, rest)| rest.split_once('>'))
                .is_some_and(|(attrs, _)| attrs.contains(r#"aria-hidden="true""#))
        );
    }
    assert_eq!(html.matches("<path").count(), 2);
    assert_lacks(&html, &["role=", "v-portal-field__content", "tabindex="]);
}

#[test]
fn caller_content_and_attributes_survive() {
    fn example() -> Element {
        rsx! {
            PortalField {
                paused: true,
                distortion: f64::NAN,
                intensity: 0.4,
                tone: FieldTone::Cool,
                size: PortalSize::Lg,
                role: "region",
                aria_label: "Ideas",
                class: "custom",
                style: "margin:12px",
                "data-slot": "custom-portal",
                h2 { "An open possibility" }
            }
        }
    }
    let html = render(example);
    assert_eq!(html, render(example));
    assert_has(
        &html,
        &[
            r#"role="region""#,
            r#"aria-label="Ideas""#,
            r#"class="v-portal-field custom""#,
            "margin:12px",
            "opacity: 0.4",
            r#"data-slot="custom-portal""#,
            r#"data-size="lg""#,
            r#"data-tone="cool""#,
            r#"data-running="false""#,
            r#"data-renderer="pending""#,
            r#"<div class="v-portal-field__content"><h2>An open possibility</h2></div>"#,
        ],
    );
    assert_lacks(&html, &["NaN", r#"data-slot="portal-field""#]);
}
