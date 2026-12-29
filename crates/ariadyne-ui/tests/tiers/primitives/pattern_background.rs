//! Server-rendered markup contract of [`PatternBackground`].

use ariadyne_ui::ui::{PatternBackground, PatternBackgroundVariant};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

#[test]
fn renders_all_nine_variants_with_decorative_contract() {
    let cases = [
        (PatternBackgroundVariant::Dots, "dots", false, None),
        (PatternBackgroundVariant::Grid, "grid", false, None),
        (
            PatternBackgroundVariant::Contours,
            "contours",
            true,
            Some("80"),
        ),
        (PatternBackgroundVariant::Weave, "weave", true, Some("80")),
        (
            PatternBackgroundVariant::Pebbles,
            "pebbles",
            true,
            Some("80"),
        ),
        (
            PatternBackgroundVariant::Sunwash,
            "sunwash",
            true,
            Some("320"),
        ),
        (PatternBackgroundVariant::Folds, "folds", true, Some("160")),
        (
            PatternBackgroundVariant::Sprouts,
            "sprouts",
            true,
            Some("80"),
        ),
        (PatternBackgroundVariant::None, "none", false, None),
    ];

    for (variant, name, has_svg, expected_tile) in cases {
        let html = render_element(rsx! {
            PatternBackground { variant, spacing: 20.0, opacity: 0.16 }
        });
        assert!(
            html.contains(r#"data-slot="pattern-background""#),
            "{name}: {html}"
        );
        assert!(
            html.contains(&format!(r#"data-pattern="{name}""#)),
            "{name}: {html}"
        );
        assert!(html.contains(r#"aria-hidden="true""#), "{name}: {html}");
        assert!(
            html.contains(r#"class="v-pattern-background""#),
            "{name}: {html}"
        );

        if has_svg {
            assert!(
                html.contains(r#"data-slot="pattern-background-svg""#),
                "{name}: {html}"
            );
            assert!(html.contains(r#"focusable="false""#), "{name}: {html}");
            assert!(
                !html.contains("viewBox"),
                "{name} should not set viewBox: {html}"
            );
            assert!(
                html.contains(r#"patternUnits="userSpaceOnUse""#),
                "{name}: {html}"
            );
            assert!(html.contains(r#"x="50%""#), "{name}: {html}");
            assert!(html.contains(r#"y="50%""#), "{name}: {html}");
            if let Some(tile) = expected_tile {
                assert!(
                    html.contains(&format!(r#"width="{tile}""#)),
                    "{name}: {html}"
                );
                assert!(
                    html.contains(&format!(r#"height="{tile}""#)),
                    "{name}: {html}"
                );
            }
            if variant == PatternBackgroundVariant::Weave {
                assert!(html.contains(r#"data-thread="horizontal""#), "{html}");
                assert!(html.contains(r#"data-thread="vertical""#), "{html}");
                assert!(html.contains("H69M81"), "{html}");
                assert!(html.contains("V19M25 31"), "{html}");
            }
            if variant == PatternBackgroundVariant::Sunwash {
                assert!(html.contains("radialGradient"), "{html}");
                assert!(html.contains(r#"stop-color="currentColor""#), "{html}");
            }
        } else {
            assert!(!html.contains("pattern-background-svg"), "{name}: {html}");
        }
    }
}

#[test]
fn clamps_spacing_opacity_and_merges_caller_overrides() {
    let html = render_element(rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Dots,
            spacing: 999.0,
            opacity: -1.0,
            color: "#1256a8".to_string(),
            class: "custom-bg",
            id: "bg-1",
            style: "z-index:0",
        }
    });
    assert!(
        html.contains(r#"class="v-pattern-background custom-bg""#),
        "{html}"
    );
    assert!(html.contains(r#"id="bg-1""#), "{html}");
    assert!(html.contains("--pattern-spacing:80px"), "{html}");
    assert!(html.contains("--pattern-color:#1256a8"), "{html}");
    assert!(html.contains("opacity:0"), "{html}");
    assert!(html.contains("z-index:0"), "{html}");
}

#[test]
fn namespaces_svg_ids_per_instance() {
    let html = render_element(rsx! {
        div {
            PatternBackground { variant: PatternBackgroundVariant::Sunwash }
            PatternBackground { variant: PatternBackgroundVariant::Sunwash }
        }
    });
    let mut ids = Vec::new();
    let mut rest = html.as_str();
    while let Some(pos) = rest.find(r#"id=""#) {
        rest = &rest[pos + 4..];
        if let Some(end) = rest.find('"') {
            ids.push(&rest[..end]);
            rest = &rest[end + 1..];
        }
    }
    assert_eq!(
        ids.len(),
        6,
        "expected 2 svg + 2 pattern + 2 gradient ids: {ids:?}"
    );
    let unique: std::collections::HashSet<_> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate ids found: {ids:?}");
}
