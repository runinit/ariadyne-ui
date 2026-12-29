//! PixelSwap's initial mask, interactive layer and forwarded attributes.

use crate::common;

use ariadyne_ui::ui::PixelSwap;
use common::{assert_has, render};
use dioxus::prelude::*;

fn scenes<const ACTIVE: bool>() -> Element {
    rsx! {
        PixelSwap {
            active: ACTIVE,
            first: rsx! { button { "First action" } },
            second: rsx! { button { "Second action" } },
            class: "study",
            id: "sample",
            style: "max-width:480px",
        }
    }
}

#[test]
fn selected_scene_is_visible_and_interactive() {
    for (active, html) in [
        (false, render(scenes::<false>)),
        (true, render(scenes::<true>)),
    ] {
        assert_has(
            &html,
            &[
                r#"class="v-pixel-swap study""#,
                r#"id="sample""#,
                "max-width:480px",
                r#"data-slot="pixel-swap""#,
                &format!(r#"data-active="{active}""#),
                r#"clipPathUnits="objectBoundingBox""#,
                "clip-path:url(#pixel-",
            ],
        );
        assert_eq!(html.matches(" inert=true").count(), 1);
        assert_eq!(html.matches("<rect").count(), 60);
        let mut layers = html.split("<div").skip(2);
        let first = layers.next().unwrap();
        let second = layers.next().unwrap();
        assert!(first.contains("First action"));
        assert!(second.contains("Second action"));
        assert!(first.contains(if active {
            "visibility:hidden"
        } else {
            "visibility:visible"
        }));
        let (hidden, shown) = if active {
            (first, second)
        } else {
            (second, first)
        };
        assert_has(hidden, &[" inert=true", r#"aria-hidden="true""#]);
        assert!(shown.contains(r#"aria-hidden="false""#));
        let width = if active { "0.101" } else { "0" };
        for tile in html.split("<rect").skip(1) {
            assert!(tile.contains(&format!(r#"width="{width}""#)));
        }
    }
}

#[test]
fn grids_are_bounded_and_reference_their_own_masks() {
    let html = render(|| {
        rsx! {
            for columns in [-1.0, 100.0] {
                PixelSwap { columns, active: false, first: rsx! { "A" }, second: rsx! { "B" } }
            }
        }
    });
    let mut ids = Vec::new();
    for grid in html.split(r#"id="pixel-"#).skip(1) {
        let id = grid.split('"').next().unwrap();
        assert!(grid.contains(&format!("clip-path:url(#pixel-{id})")));
        ids.push(id);
    }
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    let counts: Vec<_> = html
        .split("<svg")
        .skip(1)
        .map(|grid| grid.matches("<rect").count())
        .collect();
    assert_eq!(counts, [3, 240]);
}
