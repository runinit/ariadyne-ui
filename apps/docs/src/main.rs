//! Main entry point for the pure Rust/Dioxus Cojeev UI documentation site.

mod brand;
mod code_panel;
mod examples;
mod inventory;
mod motion_panel;
mod pages;
mod preview;
mod route;
mod search;
mod shell;
mod theme;

#[cfg(test)]
mod tests;

use cojeev_ui::{
    CojeevStyles,
    ui::{PageScrollBar, ScrollbarProvider},
};
use dioxus::prelude::*;
use motion_panel::MotionSettingsContext;
use route::Route;
use search::{DocsSearch, DocsSearchContext};
use theme::DocsThemeContext;

const DOCS_CSS: Asset = asset!(
    "/assets/docs.css",
    AssetOptions::css().with_static_head(true)
);

fn main() {
    // Apply saved or system color scheme before first render to prevent a flash.
    let _ = theme::init_theme_before_render();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let initial_mode = use_hook(theme::read_initial_mode);
    let theme_mode = use_signal(|| initial_mode);
    use_context_provider(|| DocsThemeContext { mode: theme_mode });
    use_context_provider(DocsSearchContext::new);
    use_context_provider(MotionSettingsContext::new);

    rsx! {
        CojeevStyles {}
        document::Stylesheet { href: DOCS_CSS }
        ScrollbarProvider { scrollbar_size: 4.0,
            Router::<Route> {}
            DocsSearch {}
            PageScrollBar {}
        }
    }
}
