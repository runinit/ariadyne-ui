use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn base_layout(seed: i64) -> BentoLayout {
    BentoLayout {
        columns: 4,
        rows: 2,
        seed,
        tiles: vec![
            BentoTile {
                id: "a".into(),
                x: 0,
                y: 0,
                width: 2,
                height: 1,
                label: "Make room".into(),
            },
            BentoTile {
                id: "b".into(),
                x: 2,
                y: 0,
                width: 2,
                height: 1,
                label: "In progress".into(),
            },
            BentoTile {
                id: "c".into(),
                x: 0,
                y: 1,
                width: 1,
                height: 1,
                label: "Perspective".into(),
            },
            BentoTile {
                id: "d".into(),
                x: 1,
                y: 1,
                width: 3,
                height: 1,
                label: "Keep going".into(),
            },
        ],
    }
}

fn regrouped_layout(seed: i64) -> BentoLayout {
    BentoLayout {
        columns: 4,
        rows: 2,
        seed,
        tiles: vec![
            BentoTile {
                id: "a".into(),
                x: 0,
                y: 0,
                width: 1,
                height: 2,
                label: "Make room".into(),
            },
            BentoTile {
                id: "b".into(),
                x: 1,
                y: 0,
                width: 2,
                height: 1,
                label: "In progress".into(),
            },
            BentoTile {
                id: "c".into(),
                x: 3,
                y: 0,
                width: 1,
                height: 2,
                label: "Perspective".into(),
            },
            BentoTile {
                id: "d".into(),
                x: 1,
                y: 1,
                width: 2,
                height: 1,
                label: "Keep going".into(),
            },
        ],
    }
}

fn invalid_layout() -> BentoLayout {
    BentoLayout {
        columns: 4,
        rows: 2,
        seed: 17,
        tiles: vec![BentoTile {
            id: "only".into(),
            x: 0,
            y: 0,
            width: 2,
            height: 1,
            label: "Incomplete".into(),
        }],
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut variant = use_signal(|| BentoVariant::Classic);
    let mut seed = use_signal(|| 17_i64);
    let mut regrouped = use_signal(|| false);
    let mut custom = use_signal(|| false);
    let mut invalid = use_signal(|| false);

    let layout = if invalid() {
        invalid_layout()
    } else if regrouped() {
        regrouped_layout(seed())
    } else {
        base_layout(seed())
    };

    let render_tile = custom().then(|| {
        Callback::new(|tile: BentoTile| {
            rsx! {
                span { class: "v-bento__number", "{tile.width}\u{00d7}{tile.height}" }
                span { class: "v-bento__label", "{tile.label}" }
            }
        })
    });

    rsx! {
        div { style: "display:grid;gap:12px;width:100%",
            div { style: "display:flex;flex-wrap:wrap;gap:8px",
                Button {
                    id: "mode-classic",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| variant.set(BentoVariant::Classic),
                    "Classic"
                }
                Button {
                    id: "mode-interlock",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| variant.set(BentoVariant::Interlock),
                    "Interlock"
                }
                Button {
                    id: "reshape-seed",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| seed.set(if seed() == 17 { 42 } else { 17 }),
                    "Reshape"
                }
                Button {
                    id: "mode-regroup",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| regrouped.toggle(),
                    "Regroup"
                }
                Button {
                    id: "toggle-custom",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| custom.toggle(),
                    if custom() { "Default" } else { "Custom" }
                }
                Button {
                    id: "toggle-invalid",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| invalid.toggle(),
                    if invalid() { "Valid" } else { "Invalid" }
                }
            }
            BentoGrid {
                id: "bento-main",
                layout,
                variant: variant(),
                render_tile,
            }
        }
    }
}
