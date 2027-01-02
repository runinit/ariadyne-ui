//! Instant `⌘K` / `Ctrl+K` component search modal with keyboard navigation.

use crate::{
    examples,
    inventory::{ComponentStatus, InventoryEntry, all_entries, display_title},
    route::Route,
};
use ariadyne_ui::ui::{
    Command, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList, CommandShortcut,
    Dialog, DialogContent, DialogDescription, DialogTitle, Kbd,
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

/// Explicit synonym and hook aliases mapping search phrases to catalog slugs.
const SEARCH_ALIASES: &[(&str, &str)] = &[
    ("DirectionProvider", "direction"),
    ("Direction Provider", "direction"),
    ("rtl", "direction"),
    ("TextareaComposer", "textarea"),
    ("Input Prompt", "textarea"),
    ("prompt", "textarea"),
    ("use_scroll_lock", "dialog"),
    ("Lock Body Scroll", "dialog"),
    ("scroll lock", "dialog"),
    ("CopyButton", "code-block"),
    ("Copy Clipboard", "code-block"),
    ("use_clipboard", "code-block"),
    ("RadioGroup", "radio-group"),
    ("Radio Button", "radio-group"),
    ("radio buttons", "radio-group"),
    ("Combobox", "combobox"),
    ("autocomplete", "combobox"),
    ("Stack", "layout"),
    ("Inline", "layout"),
    ("Grid", "layout"),
    ("Container", "layout"),
    ("layout primitives", "layout"),
    ("use_media_query", "tabs"),
    ("media query", "tabs"),
    ("breakpoint", "tabs"),
    ("Toolbar", "toolbar"),
    ("ToolbarToggle", "toolbar"),
    ("BottomNav", "bottom-nav"),
    ("bottom navigation", "bottom-nav"),
    ("HoldButton", "hold-button"),
    ("press and hold", "hold-button"),
    ("EditableDataGrid", "editable-grid"),
    ("data grid", "editable-grid"),
    ("spreadsheet", "editable-grid"),
    ("cell editing", "editable-grid"),
    ("WorkflowEditor", "workflow-editor"),
    ("workflow editor", "workflow-editor"),
    ("graph builder", "workflow-editor"),
    ("node editor", "workflow-editor"),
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
            .filter_map(|slug| {
                all_entries()
                    .iter()
                    .copied()
                    .find(|entry| entry.name == *slug)
            })
            .map(|entry| SearchResult {
                entry,
                title: display_title(entry.name),
                subtitle: description_for(entry),
            })
            .collect();
    }

    let mut ranked: Vec<(u8, u8, SearchResult)> = Vec::new();
    for &entry in all_entries() {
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
        let mut exact_alias = false;
        let mut partial_alias = false;
        for &(alias, slug) in SEARCH_ALIASES {
            if slug != entry.name {
                continue;
            }
            let norm_alias = normalize(alias);
            if norm_alias == wanted {
                exact_alias = true;
                break;
            }
            if norm_alias.starts_with(&wanted) || norm_alias.contains(&wanted) {
                partial_alias = true;
            }
        }

        let tier = if norm_slug == wanted || norm_title == wanted {
            0
        } else if exact_alias || norm_slug.starts_with(&wanted) || norm_title.starts_with(&wanted) {
            1
        } else if partial_alias || norm_slug.contains(&wanted) || norm_title.contains(&wanted) {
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
        format!(
            "{} · {}",
            entry.category,
            crate::inventory::phase_label(entry)
        )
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
    let mut search = use_docs_search();
    let mut query = use_signal(String::new);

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
                    }
                },
            );
            let _ = target
                .add_event_listener_with_callback("keydown", closure.as_ref().unchecked_ref());
            Some(Rc::new(KeyShortcutGuard { target, closure }))
        });
    }

    let results = search_catalog(&query());
    rsx! {
        Dialog {
            open: search.open,
            on_open_change: move |v| search.open.set(v),
            DialogContent { show_close_button: true, class: "docs-search-dialog",
                DialogTitle { "Explore Ariadyne UI" }
                DialogDescription { "Find a component or an exported symbol." }
                // The catalog already ranks and filters by exports and guide metadata.
                Command {
                    label: "Search components".to_string(),
                    should_filter: false,
                    r#loop: true,
                    CommandInput {
                        placeholder: "Search components…",
                        aria_label: "Search components",
                        value: query,
                        on_value_change: move |next| query.set(next),
                    }
                    CommandList { label: "Search results",
                        CommandEmpty { "No matching components." }
                        CommandGroup { heading: "Components".to_string(),
                            for hit in results {
                                CommandItem {
                                    key: "{query}:{hit.entry.name}",
                                    value: hit.entry.name.to_string(),
                                    on_select: move |name: String| {
                                        search.close_search();
                                        query.set(String::new());
                                        nav.push(Route::Component { name });
                                    },
                                    span { class: "docs-search-item-body",
                                        strong { "{hit.title}" }
                                        small { "{hit.subtitle}" }
                                    }
                                    CommandShortcut {
                                        Kbd { "↵" }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "docs-search-footer",
                    Kbd { "↑ ↓" }
                    "Navigate"
                    Kbd { "Esc" }
                    "Close"
                }
            }
        }
    }
}
