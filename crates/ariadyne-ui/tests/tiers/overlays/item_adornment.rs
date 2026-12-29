//! Server-rendered markup of `ItemAdornment` and `adorn_item`.

use crate::common;

use ariadyne_ui::ui::{
    AnimatedIcon, Disk, Icon, IconMotion, ItemAdornment, ItemAdornmentConfig, ItemAdornmentSize,
    ItemAdornmentValue, SignatureShape, adorn_item, icons, resolve_item_adornment,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn none_and_hidden_layers_render_nothing() {
    fn none() -> Element {
        rsx! {
            ItemAdornment { identity: "document", value: ItemAdornmentValue::None }
        }
    }
    fn both_hidden() -> Element {
        rsx! {
            ItemAdornment {
                identity: "document",
                value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                    show_icon: Some(false),
                    show_background: Some(false),
                    ..Default::default()
                }),
            }
        }
    }
    assert_eq!(render(none), "");
    assert_eq!(render(both_hidden), "");
}

#[test]
fn automatic_explicit_and_custom_have_distinct_markup_contracts() {
    fn auto() -> Element {
        rsx! {
            ItemAdornment { identity: "document" }
        }
    }
    fn explicit() -> Element {
        rsx! {
            ItemAdornment {
                identity: "document",
                value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                    shape: Some(SignatureShape::CloverSoft),
                    color: Some("blue".into()),
                    icon: Some(icons::SAVE),
                    effect: Some(IconMotion::Pulse),
                    ..Default::default()
                }),
                size: ItemAdornmentSize::Lg,
            }
        }
    }
    fn custom() -> Element {
        rsx! {
            ItemAdornment {
                identity: "document",
                value: ItemAdornmentValue::Custom(rsx! { Icon { icon: icons::GITHUB } }),
            }
        }
    }

    let auto_html = render(auto);
    let resolved = resolve_item_adornment("document");
    assert_has(
        &auto_html,
        &[
            r#"class="v-item-adornment""#,
            r#"data-slot="item-adornment""#,
            &format!(r#"data-shape="{}""#, resolved.shape.name()),
            &format!(r#"data-color="{}""#, resolved.color.name()),
            r#"data-size="default""#,
            r#"data-background="true""#,
            r#"data-icon="true""#,
            r#"aria-hidden="true""#,
            r#"data-slot="shape-morph""#,
            r#"data-slot="icon""#,
        ],
    );

    let explicit_html = render(explicit);
    assert_has(
        &explicit_html,
        &[
            r#"data-shape="clover-soft""#,
            r#"data-color="blue""#,
            r#"data-size="lg""#,
            r#"data-icon-name="save""#,
            r#"data-preset="pulse""#,
            "--adornment-color:var(--v-blue)",
            "--adornment-foreground:var(--v-on-accent)",
        ],
    );

    let custom_html = render(custom);
    assert_has(
        &custom_html,
        &[
            r#"data-slot="item-adornment""#,
            r#"data-custom="""#,
            r#"aria-hidden="true""#,
            r#"data-size="default""#,
            r#"data-icon-name="github""#,
        ],
    );
    assert_eq!(custom_html.matches(r#"data-slot="icon""#).count(), 1);
    assert_lacks(&custom_html, &[r#"data-slot="shape-morph""#]);
}

#[test]
fn layer_toggles_and_custom_colors_omit_inactive_attributes() {
    fn background_only() -> Element {
        rsx! {
            ItemAdornment {
                identity: "Save document",
                size: ItemAdornmentSize::Sm,
                value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                    color: Some("#3b3556".into()),
                    foreground: Some("#ffffff".into()),
                    show_icon: Some(false),
                    ..Default::default()
                }),
            }
        }
    }
    fn icon_only() -> Element {
        rsx! {
            ItemAdornment {
                identity: "Save document",
                value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                    show_background: Some(false),
                    icon_node: Some(rsx! { AnimatedIcon { icon: icons::STAR } }),
                    ..Default::default()
                }),
            }
        }
    }

    let bg_html = render(background_only);
    assert_has(
        &bg_html,
        &[
            r#"data-size="sm""#,
            r##"data-color="#3b3556""##,
            r#"data-background="true""#,
            "--adornment-color:#3b3556",
            "--adornment-foreground:#ffffff",
            r#"data-slot="shape-morph""#,
        ],
    );
    assert_lacks(&bg_html, &["data-icon=", r#"data-slot="icon""#]);

    let icon_html = render(icon_only);
    assert_has(
        &icon_html,
        &[
            r#"data-icon="true""#,
            "--adornment-foreground:currentColor",
            r#"data-icon-name="star""#,
        ],
    );
    assert_lacks(
        &icon_html,
        &["data-background=", r#"data-slot="shape-morph""#],
    );
}

#[test]
fn adorn_item_preserves_legacy_visual_child_and_supports_overrides() {
    fn legacy() -> Element {
        let children = rsx! {
            Disk { Icon { icon: icons::GITHUB } }
            "GitHub"
        };
        rsx! { div { {adorn_item(children, None, "github", true, None)} } }
    }
    fn automatic() -> Element {
        let children = rsx! { "Save document" };
        let trailing = rsx! { span { class: "trail", "⌘S" } };
        rsx! { div { {adorn_item(children, None, "Save document", false, Some(trailing))} } }
    }
    fn explicit_override() -> Element {
        let children = rsx! {
            Disk { Icon { icon: icons::GITHUB } }
            "GitHub"
        };
        let value = Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
            icon: Some(icons::SAVE),
            ..Default::default()
        }));
        rsx! { div { {adorn_item(children, value, "github", true, None)} } }
    }

    let legacy_html = render(legacy);
    assert_eq!(legacy_html.matches(r#"data-slot="icon""#).count(), 1);
    assert_lacks(&legacy_html, &[r#"data-slot="item-adornment""#]);

    let auto_html = render(automatic);
    assert_has(
        &auto_html,
        &[
            r#"data-slot="item-adornment""#,
            "Save document",
            r#"class="trail""#,
            "⌘S",
        ],
    );

    let override_html = render(explicit_override);
    assert_has(
        &override_html,
        &[r#"data-slot="item-adornment""#, r#"data-icon-name="save""#],
    );
}

#[test]
fn caller_attributes_and_styles_merge_cleanly() {
    fn merged() -> Element {
        rsx! {
            ItemAdornment {
                id: "custom-id",
                class: "extra",
                style: "opacity:0.8",
                "data-extra": "yes",
                identity: "Save document",
            }
        }
    }

    let html = render(merged);
    assert_has(
        &html,
        &[
            r#"id="custom-id""#,
            r#"class="v-item-adornment extra""#,
            r#"data-extra="yes""#,
            "--adornment-color:",
            "opacity:0.8",
        ],
    );
}
