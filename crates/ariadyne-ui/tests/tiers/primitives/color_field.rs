//! Server-rendered draft, validation, and preview behavior for ColorField.

use crate::common;

use ariadyne_ui::ui::ColorField;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn controlled_draft_wins_and_form_attributes_reach_the_input() {
    let html = render(|| {
        rsx! {
            ColorField {
                label: "Brand accent",
                value: "#aBc",
                default_value: "#000000",
                id: "brand",
                name: "accent",
                form: "profile",
                readonly: true,
                aria_describedby: "help",
                class: "custom",
                style: "width:12em",
            }
        }
    });
    assert_has(
        &html,
        &[
            "<label",
            r#"data-slot="color-field""#,
            "Brand accent",
            "Use #RGB or #RRGGBB.",
            r#"data-slot="color-swatch""#,
            r#"aria-hidden="true""#,
        ],
    );
    let input = html
        .split_once("<input ")
        .unwrap()
        .1
        .split_once('>')
        .unwrap()
        .0;
    assert_has(
        input,
        &[
            r#"data-slot="input""#,
            r##"value="#aBc""##,
            r#"id="brand""#,
            r#"name="accent""#,
            r#"form="profile""#,
            "readonly",
            r#"aria-label="Brand accent""#,
            r#"aria-describedby="help""#,
            r#"class="v-input custom""#,
            "width:12em",
            r##"pattern="#[0-9a-fA-F]{3}([0-9a-fA-F]{3})?""##,
        ],
    );
    assert_lacks(&html, &["#000000", "aria-invalid"]);
}

#[test]
fn empty_draft_is_valid_only_when_optional() {
    let optional = render(|| rsx! { ColorField { label: "Optional" } });
    assert_lacks(&optional, &["aria-invalid", "color-swatch", "required"]);
    let required = render(|| {
        rsx! {
            ColorField {
                label: "Accent",
                default_value: "#f00",
                value: "",
                required: true,
            }
        }
    });
    assert_has(
        &required,
        &[
            r#"value="""#,
            "required=true",
            r#"aria-invalid="true""#,
            r#"data-state="error""#,
            r#"aria-label="Accent""#,
            r##"aria-description="Invalid color. Use #RGB or #RRGGBB.""##,
        ],
    );
    assert_lacks(&required, &["color-swatch", "#f00"]);
}

#[test]
fn incomplete_and_malformed_drafts_are_preserved_without_a_preview() {
    let html = render(|| {
        rsx! {
            for draft in ["#12", "abc", "#12345678", " #abc", "#Ｆ00", "var(--ink)"] {
                ColorField { label: "Accent", default_value: draft }
            }
        }
    });
    assert_eq!(html.matches(r#"aria-invalid="true""#).count(), 6);
    assert_has(
        &html,
        &[
            r##"value="#12""##,
            r#"value="abc""#,
            r##"value="#12345678""##,
            r#"value=" #abc""#,
            r##"value="#Ｆ00""##,
            r#"value="var(--ink)""#,
        ],
    );
    assert_lacks(&html, &["color-swatch", "maxlength"]);
}

#[test]
fn disabled_field_keeps_its_preview() {
    let html = render(|| {
        rsx! {
            ColorField { label: "Ink", default_value: "#242424", disabled: true }
        }
    });
    assert_has(
        &html,
        &[
            "disabled=true",
            r#"data-state="disabled""#,
            r#"data-slot="color-swatch""#,
        ],
    );
    assert_lacks(&html, &["aria-invalid"]);
}

#[test]
fn changing_the_default_does_not_split_the_input_from_its_preview() {
    let mut dom = VirtualDom::new(|| {
        let initial = use_signal(|| "#fff".to_string());
        provide_context(initial);
        rsx! { ColorField { label: "Brand", default_value: initial() } }
    });
    dom.rebuild_in_place();
    let mut initial = dom.in_scope(ScopeId::APP, consume_context::<Signal<String>>);
    dom.in_runtime(|| initial.set("#000".to_string()));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    assert_has(&html, &[r##"value="#fff""##, "#ffffff"]);
    assert_lacks(&html, &["#000"]);
}
