//! Server-rendered markup for typography roles, financial values and change indicators.

use crate::common;

use ariadyne_ui::{
    Slot,
    ui::{Meta, Title, *},
};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_thirteen_exports_with_upstream_tags_classes_slots_and_parts() {
    let html = render(|| {
        rsx! {
            Typography {
                Caps { "Everyday type" }
                Hero { "Room to think." }
                Display { "Good things take shape" }
                SectionTitle { "A considered collection" }
                Title { "Start with the useful details" }
                Lead { "Clear language gives ideas somewhere to land." }
                Body { "Body text keeps longer thoughts comfortable to read." }
                BodySecondary { "Secondary text adds context without competing." }
                ControlText { "Save changes" }
                Meta { "Updated today at 09:41" }
                Value {
                    "128"
                    span { class: "u", "ms" }
                }
                Identifier { "note_7f3a" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-prose" data-part="root" data-slot="typography">"#,
            r#"<span class="v-caps" data-part="caps" data-slot="typography-caps">"#,
            r#"<h1 class="v-hero" data-part="hero" data-slot="typography-hero">"#,
            r#"<h1 class="v-display" data-part="display" data-slot="typography-display">"#,
            r#"<h2 class="v-section" data-part="section" data-slot="typography-section">"#,
            r#"<h3 class="v-title" data-part="title" data-slot="typography-title">"#,
            r#"<p class="v-lead" data-part="lead" data-slot="typography-lead">"#,
            r#"<p class="v-body" data-part="body" data-slot="typography-body">"#,
            r#"<p class="v-body-2" data-part="body-secondary" data-slot="typography-body-secondary">"#,
            r#"<span class="v-control" data-part="control" data-slot="typography-control">"#,
            r#"<span class="v-meta" data-part="meta" data-slot="typography-meta">"#,
            r#"<span class="v-value" data-part="value" data-slot="typography-value">"#,
            r#"<code class="v-id" data-part="identifier" data-slot="typography-identifier">"#,
        ],
    );
}

#[test]
fn merges_caller_attributes_classes_styles_and_aria() {
    let html = render(|| {
        rsx! {
            Typography {
                class: "extra-prose",
                id: "prose-root",
                style: "gap:8px",
                "aria-label": "Type scale",
                Hero { class: "hero-extra", id: "hero-main", "Hello" }
                Meta { role: "status", "aria-live": "polite", "Saved" }
                Identifier { "data-slot": "custom-id", "id_01" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-prose extra-prose""#,
            r#"id="prose-root""#,
            r#"style="gap:8px""#,
            r#"aria-label="Type scale""#,
            r#"class="v-hero hero-extra""#,
            r#"id="hero-main""#,
            r#"role="status""#,
            r#"aria-live="polite""#,
            r#"data-slot="custom-id""#,
            r#"data-part="identifier""#,
        ],
    );
}

#[test]
fn as_override_renders_requested_elements_with_merged_attributes() {
    let html = render(|| {
        rsx! {
            Typography {
                r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                Hero {
                    r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                    "Hero as paragraph"
                }
                Display {
                    r#as: move |slot: Slot| rsx! { h2 { ..slot.attributes, {slot.children} } },
                    "Display as h2"
                }
                SectionTitle {
                    r#as: move |slot: Slot| rsx! { h3 { ..slot.attributes, {slot.children} } },
                    "Section as h3"
                }
                Title {
                    r#as: move |slot: Slot| rsx! { h4 { ..slot.attributes, {slot.children} } },
                    "Title as h4"
                }
                Lead {
                    r#as: move |slot: Slot| rsx! { div { ..slot.attributes, {slot.children} } },
                    "Lead as div"
                }
                Body {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                    "Body as span"
                }
                BodySecondary {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                    "Secondary as span"
                }
                ControlText {
                    r#as: move |slot: Slot| rsx! { label { ..slot.attributes, {slot.children} } },
                    "Control as label"
                }
                Meta {
                    r#as: move |slot: Slot| rsx! { time { ..slot.attributes, {slot.children} } },
                    "09:41"
                }
                Caps {
                    r#as: move |slot: Slot| rsx! { h4 { ..slot.attributes, {slot.children} } },
                    "Eyebrow"
                }
                Value {
                    r#as: move |slot: Slot| rsx! { data { ..slot.attributes, {slot.children} } },
                    "42"
                }
                Identifier {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                    "abc_123"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<article class="v-prose" data-part="root" data-slot="typography">"#,
            r#"<p class="v-hero" data-part="hero" data-slot="typography-hero">"#,
            r#"<h2 class="v-display" data-part="display" data-slot="typography-display">"#,
            r#"<h3 class="v-section" data-part="section" data-slot="typography-section">"#,
            r#"<h4 class="v-title" data-part="title" data-slot="typography-title">"#,
            r#"<div class="v-lead" data-part="lead" data-slot="typography-lead">"#,
            r#"<span class="v-body" data-part="body" data-slot="typography-body">"#,
            r#"<span class="v-body-2" data-part="body-secondary" data-slot="typography-body-secondary">"#,
            r#"<label class="v-control" data-part="control" data-slot="typography-control">"#,
            r#"<time class="v-meta" data-part="meta" data-slot="typography-meta">"#,
            r#"<h4 class="v-caps" data-part="caps" data-slot="typography-caps">"#,
            r#"<data class="v-value" data-part="value" data-slot="typography-value">"#,
            r#"<span class="v-id" data-part="identifier" data-slot="typography-identifier">"#,
        ],
    );
}

#[test]
fn numeric_text_exposes_alignment_and_tone_for_each_value() {
    let html = render(|| {
        rsx! {
            NumericText { "100" }
            NumericText { align: NumericAlign::Start, tone: NumericTone::Muted, "99" }
            NumericText { align: NumericAlign::Center, tone: NumericTone::Flat, "0" }
            NumericText { tone: NumericTone::Up, "+2" }
            NumericText { tone: NumericTone::Down, "-2" }
            NumericText { tone: NumericTone::Bid, "98" }
            NumericText { tone: NumericTone::Ask, "101" }
        }
    });
    let mut spans = html.split("<span ").skip(1);
    for (align, tone, value) in [
        ("end", "default", "100"),
        ("start", "muted", "99"),
        ("center", "flat", "0"),
        ("end", "up", "+2"),
        ("end", "down", "-2"),
        ("end", "bid", "98"),
        ("end", "ask", "101"),
    ] {
        assert_has(
            spans.next().unwrap(),
            &[
                r#"class="v-numeric""#,
                r#"data-part="numeric""#,
                r#"data-slot="numeric-text""#,
                &format!(r#"data-align="{align}""#),
                &format!(r#"data-tone="{tone}""#),
                &format!(">{value}</span>"),
            ],
        );
    }
    assert_lacks(&html, &["min-width"]);
}

#[test]
fn numeric_text_forwards_width_children_and_caller_overrides_to_the_requested_tag() {
    let html = render(|| {
        rsx! {
            NumericText {
                r#as: move |slot: Slot| rsx! { data { ..slot.attributes, {slot.children} } },
                min_chars: 8u8,
                class: "price",
                style: "margin:0",
                "data-align": "start",
                "aria-label": "Last price",
                "123.45"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<data "#,
            r#"class="v-numeric price""#,
            r#"data-slot="numeric-text""#,
            r#"data-align="start""#,
            r#"style="min-width:8ch;margin:0""#,
            r#"aria-label="Last price""#,
            ">123.45</data>",
        ],
    );
    assert_lacks(&html, &[r#"data-align="end""#]);
}

#[test]
fn changes_pair_signed_values_with_spoken_directions_and_decorative_icons() {
    let html = render(|| {
        rsx! {
            ChangeIndicator { direction: ChangeDirection::Up, value: "1.25%" }
            ChangeIndicator { direction: ChangeDirection::Down, value: "2%" }
            ChangeIndicator { direction: ChangeDirection::Flat, value: "0%" }
        }
    });
    let mut indicators = html.split(r#"<span class="v-change""#).skip(1);
    for (direction, label, value) in [
        ("up", "Up", "+1.25%"),
        ("down", "Down", "-2%"),
        ("flat", "Unchanged", "0%"),
    ] {
        let indicator = indicators.next().unwrap();
        assert_has(
            indicator,
            &[
                r#"data-slot="change-indicator""#,
                r#"data-part="change""#,
                &format!(r#"data-direction="{direction}""#),
                &format!(r#"class="v-change__sr">{label} </span>"#),
                &format!(r#"class="v-change__value">{value}</span>"#),
            ],
        );
        let (_, svg) = indicator.split_once("<svg").unwrap();
        let (tag, _) = svg.split_once('>').unwrap();
        assert_has(
            tag,
            &[
                r#"class="v-change__icon""#,
                r#"aria-hidden="true""#,
                r#"focusable="false""#,
            ],
        );
    }
    assert_lacks(&html, &["data-soft", "min-width"]);
}

#[test]
fn soft_change_supports_a_custom_spoken_prefix_without_sign_or_icon() {
    let html = render(|| {
        rsx! {
            ChangeIndicator {
                direction: ChangeDirection::Down,
                value: "2.50",
                show_sign: false,
                show_icon: false,
                soft: true,
                min_chars: 6u8,
                sr_prefix: "Loss",
                class: "delta",
                "data-part": "daily",
                "aria-live": "polite",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-change -soft delta""#,
            r#"data-direction="down""#,
            r#"data-soft="true""#,
            r#"data-part="daily""#,
            r#"aria-live="polite""#,
            r#"class="v-change__sr">Loss </span>"#,
            r#"class="v-change__value" style="min-width:6ch;">2.50</span>"#,
        ],
    );
    assert_lacks(&html, &["<svg", "Down", r#"data-part="change""#]);
}
