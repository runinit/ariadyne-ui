use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, RelayOrder, WordRelay, WordRelayDirection, WordRelaySplit,
    WordRelayTone,
};
use dioxus::prelude::*;

const PHRASES: &[&str] = &["calm", "clear", "thoughtful"];
const MULTI_WORDS: &[&str] = &["quiet notes", "warm paper"];

#[component]
pub fn Specimen() -> Element {
    let mut index = use_signal(|| 0_usize);
    let mut paused = use_signal(|| false);
    let mut split = use_signal(|| WordRelaySplit::Phrase);
    let words: Vec<String> = PHRASES.iter().map(|s| (*s).to_string()).collect();
    let multi: Vec<String> = MULTI_WORDS.iter().map(|s| (*s).to_string()).collect();
    let controlled = use_memo(move || Some(index()));

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0",
            div { style: "font-size:28px;font-weight:700;line-height:1.35;color:var(--v-ink);overflow-wrap:anywhere",
                "Build "
                WordRelay {
                    id: "wr-main",
                    words: words.clone(),
                    index: controlled,
                    paused,
                    split: split(),
                    stagger_from: RelayOrder::First,
                    direction: WordRelayDirection::Up,
                    tone: WordRelayTone::Pink,
                    on_index_change: move |next| index.set(next),
                }
                " tools."
            }
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center;min-width:0",
                Button {
                    id: "wr-prev",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        let len = PHRASES.len();
                        index.set((index() + len - 1) % len);
                    },
                    "Previous"
                }
                Button {
                    id: "wr-next",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        index.set((index() + 1) % PHRASES.len());
                    },
                    "Next"
                }
                Button {
                    id: "wr-pause",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume" } else { "Pause" }
                }
                Button {
                    id: "wr-split-phrase",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if split() == WordRelaySplit::Phrase { "true" } else { "false" },
                    onclick: move |_| split.set(WordRelaySplit::Phrase),
                    "Phrase"
                }
                Button {
                    id: "wr-split-word",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if split() == WordRelaySplit::Word { "true" } else { "false" },
                    onclick: move |_| split.set(WordRelaySplit::Word),
                    "Word"
                }
                Button {
                    id: "wr-split-grapheme",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    "aria-pressed": if split() == WordRelaySplit::Grapheme { "true" } else { "false" },
                    onclick: move |_| split.set(WordRelaySplit::Grapheme),
                    "Grapheme"
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:10px;align-items:center;font-size:18px;font-weight:600;min-width:0",
                WordRelay {
                    id: "wr-tone-pink",
                    words: words.clone(),
                    index: controlled,
                    tone: WordRelayTone::Pink,
                    paused: true,
                }
                WordRelay {
                    id: "wr-tone-olive",
                    words: words.clone(),
                    index: controlled,
                    tone: WordRelayTone::Olive,
                    paused: true,
                }
                WordRelay {
                    id: "wr-tone-blue",
                    words: words.clone(),
                    index: controlled,
                    tone: WordRelayTone::Blue,
                    paused: true,
                }
                WordRelay {
                    id: "wr-tone-yellow",
                    words: words.clone(),
                    index: controlled,
                    tone: WordRelayTone::Yellow,
                    paused: true,
                }
                WordRelay {
                    id: "wr-tone-inherit",
                    words,
                    index: controlled,
                    tone: WordRelayTone::Inherit,
                    paused: true,
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:12px;align-items:center;font-size:16px;min-width:0",
                WordRelay {
                    id: "wr-word-sample",
                    words: multi.clone(),
                    index: Some(0_usize),
                    split: WordRelaySplit::Word,
                    stagger_from: RelayOrder::Center,
                    tone: WordRelayTone::Blue,
                    paused: true,
                }
                WordRelay {
                    id: "wr-grapheme-sample",
                    words: multi,
                    index: Some(1_usize),
                    split: WordRelaySplit::Grapheme,
                    stagger_from: RelayOrder::Edges,
                    tone: WordRelayTone::Olive,
                    paused: true,
                }
            }
        }
    }
}
