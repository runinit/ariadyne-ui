//! Server-rendered markup of `Typography` and all 12 type-role components.

mod common;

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
