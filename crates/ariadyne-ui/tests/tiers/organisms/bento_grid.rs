//! SSR markup contract tests for `BentoGrid`.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn six_tile_layout() -> BentoLayout {
    BentoLayout {
        columns: 6,
        rows: 4,
        seed: 17,
        tiles: vec![
            BentoTile {
                id: "tile-1".into(),
                x: 0,
                y: 0,
                width: 2,
                height: 2,
                label: "Make room for ideas".into(),
            },
            BentoTile {
                id: "tile-2".into(),
                x: 2,
                y: 0,
                width: 1,
                height: 2,
                label: "In progress".into(),
            },
            BentoTile {
                id: "tile-3".into(),
                x: 3,
                y: 0,
                width: 3,
                height: 2,
                label: "A little perspective".into(),
            },
            BentoTile {
                id: "tile-4".into(),
                x: 0,
                y: 2,
                width: 2,
                height: 2,
                label: "Things worth keeping".into(),
            },
            BentoTile {
                id: "tile-5".into(),
                x: 2,
                y: 2,
                width: 2,
                height: 2,
                label: "Next chapter".into(),
            },
            BentoTile {
                id: "tile-6".into(),
                x: 4,
                y: 2,
                width: 2,
                height: 2,
                label: "Stay curious".into(),
            },
        ],
    }
}

#[test]
fn classic_renders_grid_markup_vars_and_all_six_colors() {
    let html = common::render(|| {
        rsx! {
            BentoGrid {
                layout: six_tile_layout(),
                variant: BentoVariant::Classic,
            }
        }
    });
    assert!(html.contains(r#"data-slot="bento-grid""#));
    assert!(html.contains(r#"data-variant="classic""#));
    assert!(html.contains("v-bento"));
    assert!(html.contains("--bento-columns:6"));
    assert!(html.contains("--bento-rows:4"));
    assert!(!html.contains("v-bento__paint"));
    assert!(!html.contains("role=\"alert\""));
    for i in 0..6 {
        assert!(html.contains(&format!("v-bento__tile v-bento__color-{i}")));
        assert!(html.contains(&format!(r#"data-bento-tile="tile-{}""#, i + 1)));
        assert!(html.contains(&format!(
            r#"<span class="v-bento__number">{:02}</span>"#,
            i + 1
        )));
    }
    assert!(html.contains(r#"<span class="v-bento__label">Make room for ideas</span>"#));
    assert!(html.contains("grid-column: 1 / span 2; grid-row: 1 / span 2;"));
    assert!(html.contains("grid-column: 4 / span 3; grid-row: 1 / span 2;"));
}

#[test]
fn interlock_renders_hidden_svg_paint_layer_with_paths() {
    let html = common::render(|| {
        rsx! {
            BentoGrid {
                layout: six_tile_layout(),
                variant: BentoVariant::Interlock,
            }
        }
    });
    assert!(html.contains(r#"data-variant="interlock""#));
    assert!(html.contains(r#"class="v-bento__paint""#));
    assert!(html.contains(r#"viewBox="0 0 6 4""#));
    assert!(html.contains(r#"preserveAspectRatio="none""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains(r#"vector-effect="non-scaling-stroke""#));
    assert_eq!(html.matches("<path").count(), 6);
    assert!(html.contains("M 0 0 C "));
    assert!(html.contains(" Z"));
}

#[test]
fn custom_render_tile_replaces_default_number_and_label() {
    let html = common::render(|| {
        rsx! {
            BentoGrid {
                layout: six_tile_layout(),
                variant: BentoVariant::Classic,
                render_tile: move |tile: BentoTile| rsx! {
                    strong { class: "custom-tile", "{tile.id}: {tile.label}" }
                },
            }
        }
    });
    assert!(html.contains(r#"<strong class="custom-tile">tile-1: Make room for ideas</strong>"#));
    assert!(!html.contains("v-bento__number"));
    assert!(!html.contains("v-bento__label"));
}

#[test]
fn invalid_layout_renders_alert_and_forwards_caller_attributes() {
    let html = common::render(|| {
        let invalid = BentoLayout {
            columns: 4,
            rows: 4,
            seed: 7,
            tiles: vec![BentoTile {
                id: "only".into(),
                x: 0,
                y: 0,
                width: 2,
                height: 2,
                label: "Incomplete".into(),
            }],
        };
        rsx! {
            BentoGrid {
                id: "bento-error",
                class: "extra-alert",
                style: "padding: 8px;",
                layout: invalid,
                variant: BentoVariant::Interlock,
            }
        }
    });
    assert!(html.contains(r#"role="alert""#));
    assert!(html.contains(r#"id="bento-error""#));
    assert!(html.contains(r#"class="extra-alert""#));
    assert!(html.contains("padding: 8px;"));
    assert!(!html.contains(r#"data-slot="bento-grid""#));
    assert!(html.contains("Tiles must cover the whole grid."));
}

#[test]
fn forwards_caller_class_id_aria_and_merges_style() {
    let html = common::render(|| {
        rsx! {
            BentoGrid {
                id: "bento-main",
                class: "caller-class",
                style: "max-width: 720px;",
                "aria-label": "Feature overview",
                layout: six_tile_layout(),
                variant: BentoVariant::Classic,
            }
        }
    });
    assert!(html.contains(r#"id="bento-main""#));
    assert!(html.contains("v-bento caller-class"));
    assert!(html.contains(r#"aria-label="Feature overview""#));
    assert!(html.contains("--bento-columns:6;"));
    assert!(html.contains("--bento-rows:4;"));
    assert!(html.contains("max-width: 720px;"));
}

#[test]
fn hostile_interlock_layouts_render_alerts_without_geometry() {
    let html = common::render(|| {
        let layouts = [
            (6, 0, 0, 1_000_000_000, 2),
            (6, 0, 0, 2, -5),
            (9999, 0, 0, 2, 2),
            (6, i32::MAX, 0, 2, 2),
            (6, 0, i32::MAX, 2, 2),
        ]
        .map(|(columns, x, y, width, height)| {
            let mut layout = six_tile_layout();
            layout.columns = columns;
            let tile = &mut layout.tiles[0];
            (tile.x, tile.y, tile.width, tile.height) = (x, y, width, height);
            layout
        });
        rsx! {
            for layout in layouts {
                BentoGrid { layout, variant: BentoVariant::Interlock }
            }
        }
    });
    assert_eq!(html.matches(r#"role="alert""#).count(), 5);
    assert!(!html.contains("v-bento__paint"));
}
