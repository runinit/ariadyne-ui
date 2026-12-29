//! Server-rendered sculpture stills, local assets and invalid geometry.

use crate::common;

use ariadyne_ui::ui::{
    GlyphSculpture, SculptureGeometryInput, SculptureSurface, SurfaceKind, SurfaceOptions,
    load_sculpture_bytes, sculpture_from_svg,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn paused_bloom_is_decorative_before_canvas() {
    let html = render(|| rsx! { GlyphSculpture { paused: true } });
    assert_has(
        &html,
        &[
            r#"data-form="bloom""#,
            r#"data-tone="rose""#,
            r#"aria-hidden="true""#,
            " inert=true",
            r#"data-moving="false""#,
            r#"data-renderer="pending""#,
            r#"data-slot="glyph-sculpture-still""#,
            r#"data-slot="glyph-sculpture-canvas""#,
        ],
    );
    assert!(html.len() > 1500);
    assert!(
        html.split_once("<pre")
            .and_then(|(_, pre)| pre.split_once("</pre>"))
            .is_some_and(|(text, _)| text.contains('@'))
    );
}

fn triangle() -> SculptureGeometryInput {
    SculptureGeometryInput {
        positions: vec![0., 0., 0., 2., 0., 0., 0., 2., 0.],
        triangles: Some(vec![0, 1, 2]),
        normals: None,
    }
}

#[test]
fn custom_mesh_supports_all_three_stills() {
    let html = render(|| rsx! { GlyphSculpture { geometry: triangle(), paused: true } });
    assert_has(
        &html,
        &[
            r#"data-form="custom""#,
            r#"data-moving="false""#,
            r#"aria-hidden="true""#,
            "<pre",
        ],
    );
    assert!(html.len() > 600);
    let prints = render(|| {
        rsx! {
            for kind in [SurfaceKind::Dither, SurfaceKind::Ink] {
                SculptureSurface {
                    geometry: triangle(), paused: true,
                    surface_options: SurfaceOptions { kind, ..Default::default() },
                }
            }
        }
    });
    assert_has(
        &prints,
        &[
            r#"data-slot="ink-sculpture""#,
            r#"data-slot="dither-sculpture""#,
        ],
    );
    for part in [
        "sculpture-print-still",
        "<path",
        r#"fill="currentColor""#,
        r#"viewBox="0 0 96 72""#,
    ] {
        assert_eq!(prints.matches(part).count(), 2, "{prints}");
    }
    assert_lacks(&prints, &[r#" d="""#, "<pre"]);
}

#[test]
fn invalid_mesh_exposes_a_status_message() {
    let html = render(|| {
        rsx! {
            GlyphSculpture {
                geometry: SculptureGeometryInput::default(),
                aria_hidden: "true", inert: true, role: "presentation",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-renderer="error""#,
            r#"role="status""#,
            "sculpture-error",
            "Use 3–16,000 vertices",
        ],
    );
    assert_lacks(&html, &["aria-hidden", " inert", "<pre"]);
}

#[test]
fn root_merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            GlyphSculpture {
                id: "preview", class: "custom", style: "height:210px", color: "red",
                "data-tone": "sky",
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-sculpture-surface",
            "v-glyph-sculpture",
            "custom",
            "height:210px",
            "color:red",
            r#"id="preview""#,
            r#"data-tone="sky""#,
        ],
    );
    assert_lacks(&html, &[r#"data-tone="rose""#]);
}

#[test]
fn bounded_import_dispatches_by_content() -> Result<(), String> {
    let square = "<svg><path d='M0 0h20v20h-20z'/></svg>";
    let direct = sculpture_from_svg(square, 0.14)?;
    assert!(!direct.triangles.is_empty());
    assert_eq!(load_sculpture_bytes(square.as_bytes())?, direct);
    assert_eq!(
        load_sculpture_bytes(format!(" <?xml version='1.0'?>{square}").as_bytes())?,
        direct
    );
    assert!(sculpture_from_svg("<svg><script/></svg>", 0.14).is_err());
    assert!(load_sculpture_bytes(b"glTF").is_err_and(|e| e.contains("GLB file")));
    assert!(
        load_sculpture_bytes(b"unsupported").is_err_and(|e| e.contains("Choose a self-contained"))
    );
    assert!(
        load_sculpture_bytes(&vec![0; 8 * 1024 * 1024 + 1]).is_err_and(|e| e.contains("8 MiB"))
    );
    let mut png = [0; 24];
    png[..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    png[16..20].copy_from_slice(&9000_u32.to_be_bytes());
    png[20..].copy_from_slice(&9000_u32.to_be_bytes());
    assert!(load_sculpture_bytes(&png).is_err_and(|e| e.contains("4 million")));
    Ok(())
}
