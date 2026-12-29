//! Server-rendered markup of `ThemeToggle`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn theme_toggle_renders_light_switch_contract_and_morph_metadata() {
    let html = render(|| {
        rsx! {
            ThemeToggle {
                mode: ThemeMode::Light,
                on_mode_change: move |_| {},
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-btn -ghost -sm v-theme-toggle""#,
            r#"data-slot="theme-toggle""#,
            r#"data-part="root""#,
            r#"data-label="visible""#,
            r#"data-responsive="false""#,
            r#"data-morph="both""#,
            r#"data-tier="pill""#,
            r#"data-lobes="3""#,
            r#"data-depth=".008""#,
            r#"data-asym=".05""#,
            r#"role="switch""#,
            r#"aria-checked="false""#,
            r#"aria-label="Dark appearance""#,
            r#"title="Switch to dark theme""#,
            r#"data-slot="theme-toggle-icon""#,
            r#"aria-hidden="true""#,
            r#"focusable="false""#,
            r#"class="v-theme-toggle__label""#,
            ">Light<",
        ],
    );
}

#[test]
fn theme_toggle_dark_icon_only_responsive_custom_label_and_overrides() {
    let html = render(|| {
        rsx! {
            ThemeToggle {
                id: "custom-toggle",
                class: "my-toggle",
                style: "margin-left:8px",
                mode: ThemeMode::Dark,
                on_mode_change: move |_| {},
                show_label: false,
                responsive: true,
                disabled: true,
                "aria-label": "Appearance",
            }
            ThemeToggle {
                mode: ThemeMode::Dark,
                on_mode_change: move |_| {},
                label: rsx! { "Night" },
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="custom-toggle""#,
            r#"class="v-btn -ghost -sm v-theme-toggle my-toggle""#,
            "margin-left:8px",
            r#"aria-checked="true""#,
            r#"aria-label="Appearance""#,
            r#"title="Switch to light theme""#,
            r#"data-label="hidden""#,
            r#"data-responsive="true""#,
            r#"data-state="disabled""#,
            ">Night<",
        ],
    );
    assert_eq!(
        html.matches(r#"class="v-theme-toggle__label""#).count(),
        1,
        "hidden label must omit label span"
    );
}
