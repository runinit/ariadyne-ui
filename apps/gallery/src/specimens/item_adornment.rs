use ariadyne_ui::ui::{icons, *};
use dioxus::prelude::*;

const IDENTITIES: &[&str] = &[
    "Create project",
    "Save document",
    "Share link",
    "Open settings",
    "Visit GitHub",
];

#[component]
pub fn Specimen() -> Element {
    let row = "display:flex;flex-wrap:wrap;gap:14px;align-items:center;margin-bottom:18px";
    let tile = "display:flex;flex-direction:column;align-items:center;gap:6px;width:82px;text-align:center";
    let label = "font-size:11px;line-height:1.25;color:var(--v-text-3)";
    let empty_box = "display:inline-grid;place-items:center;width:30px;height:30px;border:1px dashed var(--v-border);border-radius:8px";

    rsx! {
        div { style: row,
            for identity in IDENTITIES.iter().copied() {
                span { key: "{identity}", style: tile,
                    ItemAdornment { identity }
                    span { style: label, "{identity}" }
                }
            }
        }
        div { style: row,
            span { style: tile,
                ItemAdornment { identity: "Save document", size: ItemAdornmentSize::Sm }
                span { style: label, "sm" }
            }
            span { style: tile,
                ItemAdornment { identity: "Save document" }
                span { style: label, "default" }
            }
            span { style: tile,
                ItemAdornment { identity: "Save document", size: ItemAdornmentSize::Lg }
                span { style: label, "lg" }
            }
            span { style: tile,
                ItemAdornment {
                    identity: "explicit",
                    value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                        shape: Some(SignatureShape::CloverSoft),
                        color: Some("blue".into()),
                        icon: Some(icons::SAVE),
                        ..Default::default()
                    }),
                }
                span { style: label, "clover blue" }
            }
            span { style: tile,
                ItemAdornment {
                    identity: "custom-color",
                    value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                        shape: Some(SignatureShape::Cloud3),
                        color: Some("#3b3556".into()),
                        foreground: Some("#ffffff".into()),
                        icon: Some(icons::ZAP),
                        ..Default::default()
                    }),
                }
                span { style: label, "custom color" }
            }
        }
        div { style: row,
            span { style: tile,
                ItemAdornment {
                    identity: "Share link",
                    value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                        shape: Some(SignatureShape::Daisy12),
                        color: Some("pink".into()),
                        icon: Some(icons::SPARKLES),
                        ..Default::default()
                    }),
                }
                span { style: label, "both" }
            }
            span { style: tile,
                ItemAdornment {
                    identity: "Share link",
                    value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                        shape: Some(SignatureShape::Cushion),
                        color: Some("olive".into()),
                        show_icon: Some(false),
                        ..Default::default()
                    }),
                }
                span { style: label, "shape only" }
            }
            span { style: tile,
                ItemAdornment {
                    identity: "Share link",
                    value: ItemAdornmentValue::Config(ItemAdornmentConfig {
                        icon: Some(icons::LEAF),
                        show_background: Some(false),
                        ..Default::default()
                    }),
                }
                span { style: label, "icon only" }
            }
            span { style: tile, "data-disabled": "true",
                ItemAdornment { identity: "Open settings" }
                span { style: label, "disabled" }
            }
            span { style: tile,
                ItemAdornment {
                    identity: "custom",
                    value: ItemAdornmentValue::Custom(rsx! { Icon { icon: icons::GITHUB } }),
                }
                span { style: label, "custom" }
            }
            span { style: tile,
                span { style: empty_box,
                    ItemAdornment { identity: "none", value: ItemAdornmentValue::None }
                }
                span { style: label, "none" }
            }
        }
    }
}
