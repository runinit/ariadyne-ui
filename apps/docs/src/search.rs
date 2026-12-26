//! Instant `⌘K` / `Ctrl+K` component search modal with keyboard navigation.

use crate::{
    examples,
    inventory::{ComponentStatus, InventoryEntry, all_entries, display_title, phase_label},
    route::Route,
};
use cojeev_ui::ui::{
    AnimatedIcon, Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card,
    CardVariant, EmptyState, EmptyStateDescription, EmptyStateTitle, EmptyStateVariant, IconSize,
    InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput, ItemAdornment,
    ItemAdornmentSize, ScrollArea, ScrollAreaType, ScrollAreaVariant, Separator, Shape, ShapeName,
    icons,
};
use dioxus::prelude::*;

/// Curated starter suggestions shown when the search field is empty.
const STARTER_SLUGS: &[&str] = &[
    "button",
    "icon",
    "shape",
    "input",
    "multi-select",
    "popover",
    "carousel",
    "sidebar",
];

/// A ranked search hit returned by [`search_catalog`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SearchResult {
    pub(crate) entry: &'static InventoryEntry,
    pub(crate) title: String,
    pub(crate) subtitle: String,
}

/// Shared state controlling the global search dialog.
#[derive(Clone, Copy)]
pub(crate) struct DocsSearchContext {
    pub(crate) open: Signal<bool>,
}

impl DocsSearchContext {
    pub(crate) fn new() -> Self {
        Self {
            open: use_signal(|| false),
        }
    }

    pub(crate) fn open_search(mut self) {
        self.open.set(true);
    }

    pub(crate) fn close_search(mut self) {
        self.open.set(false);
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn toggle(mut self) {
        self.open.toggle();
    }
}

/// Accesses the shared [`DocsSearchContext`].
pub(crate) fn use_docs_search() -> DocsSearchContext {
    use_context::<DocsSearchContext>()
}

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .replace(['-', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Ranks catalog entries for `query`, placing exact slug/title matches first (mirroring upstream
/// `exactNameFirst`) and preferring live (`Done`) entries within each relevance tier.
pub(crate) fn search_catalog(query: &str) -> Vec<SearchResult> {
    let wanted = normalize(query);
    if wanted.is_empty() {
        return STARTER_SLUGS
            .iter()
            .filter_map(|slug| all_entries().iter().find(|entry| entry.name == *slug))
            .map(|entry| SearchResult {
                entry,
                title: display_title(entry.name),
                subtitle: description_for(entry),
            })
            .collect();
    }

    let mut ranked: Vec<(u8, u8, SearchResult)> = Vec::new();
    for entry in all_entries() {
        let title = display_title(entry.name);
        let norm_slug = normalize(entry.name);
        let norm_title = normalize(&title);
        let desc = description_for(entry);
        let norm_desc = normalize(&desc);
        let norm_cat = normalize(entry.category);
        let export_hit = entry
            .exports
            .iter()
            .any(|export| normalize(export).contains(&wanted));

        let tier = if norm_slug == wanted || norm_title == wanted {
            0
        } else if norm_slug.starts_with(&wanted) || norm_title.starts_with(&wanted) {
            1
        } else if norm_slug.contains(&wanted) || norm_title.contains(&wanted) {
            2
        } else if export_hit {
            3
        } else if norm_cat.contains(&wanted) || norm_desc.contains(&wanted) {
            4
        } else {
            continue;
        };

        let status_rank = if entry.status == ComponentStatus::Done {
            0
        } else {
            1
        };

        ranked.push((
            tier,
            status_rank,
            SearchResult {
                entry,
                title,
                subtitle: desc,
            },
        ));
    }

    ranked.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(a.1.cmp(&b.1))
            .then(a.2.title.cmp(&b.2.title))
    });
    ranked.into_iter().take(24).map(|(_, _, r)| r).collect()
}

fn description_for(entry: &InventoryEntry) -> String {
    if let Some(guide) = examples::guide(entry.name) {
        guide.description.to_string()
    } else {
        format!("{} · Planned for Phase {}", entry.category, entry.phase)
    }
}

#[cfg(target_arch = "wasm32")]
struct KeyShortcutGuard {
    target: web_sys::EventTarget,
    closure: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::KeyboardEvent)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for KeyShortcutGuard {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast;
        let _ = self
            .target
            .remove_event_listener_with_callback("keydown", self.closure.as_ref().unchecked_ref());
    }
}

/// Global keyboard shortcut listener (`⌘K` / `Ctrl+K`) and search dialog overlay.
#[component]
pub(crate) fn DocsSearch() -> Element {
    let search = use_docs_search();
    let mut query = use_signal(String::new);
    let mut active_index = use_signal(|| 0usize);
    let nav = navigator();

    #[cfg(target_arch = "wasm32")]
    {
        use_hook(|| {
            use std::rc::Rc;
            use wasm_bindgen::{JsCast, closure::Closure};
            let doc = web_sys::window().and_then(|w| w.document())?;
            let target: web_sys::EventTarget = doc.into();
            let closure = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
                move |event: web_sys::KeyboardEvent| {
                    if event.default_prevented() {
                        return;
                    }
                    let key = event.key().to_lowercase();
                    if (event.meta_key() || event.ctrl_key()) && key == "k" {
                        event.prevent_default();
                        search.toggle();
                    } else if key == "escape" && *search.open.peek() {
                        event.prevent_default();
                        search.close_search();
                    }
                },
            );
            let _ = target
                .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
            Some(Rc::new(KeyShortcutGuard { target, closure }))
        });
    }

    if !(search.open)() {
        return rsx! {};
    }

    let results = search_catalog(&query());
    let result_count = results.len();
    let clamped_active = if result_count == 0 {
        0
    } else {
        active_index().min(result_count - 1)
    };
    let active_slug = results
        .get(clamped_active)
        .map(|r| r.entry.name.to_string());

    let focus_main = move || {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            if let Some(el) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("docs-main"))
                && let Ok(html) = el.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = html.focus();
            }
        }
    };

    rsx! {
        div {
            class: "docs-search-backdrop",
            onclick: move |_| search.close_search(),
            div {
                style: "width:min(640px,100%)",
                onclick: move |event: MouseEvent| event.stop_propagation(),
                onkeydown: move |event: KeyboardEvent| match event.key() {
                    Key::Escape => {
                        event.prevent_default();
                        search.close_search();
                    }
                    Key::ArrowDown => {
                        if result_count > 0 {
                            event.prevent_default();
                            active_index.set((clamped_active + 1) % result_count);
                        }
                    }
                    Key::ArrowUp => {
                        if result_count > 0 {
                            event.prevent_default();
                            active_index.set((clamped_active + result_count - 1) % result_count);
                        }
                    }
                    Key::Enter => {
                        if let Some(slug) = active_slug.clone() {
                            event.prevent_default();
                            search.close_search();
                            query.set(String::new());
                            active_index.set(0);
                            nav.push(Route::Component { name: slug });
                            focus_main();
                        }
                    }
                    _ => {}
                },
                Card {
                    variant: CardVariant::Panel,
                    class: "docs-search-dialog",
                    role: "dialog",
                    aria_modal: "true",
                    aria_label: "Explore Cojeev UI",
                    Shape { name: ShapeName::Star4, class: "docs-search-star" }
                div { class: "docs-search-heading",
                    div {
                        h2 { "Explore Cojeev UI" }
                        p { "Find a live component, an upcoming phase item, or an exported symbol." }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        aria_label: "Close search",
                        onclick: move |_| search.close_search(),
                        AnimatedIcon { icon: icons::X, size: IconSize::Sm }
                    }
                }
                div {
                    onmounted: move |_ev: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            let _ = _ev;
                            use wasm_bindgen::JsCast;
                            if let Some(el) = web_sys::window()
                                .and_then(|w| w.document())
                                .and_then(|d| d.query_selector(".docs-search-dialog input").ok().flatten())
                                && let Ok(html) = el.dyn_into::<web_sys::HtmlElement>()
                            {
                                let _ = html.focus();
                            }
                        }
                    },
                    InputGroup {
                        InputGroupAddon {
                            AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                        }
                        InputGroupInput {
                            aria_label: "Search components",
                            placeholder: "Try \"button\", \"popover\", or \"multi-select\"…",
                            value: query(),
                            oninput: move |event: FormEvent| {
                                query.set(event.value());
                                active_index.set(0);
                            },
                        }
                        if !query().is_empty() {
                            InputGroupAddon {
                                InputGroupButton {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    aria_label: "Clear search",
                                    onclick: move |_| {
                                        query.set(String::new());
                                        active_index.set(0);
                                    },
                                    AnimatedIcon { icon: icons::X, size: IconSize::Sm }
                                }
                            }
                        }
                    }
                }
                ScrollArea {
                    class: "docs-search-scroll",
                    r#type: ScrollAreaType::Auto,
                    variant: ScrollAreaVariant::Plain,
                    div { class: "docs-search-results", role: "listbox", aria_label: "Search results",
                        if results.is_empty() {
                            EmptyState {
                                variant: EmptyStateVariant::Filtered,
                                role: "status",
                                EmptyStateTitle { "No matches yet" }
                                EmptyStateDescription {
                                    "Try a component slug like “input-otp” or a category like “Forms”."
                                }
                            }
                        } else {
                            for (idx, item) in results.into_iter().enumerate() {
                                button {
                                    key: "{item.entry.name}",
                                    r#type: "button",
                                    role: "option",
                                    class: "docs-search-item",
                                    "data-active": idx == clamped_active,
                                    aria_selected: if idx == clamped_active { "true" } else { "false" },
                                    onmouseenter: move |_| active_index.set(idx),
                                    onclick: move |_| {
                                        let slug = item.entry.name.to_string();
                                        search.close_search();
                                        query.set(String::new());
                                        active_index.set(0);
                                        nav.push(Route::Component { name: slug });
                                        focus_main();
                                    },
                                    ItemAdornment {
                                        identity: item.entry.name,
                                        size: ItemAdornmentSize::Sm,
                                    }
                                    span { class: "docs-search-item-body",
                                        strong { "{item.title}" }
                                        small { "{item.subtitle}" }
                                    }
                                    if item.entry.status == ComponentStatus::Done {
                                        Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Live" }
                                    } else {
                                        Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{phase_label(item.entry.phase)}" }
                                    }
                                }
                            }
                        }
                    }
                }
                Separator { decorative: true }
                div { class: "docs-search-footer",
                    span {
                        kbd { "↑" }
                        kbd { "↓" }
                        " move · "
                        kbd { "↵" }
                        " open · "
                        kbd { "esc" }
                        " close"
                    }
                    span { "Client-side index · 172 entries" }
                }
                }
            }
        }
    }
}
