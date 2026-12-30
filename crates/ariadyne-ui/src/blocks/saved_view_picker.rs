//! Choose an application-owned filter snapshot from a short list.

use super::RecordSummary;
use crate::{
    attributes::merge,
    motion::use_behaviour,
    ui::{Label, NativeSelect, NativeSelectOption},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::collections::HashMap;

/// A controlled view chooser. Missing or ambiguous choices display “Custom”.
///
/// The caller owns the snapshots and decides whether to apply a request. The
/// select has no form name and contributes nothing to a surrounding form.
/// A native choice made before hydration is offered to the caller on mount.
#[component]
pub fn SavedViewPicker(
    /// Unique DOM ID for the native select and its visible label.
    #[props(into)]
    select_id: String,
    /// Name of the view collection.
    #[props(into)]
    label: String,
    /// In display order. Blank names, blank or control-containing keys and all duplicate keys are omitted.
    views: ReadSignal<Vec<RecordSummary>>,
    /// Current snapshot key, or `None` for a custom filter combination.
    selected_id: ReadSignal<Option<String>>,
    /// Requests a valid key without changing the controlled selection.
    on_select: Callback<String>,
    /// Locks the picker. The caller controls any adjacent actions separately.
    #[props(default)]
    disabled: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Optional application actions beside the picker.
    children: Option<Element>,
) -> Element {
    let options = use_memo(move || {
        let catalog = views.read();
        let mut counts = HashMap::new();
        for view in catalog.iter() {
            *counts.entry(&view.id).or_insert(0_usize) += 1;
        }
        catalog
            .iter()
            .filter(|view| {
                counts[&view.id] == 1
                    && !view.id.trim().is_empty()
                    && !view.id.chars().any(char::is_control)
                    && !view.label.trim().is_empty()
            })
            .cloned()
            .collect::<Vec<_>>()
    });
    let current = use_memo(move || {
        selected_id()
            .filter(|id| options.read().iter().any(|view| view.id == *id))
            .unwrap_or_default()
    });
    let request = use_callback(
        move |(next, target): (String, Option<web_sys::EventTarget>)| {
            if *current.peek() == next {
                return;
            }
            // A declined request may never trigger a render. Undo the browser's edit first.
            if let Some(target) = target {
                let _ =
                    js_sys::Reflect::set(&target, &"value".into(), &current.peek().as_str().into());
            }
            if !*disabled.peek() && options.peek().iter().any(|v| v.id == next) {
                on_select.call(next);
            }
        },
    );
    let mount = use_behaviour(move |root| {
        // Only a native edit differs from the server's selected option.
        if let Ok(Some(option)) =
            root.query_selector(":scope > select:first-of-type > option:checked:not([selected])")
            && let Some(next) = option.get_attribute("value")
        {
            request.call((next, option.parent_element().map(Into::into)));
        }
    });
    let change = use_callback(move |event: FormEvent| {
        let target = event
            .data()
            .downcast::<web_sys::Event>()
            .and_then(web_sys::Event::target);
        request.call((event.value(), target));
    });
    let options = options.read();
    let current = current.read();
    let base = attributes!(div {
        class: "v-block-saved-view-picker",
        "data-slot": "saved-view-picker",
        onmounted: mount,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            Label { r#for: select_id.clone(), "{label}" }
            NativeSelect {
                id: select_id,
                disabled: disabled() || options.is_empty(),
                value: "{current}",
                onchange: change,
                // Keep native form reset aligned with the controlled value.
                NativeSelectOption {
                    value: "", disabled: true, selected: current.is_empty(),
                    initial_selected: cfg!(target_arch = "wasm32").then_some(current.is_empty()),
                    "Custom"
                }
                for view in options.iter() {
                    NativeSelectOption {
                        key: "{view.id}",
                        value: "{view.id}",
                        selected: *current == view.id,
                        initial_selected: cfg!(target_arch = "wasm32").then_some(*current == view.id),
                        "{view.label}"
                    }
                }
            }
            {children}
        }
    }
}
