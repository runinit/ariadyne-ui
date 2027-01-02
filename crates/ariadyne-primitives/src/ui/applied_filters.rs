//! Named criteria that the caller can remove independently of list selection.

use super::{AnimatedIcon, Button, ButtonShape, ButtonSize, ButtonVariant, IconSize, icons};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{
        BROWSER, capture_active_element, focusable_descendants, use_choreography,
        use_live_behaviour,
    },
};
use dioxus::prelude::*;
use std::collections::HashSet;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// A single active constraint. The ID identifies the criterion even when its label changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedFilter {
    /// Stable application key.
    pub id: String,
    /// Visible criterion, including its value.
    pub label: String,
    /// A locked criterion cannot be removed.
    pub disabled: bool,
}

impl AppliedFilter {
    /// Creates a removable criterion.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
        }
    }
}

/// Displays the active filters of a short collection as named removal buttons.
///
/// The caller owns the list. Nothing disappears until the caller removes it.
/// Delete and Backspace also request removal. Focus follows the next enabled
/// filter, then the previous one, then the caller's search field or trigger.
#[component]
pub fn AppliedFilters(
    /// Accessible name of the filter list.
    #[props(into)]
    label: String,
    /// Display order. The first occurrence of each nonblank key wins.
    items: ReadSignal<Vec<AppliedFilter>>,
    /// Permanent focus target when the last removable filter goes away.
    #[props(into)]
    return_focus_id: String,
    /// Receives the stable key of one removable criterion.
    on_remove: Callback<String>,
    /// Offers “Clear all” for two or more removable filters. Keep locked items.
    on_clear: Option<Callback<()>>,
    /// Prevents all requests without changing the list.
    #[props(default)]
    disabled: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = ul)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let filters = use_memo(move || {
        let mut seen = HashSet::new();
        let items = items.read();
        items
            .iter()
            .filter(|f| !f.id.trim().is_empty() && seen.insert(&f.id))
            .cloned()
            .collect::<Vec<_>>()
    });
    let pending = use_hook(|| CopyValue::new(None::<(HtmlElement, usize)>));
    let mount = use_live_behaviour(move |list| {
        // Retry only after the owner publishes a changed list.
        let _ = filters.read();
        let mut pending = pending;
        let (old, index) = pending.write().take()?;
        let document = list.owner_document()?;
        let active = document.active_element()?;
        // A caller may change the label while waiting for confirmation.
        if old.is_same_node(Some(&active)) {
            pending.set(Some((old, index)));
            return None;
        }
        if old.is_connected() || active.tag_name() != "BODY" {
            return None;
        }
        let mut buttons = focusable_descendants(list);
        buttons.retain(|el| el.has_attribute("data-filter-id"));
        let target = buttons
            .get(index)
            .or_else(|| buttons.last())
            .cloned()
            .or_else(|| {
                document
                    .get_element_by_id(&return_focus_id)?
                    .dyn_into::<HtmlElement>()
                    .ok()
            })?;
        target.focus().ok()
    });
    let request = use_callback(move |key: Option<String>| {
        if *disabled.peek() {
            return;
        }
        let mut pending = pending;
        let index = {
            let current = filters.peek();
            let mut removable = current.iter().filter(|item| !item.disabled);
            match &key {
                Some(id) => removable.position(|item| item.id == *id),
                None => (on_clear.is_some() && removable.nth(1).is_some()).then_some(0),
            }
        };
        let Some(index) = index else { return };
        if BROWSER {
            pending.set(
                capture_active_element()
                    .filter(|el| match &key {
                        Some(id) => el.get_attribute("data-filter-id").as_ref() == Some(id),
                        None => el.get_attribute("data-part").as_deref() == Some("clear-all"),
                    })
                    .map(|el| (el, index)),
            );
        }
        if let Some(id) = key {
            on_remove.call(id);
        } else if let Some(clear) = on_clear {
            clear.call(());
        }
    });
    let filters = filters.read();
    let locked = disabled();
    let clear = on_clear.is_some() && filters.iter().filter(|f| !f.disabled).nth(1).is_some();
    let quiet = choreography().quiet;
    let base = attributes!(ul {
        class: "v-applied-filters",
        "data-slot": "applied-filters",
        "data-motion-quiet": quiet.then_some("true"),
        aria_label: label,
        role: "list",
        hidden: filters.is_empty(),
        onmounted: mount,
    });
    rsx! {
        ul { ..merge(vec![base, attributes]),
            for item in filters.iter() {
                {
                    let id = item.id.clone();
                    let key = id.clone();
                    let label = if item.label.trim().is_empty() { &item.id } else { &item.label };
                    rsx! {
                        li {
                            key: "{item.id}",
                            onkeydown: move |event: KeyboardEvent| {
                                if event.key() == Key::Enter && event.is_auto_repeating() {
                                    event.prevent_default();
                                } else if matches!(event.key(), Key::Delete | Key::Backspace)
                                    && event.modifiers().is_empty() && !event.is_composing()
                                {
                                    event.prevent_default();
                                    event.stop_propagation();
                                    if !event.is_auto_repeating() {
                                        request.call(Some(key.clone()));
                                    }
                                }
                            },
                            Button {
                                "data-part": "remove",
                                "data-filter-id": item.id.clone(),
                                aria_label: "Remove {label}",
                                disabled: locked || item.disabled,
                                shape: ButtonShape::Card,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| request.call(Some(id.clone())),
                                span { "{label}" }
                                AnimatedIcon { icon: icons::X, size: IconSize::Sm, "aria-hidden": "true" }
                            }
                        }
                    }
                }
            }
            if clear {
                li {
                    Button {
                        "data-part": "clear-all",
                        size: ButtonSize::Lg, variant: ButtonVariant::Ghost,
                        disabled: locked,
                        onclick: move |_| request.call(None),
                        "Clear all"
                    }
                }
            }
        }
    }
}
