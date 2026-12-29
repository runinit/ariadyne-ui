//! Server markup for TextRibbon.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn static_accessible_phrase_and_decorative_path() {
    let html = render(|| rsx! { TextRibbon { text: "A little room", auto: true } });
    assert_has(
        &html,
        &[
            r#"class="v-text-ribbon""#,
            r#"data-slot="text-ribbon""#,
            r#"data-shape="wave""#,
            r#"data-tone="ink""#,
            r#"data-running="false""#,
            r#"data-direction="forward""#,
            r#"class="v-text-ribbon__accessible">A little room</span>"#,
            r#"viewBox="0 0 640 280""#,
            r#"aria-hidden="true""#,
            r#"focusable="false""#,
            r#"d="M16 162C110 60 212 68 320 162S524 258 624 142""#,
            r#"class="v-text-ribbon__guide""#,
            r#"xml:space="preserve""#,
            r#"lengthAdjust="spacingAndGlyphs""#,
            r#"startOffset="0""#,
            ">A little room · </text>",
            ">A little room · </textPath>",
        ],
    );
    assert_lacks(
        &html,
        &[
            "data-draggable",
            "data-dragging",
            "tabindex=",
            "aria-keyshortcuts",
            "role=",
            "textLength=",
        ],
    );
    let id = html
        .split_once(r#"<path id=""#)
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    assert_eq!(html.matches(&format!("href=\"#{id}\"")).count(), 2);
}

#[test]
fn draggable_circle_has_keyboard_instructions_even_when_paused() {
    let html = render(|| {
        rsx! {
            TextRibbon {
                text: "Turn", shape: TextRibbonShape::Circle, tone: TextRibbonTone::Pink,
                draggable: true, direction: TextRibbonDirection::Backward, auto: true, paused: true,
                guide: false, font_size: 100., separator: " / ",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="group""#,
            r#"tabindex="0""#,
            r#"aria-label="Move text ribbon""#,
            r#"aria-keyshortcuts="ArrowLeft ArrowRight Home""#,
            r#"data-draggable="true""#,
            r#"data-running="false""#,
            r#"data-direction="backward""#,
            r#"data-shape="circle""#,
            r#"viewBox="180 0 280 280""#,
            r#"data-tone="pink""#,
            "--ribbon-size:56px",
            ">Turn / </textPath>",
        ],
    );
    assert_lacks(&html, &["data-dragging", "<use", "v-text-ribbon__guide"]);
}

#[test]
fn caller_attributes_and_styles_merge() {
    let html = render(|| {
        rsx! {
            TextRibbon {
                text: "Across", draggable: true, class: "custom", style: "margin:2px",
                role: "region", tabindex: "-1", "aria-label": "Move words", font_size: 8.,
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-text-ribbon custom",
            "margin:2px",
            "--ribbon-size:24px",
            r#"role="region""#,
            r#"tabindex="-1""#,
            r#"aria-label="Move words""#,
        ],
    );
    assert_lacks(
        &html,
        &["Move text ribbon", r#"role="group""#, r#"tabindex="0""#],
    );
}

#[test]
fn quiet_container_keeps_all_shapes_still_and_blank_input_has_no_separator() {
    let html = render(|| {
        rsx! {
            div { "data-flow": "off",
                TextRibbon { text: "Loop", auto: true, shape: TextRibbonShape::Loop, tone: TextRibbonTone::Olive }
                TextRibbon { text: "Arch", auto: true, shape: TextRibbonShape::Arch, tone: TextRibbonTone::Blue, curvature: 0. }
                TextRibbon { text: "Line", shape: TextRibbonShape::Line, tone: TextRibbonTone::Yellow }
                TextRibbon { text: "   ", shape: TextRibbonShape::FigureEight, separator: "unused" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-shape="loop""#,
            r#"data-tone="olive""#,
            r#"data-shape="arch""#,
            r#"data-tone="blue""#,
            r#"d="M24 236C104 236 536 236 616 236""#,
            r#"data-shape="line""#,
            r#"data-tone="yellow""#,
            r#"d="M16 152H624""#,
            r#"data-shape="figure-eight""#,
        ],
    );
    assert_eq!(html.matches(r#"data-running="false""#).count(), 4);
    assert_lacks(&html, &["unused", "NaN", "Infinity"]);
}
