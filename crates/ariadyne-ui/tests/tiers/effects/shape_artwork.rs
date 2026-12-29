//! Live and standalone artwork contracts from upstream's shape-artwork.test.ts.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn live_and_exported_layers_share_geometry_and_paint_roles() {
    let live = render(|| {
        rsx! {
            for &name in SignatureShape::ALL {
                for filled in [true, false] {
                    ShapeArtwork {
                        name, filled, rotation: 73.0, shadow_angle: -132.0, echo_angle: 91.0,
                        label: "Selected artwork", class: "custom", id: name.name(),
                    }
                }
            }
        }
    });
    let mut images = live.split("<svg").skip(1);
    let colors = ShapeArtworkColors {
        fill: Some("#123456".into()),
        echo: Some("#abcdef".into()),
        shadow: Some("#010203".into()),
    };
    assert_eq!(SignatureShape::ALL.len(), 12);
    for &name in SignatureShape::ALL {
        for filled in [true, false] {
            let options = ShapeArtworkOptions {
                name,
                filled,
                rotation: 73.0,
                shadow_angle: -132.0,
                echo_angle: 91.0,
                label: Some("Selected artwork".into()),
                ..Default::default()
            };
            let Some(image) = images.next() else {
                panic!("missing {}", name.name());
            };
            assert_has(
                image,
                &[
                    r#"data-slot="shape-artwork""#,
                    r#"class="v-shape-artwork custom""#,
                    r#"data-tone="pink""#,
                    r#"data-quiet="true""#,
                    r#"focusable="false""#,
                    &format!(r#"data-shape="{}""#, name.name()),
                ],
            );
            assert_lacks(image, &["aria-hidden", "data-ambient", "data-morph-to"]);
            let svg = shape_artwork_svg(&options, Some(&colors));
            assert_lacks(&shape_artwork_svg(&options, None), &["var("]);
            for (markup, standalone) in [(image, false), (svg.as_str(), true)] {
                assert_has(
                    markup,
                    &[
                        r#"viewBox="-20 -20 140 140""#,
                        r#"role="img""#,
                        r#"aria-label="Selected artwork""#,
                    ],
                );
                let mut groups = markup.split("<g ").skip(1);
                for (key, transform, opacity, width, token, color) in [
                    (
                        "shadow",
                        "translate(-6.022 -6.688) rotate(73 50 50)",
                        "0.18",
                        "1.5",
                        "var(--ink-fixed, #111111)",
                        "#010203",
                    ),
                    (
                        "echo",
                        "translate(9 -6) rotate(164 50 50)",
                        "0.42",
                        "0.85",
                        "var(--v-text, #14171B)",
                        "#abcdef",
                    ),
                    (
                        "fill",
                        "rotate(73 50 50)",
                        "1",
                        "1.5",
                        "var(--v-pink, #F0A4CC)",
                        "#123456",
                    ),
                ] {
                    let Some(group) = groups.next() else {
                        panic!("missing {key}");
                    };
                    let paint = if standalone { color } else { token };
                    let (fill, stroke) = if filled && key != "echo" {
                        (paint, "none")
                    } else {
                        ("none", paint)
                    };
                    assert_has(
                        group,
                        &[
                            &format!(r#"data-artwork-layer="{key}""#),
                            &format!(r#"transform="{transform}""#),
                            &format!(r#"opacity="{opacity}""#),
                            &format!(r#" d="{}""#, name.path()),
                            &format!(r#"fill="{fill}""#),
                            &format!(r#"stroke="{stroke}""#),
                            &format!(r#"stroke-width="{width}""#),
                            r#"stroke-linejoin="round""#,
                        ],
                    );
                }
                assert!(groups.next().is_none());
            }
        }
    }
    assert!(images.next().is_none());
}

#[test]
fn every_control_hull_including_round_strokes_fits_at_any_angle() {
    for &name in SignatureShape::ALL {
        let points = name
            .path()
            .split(['M', 'C', 'Z', ' '])
            .filter(|s| !s.is_empty())
            .map(str::parse::<f64>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap_or_default();
        assert_eq!(points.len(), 2 + 96 * 6);
        for pair in points.as_chunks::<2>().0 {
            let radius = (pair[0] - 50.0).hypot(pair[1] - 50.0);
            assert!(radius + 9.0 + 1.5 / 2.0 < 70.0);
            assert!(radius + 9.0_f64.hypot(-6.0) + 0.85 / 2.0 < 70.0);
        }
    }
}

#[test]
fn toggles_remove_layers_and_nonfinite_angles_fall_back() {
    let options = ShapeArtworkOptions {
        shadow: false,
        echo: false,
        filled: false,
        rotation: f64::INFINITY,
        shadow_angle: f64::NAN,
        ..Default::default()
    };
    let live = render(|| {
        rsx! {
            ShapeArtwork {
                shadow: false, echo: false, filled: false, rotation: f64::INFINITY,
                shadow_angle: f64::NAN,
            }
        }
    });
    for markup in [live, shape_artwork_svg(&options, None)] {
        assert_eq!(markup.matches("<g ").count(), 1);
        assert_has(
            &markup,
            &[
                r#"data-artwork-layer="fill""#,
                r#"transform="rotate(0 50 50)""#,
                r#"fill="none""#,
                r#"aria-hidden="true""#,
            ],
        );
    }
    let code = shape_artwork_code(&options);
    assert_lacks(&code, &["NaN", "Infinity", "inf"]);
    assert_has(
        &code,
        &[
            "rotation: 0.0,",
            "shadow_angle: 45.0,",
            "name: SignatureShape::Daisy12,",
        ],
    );
    assert_eq!(
        shape_artwork_svg(&Default::default(), Some(&Default::default())),
        shape_artwork_svg(&Default::default(), None)
    );
    let rotated = ShapeArtworkOptions {
        rotation: 725.0,
        ..Default::default()
    };
    assert_has(&shape_artwork_code(&rotated), &["rotation: 5.0,"]);
}

#[test]
fn svg_escapes_xml_and_snippet_preserves_every_setting() {
    let label = r#"Seed </title><script>alert("x")</script> & "friends""#;
    let escaped = "Seed &lt;/title&gt;&lt;script&gt;alert(&quot;x&quot;)&lt;/script&gt; &amp; &quot;friends&quot;";
    let mut options = ShapeArtworkOptions {
        label: Some(label.into()),
        ..Default::default()
    };
    let colors = ShapeArtworkColors {
        fill: Some(r#"" onload="alert(1)"#.into()),
        ..Default::default()
    };
    let svg = shape_artwork_svg(&options, Some(&colors));
    assert_lacks(&svg, &["<script", " onload=\""]);
    assert_has(
        &svg,
        &[
            &format!("<title>{escaped}</title>"),
            &format!(r#"aria-label="{escaped}""#),
            r#"fill="&quot; onload=&quot;alert(1)""#,
        ],
    );
    options = ShapeArtworkOptions {
        name: SignatureShape::SeedWing,
        tone: ShapeArtworkTone::Blue,
        rotation: 22.0,
        filled: false,
        shadow: false,
        shadow_angle: 130.0,
        echo_angle: -77.0,
        ..options
    };
    let code = shape_artwork_code(&options);
    syn::parse_file(&code).unwrap();
    assert_has(
        &code,
        &[
            "use ariadyne_ui::ui::{ShapeArtwork, ShapeArtworkTone, SignatureShape};",
            "use dioxus::prelude::*;",
            "#[component]\npub fn Artwork() -> Element {",
            "rsx! {\n        ShapeArtwork {",
            "name: SignatureShape::SeedWing,",
            "tone: ShapeArtworkTone::Blue,",
            "rotation: 22.0,",
            "filled: false,",
            "shadow: false,",
            "shadow_angle: 130.0,",
            "echo: true,",
            "echo_angle: -77.0,",
            r#"label: "Seed </title><script>alert(\"x\")</script> & \"friends\"","#,
            r#"style: "width: 100%; max-width: 400px;","#,
        ],
    );
    assert_lacks(
        &code,
        &[
            "@/components/ui/",
            "<ShapeArtwork",
            "shadowAngle",
            "className",
            "style={{",
        ],
    );
    options.label = Some("path\\name\n{literal}".into());
    assert_has(
        &shape_artwork_code(&options),
        &[r#"label: "path\\name\n{{literal}}","#],
    );
    assert!(!SignatureShape::ALL.iter().any(|s| s.name() == "__proto__"));
}

#[test]
fn breathing_is_exported_only_to_the_snippet() {
    let mut options = ShapeArtworkOptions {
        ambient: true,
        morph_to: Some(SignatureShape::Cushion),
        morph_duration: 7.0,
        motion_delay: 1.2,
        ..Default::default()
    };
    assert_has(
        &shape_artwork_code(&options),
        &[
            "ambient: true,",
            "morph_to: SignatureShape::Cushion,",
            "morph_duration: 7.0,",
            "motion_delay: 1.2,",
        ],
    );
    assert_eq!(
        shape_artwork_svg(&options, None),
        shape_artwork_svg(&Default::default(), None)
    );
    assert_lacks(&shape_artwork_svg(&options, None), &["<animate", "<script"]);
    options.morph_duration = f64::INFINITY;
    options.motion_delay = f64::NAN;
    assert_has(
        &shape_artwork_code(&options),
        &["morph_duration: 10.0,", "motion_delay: 0.0,"],
    );
    options.morph_duration = 100.0;
    options.motion_delay = -2.0;
    assert_has(
        &shape_artwork_code(&options),
        &["morph_duration: 20.0,", "motion_delay: 0.0,"],
    );
    options.ambient = false;
    assert_lacks(
        &shape_artwork_code(&options),
        &["ambient:", "morph_to:", "morph_duration:", "motion_delay:"],
    );
    options.ambient = true;
    options.morph_to = None;
    assert_lacks(&shape_artwork_code(&options), &["morph_to:"]);
    let live = render(|| {
        rsx! { ShapeArtwork { ambient: true, morph_to: SignatureShape::Cushion, "data-tone": "custom" } }
    });
    assert_has(
        &live,
        &[
            r#"data-ambient="true""#,
            r#"data-morph-to="cushion""#,
            r#"data-tone="custom""#,
            r#"data-quiet="true""#,
        ],
    );
}
