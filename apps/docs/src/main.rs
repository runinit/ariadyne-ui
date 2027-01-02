//! Main entry point for the pure Rust/Dioxus Ariadyne UI documentation site.

mod brand;
mod code_panel;
mod examples;
mod inventory;
mod motion_panel;
mod pages;
mod preview;
mod recipes;
mod route;
mod search;
mod shell;
mod theme;
mod workflow_editor;
mod workflows;

#[cfg(test)]
mod tests;

use ariadyne_ui::{
    AriadyneStyles,
    ui::{PageScrollBar, ScrollbarProvider},
};
use dioxus::prelude::*;
use route::Route;
use search::DocsSearchContext;
use theme::DocsThemeContext;

#[used]
static DOCS_CSS: Asset = asset!(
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
    let search = DocsSearchContext::new();
    use_context_provider(|| DocsThemeContext { mode: theme_mode });
    use_context_provider(|| search);

    rsx! {
        AriadyneStyles {}
        ariadyne_ui::ui::AppearanceProvider {
            ariadyne_ui::ui::TooltipProvider {
                ScrollbarProvider { scrollbar_size: 4.0,
                    Router::<Route> {}
                    PageScrollBar {}
                }
            }
        }
    }
}
