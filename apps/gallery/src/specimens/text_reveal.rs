use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, TextReveal, TextRevealAs, TextRevealDirection,
    TextRevealSplit, TextRevealVariant,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut replay = use_signal(|| 0_u64);
    let mut variant = use_signal(|| TextRevealVariant::Rise);
    let mut split = use_signal(|| TextRevealSplit::Word);
    let mut direction = use_signal(|| TextRevealDirection::Up);

    let variants = [
        ("Rise", TextRevealVariant::Rise),
        ("Fade", TextRevealVariant::Fade),
        ("Soften", TextRevealVariant::Soften),
        ("Fold", TextRevealVariant::Fold),
        ("Bloom", TextRevealVariant::Bloom),
        ("Scale", TextRevealVariant::Scale),
        ("Settle", TextRevealVariant::Settle),
    ];

    let splits = [
        ("Word", TextRevealSplit::Word),
        ("Grapheme", TextRevealSplit::Grapheme),
        ("Text", TextRevealSplit::Text),
        ("Line", TextRevealSplit::Line),
    ];

    rsx! {
        div { style: "display:grid;gap:14px;width:100%;min-width:0",
            TextReveal {
                id: "tr-hero",
                as_tag: TextRevealAs::H2,
                text: "Design that settles softly into view.",
                replay_key: replay,
                variant: variant(),
                split: split(),
                direction: direction(),
                style: "font-size:28px;line-height:1.15;letter-spacing:-0.02em;font-weight:600;margin:0",
            }
            TextReveal {
                id: "tr-grapheme",
                as_tag: TextRevealAs::P,
                text: "Emoji stay intact: 👩\u{200D}🚀 cafe\u{0301}",
                replay_key: replay,
                variant: TextRevealVariant::Soften,
                split: TextRevealSplit::Grapheme,
                style: "font-size:15px;line-height:1.4;margin:0;color:var(--v-text-2)",
            }
            TextReveal {
                id: "tr-line",
                as_tag: TextRevealAs::P,
                text: "Measured browser rows wrap cleanly at narrow widths without shifting layout.",
                replay_key: replay,
                variant: TextRevealVariant::Fold,
                split: TextRevealSplit::Line,
                style: "font-size:15px;line-height:1.45;margin:0;max-width:32ch",
            }
            div { style: "display:flex;flex-wrap:wrap;gap:6px;align-items:center;min-width:0",
                Button {
                    id: "tr-replay",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| replay += 1,
                    "Replay"
                }
                Button {
                    id: "tr-dir",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if direction() == TextRevealDirection::Down { "true" } else { "false" },
                    onclick: move |_| {
                        direction.set(if direction() == TextRevealDirection::Up {
                            TextRevealDirection::Down
                        } else {
                            TextRevealDirection::Up
                        });
                    },
                    if direction() == TextRevealDirection::Up { "Up" } else { "Down" }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:6px;min-width:0",
                for (label, value) in variants {
                    Button {
                        key: "{label}",
                        id: "tr-variant-{value.as_str()}",
                        size: ButtonSize::Sm,
                        variant: if variant() == value { ButtonVariant::Default } else { ButtonVariant::Ghost },
                        "aria-pressed": if variant() == value { "true" } else { "false" },
                        onclick: move |_| variant.set(value),
                        "{label}"
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:6px;min-width:0",
                for (label, value) in splits {
                    Button {
                        key: "{label}",
                        id: "tr-split-{value.as_str()}",
                        size: ButtonSize::Sm,
                        variant: if split() == value { ButtonVariant::Default } else { ButtonVariant::Outline },
                        "aria-pressed": if split() == value { "true" } else { "false" },
                        onclick: move |_| split.set(value),
                        "{label}"
                    }
                }
            }
        }
    }
}
