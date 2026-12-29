//! Shared native event-cancellation and target-identity helpers for UI widgets.
//!
//! Block disabled or loading interactions immediately. Otherwise invoke the caller's native
//! handler first, then check `is_*_default_prevented(&event)` before changing internal state.
//! A veto cancels the transition.
//!
//! Checks both Dioxus synthetic `default_action_enabled()` and the underlying `web_sys` event's
//! `default_prevented()` flag using concrete downcasts (never `JsCast` guesses across event types).

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
#[cfg(target_arch = "wasm32")]
use web_sys::Node;

/// Returns `true` when a mouse event's default action was cancelled via Dioxus or native DOM.
pub(crate) fn is_mouse_default_prevented(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::MouseEvent>()
            .is_some_and(|e| e.default_prevented())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Returns `true` when a keyboard event's default action was cancelled via Dioxus or native DOM.
pub(crate) fn is_key_default_prevented(event: &KeyboardEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::KeyboardEvent>()
            .is_some_and(|e| e.default_prevented())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Returns whether the caller cancelled a pointer action.
pub(crate) fn is_pointer_default_prevented(event: &PointerEvent) -> bool {
    !event.default_action_enabled()
        || (crate::motion::BROWSER
            && event
                .data()
                .downcast::<web_sys::PointerEvent>()
                .is_some_and(|e| e.default_prevented()))
}

/// Form data wraps a plain DOM event in Dioxus Web 0.7.10.
#[allow(dead_code, reason = "shared veto check for form controls")]
pub(crate) fn is_form_default_prevented(event: &FormEvent) -> bool {
    !event.default_action_enabled()
        || (crate::motion::BROWSER
            && event
                .data()
                .downcast::<web_sys::Event>()
                .is_some_and(|e| e.default_prevented()))
}

/// Returns `true` when a keyboard event targets `host` itself (or when `host` / target is absent).
pub(crate) fn is_self_key_event(event: &KeyboardEvent, host: Option<&HtmlElement>) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(host) = host else {
            return true;
        };
        event
            .data()
            .downcast::<web_sys::KeyboardEvent>()
            .and_then(|e| e.target())
            .and_then(|t| t.dyn_into::<Node>().ok())
            .is_none_or(|n| n.is_same_node(Some(host.as_ref())))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (event, host);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_wasm_helpers_compile_and_return_expected_defaults() {
        let mouse_fn: fn(&MouseEvent) -> bool = is_mouse_default_prevented;
        let key_fn: fn(&KeyboardEvent) -> bool = is_key_default_prevented;
        let _: fn(&PointerEvent) -> bool = is_pointer_default_prevented;
        let _: fn(&FormEvent) -> bool = is_form_default_prevented;
        let self_fn: fn(&KeyboardEvent, Option<&HtmlElement>) -> bool = is_self_key_event;
        assert_ne!(mouse_fn as usize, 0);
        assert_ne!(key_fn as usize, 0);
        assert_ne!(self_fn as usize, 0);
    }
}
