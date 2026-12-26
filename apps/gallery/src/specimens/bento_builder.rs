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

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "width: 100%;",
            BentoBuilder {
                id: "bento-builder-main",
                initial_layout: compact_layout(),
            }
        }
    }
}
