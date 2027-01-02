//! Base-path-aware routes and slot-safe navigation helpers for Dioxus 0.7.10.

use crate::{
    pages::{
        catalog::Catalog, component::Component, getting_started::GettingStarted, hooks::Hooks,
        landing::Landing, not_found::NotFound, theme_studio::ThemeStudio,
    },
    recipes::Recipes,
    search::DocsSearch,
    shell::DocsLayout,
    workflow_editor::WorkflowEditor,
    workflows::Workflows,
};
use ariadyne_ui::Slot;
use dioxus::prelude::*;

/// Top-level layout nested inside [`Router`] so [`DocsSearch`] has router/navigator context.
#[component]
pub(crate) fn RootLayout() -> Element {
    let route = use_route::<Route>();
    #[cfg(target_arch = "wasm32")]
    {
        let mut last_route = use_hook(|| CopyValue::new(route.clone()));
        use_effect(use_reactive((&route,), move |(next,)| {
            if *last_route.peek() != next {
                last_route.set(next);
                if let Some(window) = web_sys::window() {
                    window.scroll_to_with_x_and_y(0.0, 0.0);
                }
            }
        }));
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = route;
    rsx! {
        Outlet::<Route> {}
        DocsSearch {}
    }
}

/// Every route served by the static docs SPA.
#[derive(Routable, Clone, PartialEq, Debug)]
pub(crate) enum Route {
    /// Root layout mounting global search inside the router context.
    #[layout(RootLayout)]
    /// Landing page with live component count and featured showcase.
    #[route("/")]
    Landing {},

    /// Documentation shell hosting guides, workspaces, studios, catalog, and component pages.
    #[layout(DocsLayout)]
    /// Rust & Dioxus setup guide.
    #[route("/getting-started")]
    #[redirect("/getting-started/", || Route::GettingStarted {})]
    GettingStarted {},

    /// Four end-to-end reference workflows under a shared live presentation bar.
    #[route("/workflows")]
    #[redirect("/workflows/", || Route::Workflows {})]
    Workflows {},

    /// Local data-only visual workflow editor prototype.
    #[route("/workflow-editor")]
    #[redirect("/workflow-editor/", || Route::WorkflowEditor {})]
    WorkflowEditor {},

    /// Curated docs-only responsive block recipes built with layout primitives.
    #[route("/recipes")]
    #[redirect("/recipes/", || Route::Recipes {})]
    Recipes {},

    /// Task-oriented index and interactive demos for public hooks.
    #[route("/hooks")]
    #[redirect("/hooks/", || Route::Hooks {})]
    Hooks {},

    /// Interactive visual theme studio with contrast diagnostics and portable JSON export/import.
    #[route("/theme-studio")]
    #[redirect("/theme-studio/", || Route::ThemeStudio {})]
    ThemeStudio {},

    #[route("/docs")]
    #[redirect("/docs/", || Route::Catalog {})]
    Catalog {},

    #[route("/docs/:name")]
    #[redirect("/docs/:name/", |name: String| Route::Component { name })]
    Component { name: String },
    #[end_layout]

    /// Fallback for unmatched paths.
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

/// Computes a base-path-aware `href` string for `route`.
pub(crate) fn route_href(route: &Route) -> String {
    let prefix = router().prefix().unwrap_or_default();
    let trimmed_prefix = prefix.trim_end_matches('/');
    let path = route.to_string();
    if trimmed_prefix.is_empty() {
        path
    } else {
        format!("{trimmed_prefix}{path}")
    }
}

/// Renders an anchor suitable for a `ariadyne-ui` `r#as` slot without shadowing `onmounted`.
///
/// Using `dioxus::router::Link` inside `r#as` would put `Link`'s own `onmounted` ahead of
/// `..slot.attributes`, swallowing `use_morph`/`use_flow_press` initialization.
pub(crate) fn route_slot(to: Route, slot: Slot, on_navigate: Option<Callback<()>>) -> Element {
    let nav = navigator();
    let href = route_href(&to);
    rsx! {
        a {
            href: "{href}",
            onclick: move |event: MouseEvent| {
                if !event.modifiers().is_empty() {
                    return;
                }
                if event.trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary) {
                    return;
                }
                event.prevent_default();
                if let Some(cb) = on_navigate {
                    cb.call(());
                }
                nav.push(to.clone());
            },
            ..slot.attributes,
            {slot.children}
        }
    }
}
