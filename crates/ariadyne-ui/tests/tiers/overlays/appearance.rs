//! Server-rendered markup contract for Appearance components.

use crate::common;

use ariadyne_ui::ui::{AppearanceControls, AppearanceMenu, AppearanceProvider, ThemePreferences};
use dioxus::prelude::*;

#[test]
fn appearance_controls_render_default_markup_and_forward_attributes() {
    let html = common::render(|| {
        rsx! {
            AppearanceProvider {
                AppearanceControls {
                    id: "prefs",
                    class: "extra",
                    "data-custom": "yes",
                }
            }
        }
    });
    common::assert_has(
        &html,
        &[
            r#"data-slot="appearance-controls""#,
            r#"class="v-appearance extra""#,
            r#"id="prefs""#,
            r#"data-custom="yes""#,
            "Make it comfortable.",
            "Colour palette",
            "Paper",
            "Warm paper, crisp ink",
            "Contrast",
            "60%",
            "Comfortable",
            "Strong",
            "Selected item",
            "Reset appearance",
            r#"class="v-appearance__swatches""#,
            r#"aria-hidden="true""#,
        ],
    );
}

#[test]
fn appearance_controls_respect_controlled_value() {
    let html = common::render(|| {
        let settings = ThemePreferences::for_theme("tide", 85.0);
        rsx! {
            AppearanceControls { value: Some(settings) }
        }
    });
    common::assert_has(&html, &["Tide", "Clear blue, sea glass", "85%"]);
}

#[test]
fn appearance_controls_display_rose_pine_with_attribution() {
    let html = common::render(|| {
        let settings = ThemePreferences::for_theme("rose-pine", 60.0);
        rsx! {
            AppearanceControls { value: Some(settings) }
        }
    });
    common::assert_has(&html, &["Rosé Pine", "MIT License"]);
}

#[test]
fn appearance_menu_renders_default_compact_and_responsive_triggers() {
    let html = common::render(|| {
        rsx! {
            AppearanceMenu { class: "custom-menu" }
        }
    });
    common::assert_has(
        &html,
        &[
            "v-appearance-trigger",
            "custom-menu",
            r#"aria-label="Colours and contrast""#,
            r#"title="Colour and contrast""#,
            r#"data-compact="false""#,
            r#"data-responsive="false""#,
            r#"data-slot="appearance-palette-icon""#,
            r#"aria-hidden="true""#,
            r#"focusable="false""#,
            "Colours",
        ],
    );

    let compact = common::render(|| {
        rsx! {
            AppearanceMenu { compact: true, responsive: true }
        }
    });
    common::assert_has(
        &compact,
        &[
            r#"data-compact="true""#,
            r#"data-responsive="true""#,
            r#"data-slot="appearance-palette-icon""#,
        ],
    );
    common::assert_lacks(&compact, &["v-appearance-trigger__label"]);
}

#[test]
fn appearance_controls_split_contrast_output_and_key_swatches() {
    let html = common::render(|| {
        rsx! {
            AppearanceControls {
                value: Some(ThemePreferences::for_theme("tide", 70.0)),
            }
        }
    });
    common::assert_has(&html, &["70", "%", "mask:var(--m)"]);
}
