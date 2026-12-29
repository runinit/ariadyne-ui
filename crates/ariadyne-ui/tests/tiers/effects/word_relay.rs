//! Server-rendered markup contract of [`WordRelay`].

use crate::common;

use ariadyne_ui::ui::{RelayOrder, WordRelay, WordRelayDirection, WordRelaySplit, WordRelayTone};
use dioxus::prelude::*;

#[test]
fn renders_accessible_resting_phrase_relay() {
    fn app() -> Element {
        rsx! {
            WordRelay {
                words: vec!["calm".to_string(), "clear".to_string(), "ready".to_string()],
                index: Some(1),
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"class="v-word-relay""#,
            r#"data-slot="word-relay""#,
            r#"data-tone="pink""#,
            r#"data-relay-split="phrase""#,
            r#"data-motion-quiet="true""#,
            r#"data-running="false""#,
            r#"<span class="v-word-relay__accessible">clear</span>"#,
            r#"aria-hidden="true""#,
            r#"data-relay-phrase="""#,
            r#"data-selected="false""#,
            r#"data-selected="true""#,
            r#"data-relay-unit="""#,
        ],
    );
    common::assert_lacks(&html, &["NaN"]);
}

#[test]
fn clamps_index_and_handles_empty_words() {
    fn app_clamped() -> Element {
        rsx! {
            WordRelay {
                words: vec!["first".to_string(), "second".to_string()],
                index: Some(99),
            }
        }
    }
    let html = common::render(app_clamped);
    common::assert_has(
        &html,
        &[r#"class="v-word-relay__accessible">second</span>"#],
    );

    fn app_empty() -> Element {
        rsx! {
            WordRelay {
                words: Vec::<String>::new(),
            }
        }
    }
    let empty_html = common::render(app_empty);
    common::assert_has(
        &empty_html,
        &[
            r#"data-slot="word-relay""#,
            r#"class="v-word-relay__accessible"></span>"#,
        ],
    );
    common::assert_lacks(&empty_html, &["data-relay-phrase="]);
}

#[test]
fn splits_words_and_graphemes_preserving_emoji_clusters() {
    fn app_word() -> Element {
        rsx! {
            WordRelay {
                words: vec!["quiet notes".to_string()],
                split: WordRelaySplit::Word,
                tone: WordRelayTone::Olive,
            }
        }
    }
    let word_html = common::render(app_word);
    common::assert_has(
        &word_html,
        &[
            r#"data-relay-split="word""#,
            r#"data-tone="olive""#,
            r#"<span data-relay-word="" data-relay-unit="">quiet</span>"#,
            r#"<span data-relay-word="" data-relay-unit="">notes</span>"#,
        ],
    );

    fn app_grapheme() -> Element {
        rsx! {
            WordRelay {
                words: vec!["A 👩‍🚀".to_string()],
                split: WordRelaySplit::Grapheme,
                stagger_from: RelayOrder::Center,
                direction: WordRelayDirection::Down,
            }
        }
    }
    let grapheme_html = common::render(app_grapheme);
    common::assert_has(
        &grapheme_html,
        &[
            r#"data-relay-split="grapheme""#,
            r#"<span data-relay-unit="">A</span>"#,
            r#"<span data-relay-unit="">👩‍🚀</span>"#,
        ],
    );
}

#[test]
fn forwards_caller_attributes_and_overrides() {
    fn app() -> Element {
        rsx! {
            WordRelay {
                words: vec!["one".to_string(), "two".to_string()],
                default_index: 1,
                tone: WordRelayTone::Blue,
                id: "relay-custom",
                class: "extra",
                style: "font-weight:600",
                "aria-live": "polite",
                "data-test": "ok",
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"id="relay-custom""#,
            r#"class="v-word-relay extra""#,
            r#"style="font-weight:600""#,
            r#"aria-live="polite""#,
            r#"data-tone="blue""#,
            r#"data-test="ok""#,
            r#"class="v-word-relay__accessible">two</span>"#,
        ],
    );
}
