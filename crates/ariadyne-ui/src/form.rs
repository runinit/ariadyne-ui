//! Native form association and deferred, cancellable reset for composite controls.

use crate::motion::{
    BROWSER,
    browser::{dom, timer},
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlFormElement};

/// An explicit form ID takes precedence even if it does not resolve to a form.
pub(crate) fn resolve_associated_form(
    el: &HtmlElement,
    form_id: Option<&str>,
) -> Option<HtmlFormElement> {
    if !BROWSER {
        return None;
    }
    match form_id {
        Some(id) => el.owner_document()?.get_element_by_id(id)?,
        None => el.closest("form").ok()??,
    }
    .dyn_into()
    .ok()
}

/// The listener owns the pending timer, so changing form or unmounting cancels both.
pub(crate) fn use_form_reset(
    el: ReadSignal<Option<HtmlElement>>,
    form_id: Option<String>,
    on_reset: Callback<()>,
) {
    let mut listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    use_effect(use_reactive(&form_id, move |id| {
        if !BROWSER {
            return;
        }
        listener.set(el().and_then(|host| {
            let form = resolve_associated_form(&host, id.as_deref())?;
            let mut pending = None;
            Some(dom::listen(&form, "reset", move |event: web_sys::Event| {
                // A later listener can still cancel the reset during dispatch.
                pending.replace(timer::after(0.0, move || {
                    if !event.default_prevented() {
                        on_reset.call(());
                    }
                }));
            }))
        }));
    }));
}
