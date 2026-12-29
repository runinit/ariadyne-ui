//! SSR markup contract tests for `BentoBuilder`.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn compact_layout() -> BentoLayout {
    BentoLayout {
        columns: 4,
        rows: 2,
        seed: 7,
        tiles: vec![
            BentoTile {
                id: "a".into(),
                x: 0,
                y: 0,
                width: 2,
                height: 2,
                label: "First".into(),
            },
            BentoTile {
                id: "b".into(),
                x: 2,
                y: 0,
                width: 2,
                height: 1,
                label: "Second".into(),
            },
            BentoTile {
                id: "c".into(),
                x: 2,
                y: 1,
                width: 2,
                height: 1,
                label: "Third".into(),
            },
        ],
    }
}

#[test]
fn default_renders_builder_chrome_controls_and_status() {
    let html = common::render(|| rsx! { BentoBuilder {} });
    assert!(html.contains(r#"data-slot="bento-builder""#));
    assert!(html.contains("v-bento-builder"));
    assert!(html.contains("A place for every idea"));
    assert!(html.contains("Make the pieces yours."));
    assert!(html.contains(r#"aria-label="Templates""#));
    for name in ["Editorial", "Dashboard", "Gallery", "Showcase"] {
        assert!(html.contains(name));
    }
    assert!(html.contains("Classic"));
    assert!(html.contains("Interlock"));
    assert!(!html.contains("Reshape edges"));
    assert!(html.contains("Randomize"));
    assert!(html.contains(r#"aria-label="Bento editing workspace""#));
    assert!(html.contains("6 tiles · 24 cells. Dimensions recompose the canvas."));
    assert!(html.contains("Undo"));
    assert!(html.contains("Redo"));
    assert!(html.contains(r#"role="status""#));
    assert!(html.contains("Select a tile to edit. Drag onto another tile to swap their content."));
    assert!(html.contains("Copy layout"));
    assert!(html.contains(r#"aria-label="Columns""#));
    assert!(html.contains(r#"aria-label="Rows""#));
    assert!(html.contains("Tile label"));
    assert!(html.contains("Save label"));
    assert!(html.contains("Swap with"));
    assert!(html.contains("Swap tiles"));
    assert!(html.contains("Resize shared seams"));
    assert!(!html.contains(r#"data-slot="bento-edit-feedback""#));
}

#[test]
fn interlock_variant_renders_reshape_edges_and_svg_paint() {
    let html = common::render(|| {
        rsx! {
            BentoBuilder {
                initial_layout: compact_layout(),
                initial_variant: BentoVariant::Interlock,
            }
        }
    });
    assert!(html.contains(r#"data-variant="interlock""#));
    assert!(html.contains("Reshape edges"));
    assert!(html.contains("v-bento__paint"));
    assert!(html.contains("3 tiles · 8 cells. Dimensions recompose the canvas."));
    // Tile `a` spans (0,0) with width 2, height 2 on a 4x2 grid: only its right seam is interior.
    assert!(html.contains(r#"aria-label="Resize right seam""#));
    assert!(!html.contains(r#"aria-label="Resize left seam""#));
    assert!(!html.contains(r#"aria-label="Resize top seam""#));
    assert!(!html.contains(r#"aria-label="Resize bottom seam""#));
    assert!(!html.contains(r#"aria-label="Select First""#));
    assert!(html.contains(r#"aria-pressed="true""#));
    assert!(html.contains(r#"aria-pressed="false""#));
    assert!(html.contains(r#"data-side="right""#));
    assert!(html.contains("left: 50%; top: 50%;"));
}

#[test]
fn invalid_initial_layout_renders_alert_and_preserves_caller_attrs() {
    let html = common::render(|| {
        let invalid = BentoLayout {
            columns: 4,
            rows: 2,
            seed: 7,
            tiles: vec![BentoTile {
                id: "only".into(),
                x: 0,
                y: 0,
                width: 2,
                height: 1,
                label: "Incomplete".into(),
            }],
        };
        rsx! {
            BentoBuilder {
                initial_layout: invalid,
                id: "broken-builder",
                class: "caller-class",
                style: "margin-top: 12px;",
                "aria-label": "Custom alert",
            }
        }
    });
    assert!(html.contains(r#"role="alert""#));
    assert!(html.contains(r#"id="broken-builder""#));
    assert!(html.contains("v-bento-builder"));
    assert!(html.contains("caller-class"));
    assert!(html.contains("margin-top: 12px;"));
    assert!(html.contains(r#"aria-label="Custom alert""#));
    assert!(html.contains("Tiles must cover the whole grid."));
    assert!(!html.contains(r#"data-slot="bento-builder""#));
}

#[test]
fn caller_attributes_merge_onto_root() {
    let html = common::render(|| {
        rsx! {
            BentoBuilder {
                initial_layout: compact_layout(),
                on_value_change: |_: BentoBuilderValue| {},
                id: "builder-root",
                class: "extra-root",
                style: "gap: 16px;",
                "aria-label": "Layout editor",
            }
        }
    });
    assert!(html.contains(r#"data-slot="bento-builder""#));
    assert!(html.contains(r#"id="builder-root""#));
    assert!(html.contains("v-bento-builder"));
    assert!(html.contains("extra-root"));
    assert!(html.contains("gap: 16px;"));
    assert!(html.contains(r#"aria-label="Layout editor""#));
}

#[test]
fn scroll_viewport_and_explicit_seam_buttons_render() {
    let html = common::render(|| {
        rsx! {
            BentoBuilder {
                initial_layout: compact_layout(),
            }
        }
    });
    assert!(html.contains(r#"aria-label="Bento editing workspace""#));
    assert!(html.contains("--h: none") || html.contains("--h:none"));
    assert!(html.contains("max-height: none") || html.contains("max-height:none"));
    assert!(html.contains("v-bento-builder__scroll-hint"));
    for side in ["left", "right", "top", "bottom"] {
        assert!(html.contains(&format!(r#"aria-label="Move {side} seam backward""#)));
        assert!(html.contains(&format!(r#"aria-label="Move {side} seam forward""#)));
    }
    assert!(html.contains("Drag to swap"));
    assert!(!html.contains("Tap to select"));
}

#[test]
fn stylesheet_contains_curved_seam_safe_padding_and_clamp() {
    let css = include_str!("../../../assets/ariadyne.css");
    assert!(
        css.contains("padding-block: var(--s-7);"),
        "bento-builder interlock tiles must apply vertical safe padding"
    );
    assert!(
        css.contains(
            "padding-inline: max(var(--s-6), calc(15.75cqi / var(--bento-columns) + 8px));"
        ),
        "bento-builder interlock tiles must clear curved Bezier seam excursion"
    );
    assert!(
        css.contains(
            "@container (max-height: 120px) {@scope (:root, [data-slot=\"theme-scope\"], [data-slot=\"toast\"]) {\n.v-bento-builder__board\n    .v-bento[data-variant=\"interlock\"]\n    .v-bento__label {\n    -webkit-line-clamp: 2;\n  }\n}\n\n}"
        ),
        "bento-builder interlock labels must clamp to 2 lines in short tile containers"
    );
    assert!(
        css.contains(
            "padding: var(--s-8) max(var(--s-8), calc(15.75cqi / var(--bento-columns) + 8px));"
        ),
        "bento-grid interlock tiles must clear curved Bezier seam excursion"
    );
}

#[test]
fn hostile_interlock_layouts_render_alerts_without_geometry() {
    let html = common::render(|| {
        let layouts = [
            (4, 0, 0, 1_000_000_000, 2),
            (4, 0, 0, 2, -5),
            (9999, 0, 0, 2, 2),
            (4, i32::MAX, 0, 2, 2),
            (4, 0, i32::MAX, 2, 2),
        ]
        .map(|(columns, x, y, width, height)| {
            let mut layout = compact_layout();
            layout.columns = columns;
            let tile = &mut layout.tiles[0];
            (tile.x, tile.y, tile.width, tile.height) = (x, y, width, height);
            layout
        });
        rsx! {
            for layout in layouts {
                BentoBuilder { initial_layout: layout, initial_variant: BentoVariant::Interlock }
            }
        }
    });
    assert_eq!(html.matches(r#"role="alert""#).count(), 5);
    assert!(!html.contains("v-bento__paint"));
}
