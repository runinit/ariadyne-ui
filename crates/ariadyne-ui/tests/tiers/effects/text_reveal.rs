//! Server-rendered markup contract for TextReveal.

use crate::common;

use ariadyne_ui::ui::{
    TextReveal, TextRevealAs, TextRevealDirection, TextRevealSplit, TextRevealVariant,
};
use dioxus::prelude::*;

#[test]
fn default_renders_span_word_split_and_resting_state() {
    let html = common::render(|| {
        rsx! {
            TextReveal { text: "Quietly arriving" }
        }
    });
    assert!(html.starts_with("<span "));
    assert!(html.contains(r#"class="v-text-reveal""#));
    assert!(html.contains(r#"data-slot="text-reveal""#));
    assert!(html.contains(r#"data-reveal-variant="rise""#));
    assert!(html.contains(r#"data-reveal-split="word""#));
    assert!(html.contains(r#"data-motion-quiet="true""#));
    assert!(!html.contains("data-line-state="));
    assert!(html.contains(r#"<span class="v-text-reveal__accessible">Quietly arriving</span>"#));
    assert!(html.contains(r#"data-reveal-visual="""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert_eq!(html.matches("data-reveal-word=").count(), 2);
    assert_eq!(html.matches("data-reveal-unit=").count(), 2);
}

#[test]
fn semantic_tags_and_variants_emit_upstream_tokens() {
    let tags = common::render(|| {
        rsx! {
            TextReveal { id: "t-span", text: "Heading", as_tag: TextRevealAs::Span }
            TextReveal { id: "t-p", text: "Heading", as_tag: TextRevealAs::P }
            TextReveal { id: "t-h1", text: "Heading", as_tag: TextRevealAs::H1 }
            TextReveal { id: "t-h2", text: "Heading", as_tag: TextRevealAs::H2 }
            TextReveal { id: "t-h3", text: "Heading", as_tag: TextRevealAs::H3 }
        }
    });
    for (id, expected) in [
        ("t-span", "span"),
        ("t-p", "p"),
        ("t-h1", "h1"),
        ("t-h2", "h2"),
        ("t-h3", "h3"),
    ] {
        assert!(
            tags.contains(&format!(r#"<{expected} id="{id}""#))
                || tags.contains(&format!(r#"<{expected} class="v-text-reveal" id="{id}""#))
                || tags.contains(&format!(r#"id="{id}""#))
                    && tags.contains(&format!("</{expected}>")),
            "missing <{expected}> for {id} in: {tags}"
        );
    }

    let variants = common::render(|| {
        rsx! {
            TextReveal { text: "Motion", variant: TextRevealVariant::Rise, direction: TextRevealDirection::Down }
            TextReveal { text: "Motion", variant: TextRevealVariant::Fade, direction: TextRevealDirection::Down }
            TextReveal { text: "Motion", variant: TextRevealVariant::Soften, direction: TextRevealDirection::Down }
            TextReveal { text: "Motion", variant: TextRevealVariant::Fold, direction: TextRevealDirection::Down }
            TextReveal { text: "Motion", variant: TextRevealVariant::Bloom, direction: TextRevealDirection::Down }
            TextReveal { text: "Motion", variant: TextRevealVariant::Scale, direction: TextRevealDirection::Down }
            TextReveal { text: "Motion", variant: TextRevealVariant::Settle, direction: TextRevealDirection::Down }
        }
    });
    for expected in ["rise", "fade", "soften", "fold", "bloom", "scale", "settle"] {
        assert!(variants.contains(&format!(r#"data-reveal-variant="{expected}""#)));
    }
}

#[test]
fn grapheme_split_keeps_emoji_and_marks_intact() {
    let html = common::render(|| {
        rsx! {
            TextReveal {
                text: "A 👩\u{200D}👩\u{200D}👧\u{200D}👦 e\u{0301}",
                split: TextRevealSplit::Grapheme,
            }
        }
    });
    assert!(html.contains(r#"data-reveal-split="grapheme""#));
    assert_eq!(html.matches("data-reveal-word=").count(), 3);
    assert_eq!(html.matches("data-reveal-unit=").count(), 3);
    assert!(html.contains("👩\u{200D}👩\u{200D}👧\u{200D}👦"));
    assert!(html.contains("e\u{0301}"));
}

#[test]
fn text_split_renders_single_unit_and_omits_when_empty() {
    let html = common::render(|| {
        rsx! {
            TextReveal {
                text: "Single block",
                split: TextRevealSplit::Text,
            }
        }
    });
    assert!(html.contains(r#"data-reveal-split="text""#));
    assert_eq!(html.matches("data-reveal-unit=").count(), 1);
    assert!(!html.contains("data-reveal-word="));

    let empty = common::render(|| {
        rsx! {
            TextReveal {
                text: "",
                split: TextRevealSplit::Text,
            }
        }
    });
    assert_eq!(empty.matches("data-reveal-unit=").count(), 0);
}

#[test]
fn line_split_renders_measure_node_and_measuring_state() {
    let html = common::render(|| {
        rsx! {
            TextReveal {
                text: "Wrapped line heading",
                split: TextRevealSplit::Line,
            }
        }
    });
    assert!(html.contains(r#"data-reveal-split="line""#));
    assert!(html.contains(r#"data-line-state="measuring""#));
    assert!(html.contains(r#"data-reveal-measure="""#));
    assert!(html.contains(r#"data-reveal-visual="""#));
    assert!(!html.contains("data-reveal-line="));
}

#[test]
fn caller_attributes_and_classes_merge() {
    let html = common::render(|| {
        rsx! {
            TextReveal {
                text: "Merged",
                id: "tr-custom",
                class: "hero-line",
                style: "letter-spacing: -0.02em",
                "data-test": "yes",
            }
        }
    });
    assert!(html.contains(r#"id="tr-custom""#));
    assert!(html.contains(r#"class="v-text-reveal hero-line""#));
    assert!(html.contains("letter-spacing: -0.02em"));
    assert!(html.contains(r#"data-test="yes""#));
}
