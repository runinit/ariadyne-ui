use ariadyne_ui::ui::{PatternBackground, PatternBackgroundVariant};
use dioxus::prelude::*;

const VARIANTS: &[(PatternBackgroundVariant, &str)] = &[
    (PatternBackgroundVariant::Dots, "Dots"),
    (PatternBackgroundVariant::Grid, "Grid"),
    (PatternBackgroundVariant::Contours, "Contours"),
    (PatternBackgroundVariant::Weave, "Weave"),
    (PatternBackgroundVariant::Pebbles, "Pebbles"),
    (PatternBackgroundVariant::Sunwash, "Sunwash"),
    (PatternBackgroundVariant::Folds, "Folds"),
    (PatternBackgroundVariant::Sprouts, "Sprouts"),
    (PatternBackgroundVariant::None, "None"),
];

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div {
            style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:12px;width:100%;min-width:0",
            for (variant, label) in VARIANTS.iter().copied() {
                div {
                    key: "{label}",
                    id: format!("pb-{}", variant.as_str()),
                    style: "position:relative;isolation:isolate;display:grid;place-items:center;height:96px;border-radius:16px;border:1px solid var(--v-border);background:var(--v-surface);overflow:hidden;min-width:0",
                    PatternBackground {
                        variant,
                        spacing: 20.0,
                        opacity: 0.22,
                    }
                    span {
                        style: "font-size:13px;font-weight:500;color:var(--v-text);background:var(--v-surface);padding:2px 8px;border-radius:999px",
                        "{label}"
                    }
                }
            }
        }
    }
}
