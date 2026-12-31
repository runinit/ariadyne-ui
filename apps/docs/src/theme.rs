//! Theme state, localStorage persistence, and organic View Transition reveal integration.

use ariadyne_ui::{
    motion::theme_transition::{ThemeChangeDetails, ThemeMode, ThemeRevealOptions, apply_theme},
    ui::ThemeToggle,
};
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
const THEME_KEY: &str = "cojeev-docs-theme";

/// Shared theme state provided at the root of the docs app.
#[derive(Clone, Copy)]
pub(crate) struct DocsThemeContext {
    pub(crate) mode: Signal<ThemeMode>,
}

impl DocsThemeContext {
    /// Applies a new theme mode, persists it to `localStorage`, and triggers the organic reveal.
    pub(crate) fn set_mode(mut self, next: ThemeMode, details: Option<ThemeChangeDetails>) {
        self.mode.set(next);
        persist_mode(next);
        let options = ThemeRevealOptions {
            origin: details.map(|d| d.origin),
        };
        apply_theme(next, false, None, options);
    }
}

/// Reads the initial theme mode from `localStorage` or `prefers-color-scheme`.
pub(crate) fn read_initial_mode() -> ThemeMode {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage()
                && let Ok(Some(stored)) = storage.get_item(THEME_KEY)
            {
                if stored == "dark" {
                    return ThemeMode::Dark;
                }
                if stored == "light" {
                    return ThemeMode::Light;
                }
            }
            if let Ok(Some(media)) = window.match_media("(prefers-color-scheme: dark)")
                && media.matches()
            {
                return ThemeMode::Dark;
            }
        }
    }
    ThemeMode::Light
}

/// Sets `data-mode` on `<html>` before Dioxus mounts so there is no light-to-dark flash.
pub(crate) fn init_theme_before_render() -> ThemeMode {
    let mode = read_initial_mode();
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(doc) = web_sys::window().and_then(|w| w.document())
            && let Some(root) = doc.document_element()
        {
            let _ = root.set_attribute("lang", "en");
            let _ = root.set_attribute("data-mode", mode.as_str());
        }
    }
    mode
}

fn persist_mode(_mode: ThemeMode) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
        {
            let _ = storage.set_item(THEME_KEY, _mode.as_str());
        }
    }
}

/// Accesses the shared [`DocsThemeContext`].
pub(crate) fn use_docs_theme() -> DocsThemeContext {
    use_context::<DocsThemeContext>()
}

/// Thin wrapper around [`ThemeToggle`] wired to [`DocsThemeContext`].
#[component]
pub(crate) fn ThemeControl(
    /// Show the text label beside the morphing icon.
    #[props(default = true)]
    show_label: bool,
    /// Optional fixed label (e.g. `"Theme"`) instead of `"Light"` / `"Dark"`.
    #[props(default, into)]
    label: Option<String>,
    /// Collapse label on narrow screens.
    #[props(default)]
    responsive: bool,
) -> Element {
    let theme = use_docs_theme();
    let current = theme.mode;
    rsx! {
        ThemeToggle {
            mode: current(),
            show_label,
            label: label.map(|text| rsx! { "{text}" }),
            responsive,
            on_mode_change: move |(next, details): (ThemeMode, Option<ThemeChangeDetails>)| {
                theme.set_mode(next, details);
            },
        }
    }
}
