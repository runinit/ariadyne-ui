//! What `just parity` needs from the page: its query string, its theme and the motion clock.

use dioxus::prelude::*;
use wasm_bindgen::JsValue;

/// A value from the page's query string.
pub fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(name)
}

/// Sets the theme on the document element, where the stylesheet reads it.
pub fn set_mode(mode: &str) {
    let root = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element());
    if let Some(Err(error)) = root.map(|root| root.set_attribute("data-mode", mode)) {
        error!("cannot set the theme: {error:?}");
    }
}

/// Puts the clock controls on `window.__parity`, under the names the harness uses for upstream.
pub fn expose_clock() {
    let controls = js_sys::Object::new();
    let set = web_sys::window()
        .map(|window| js_sys::Reflect::set(&window, &JsValue::from_str("__parity"), &controls));
    if let Some(Err(error)) = set {
        error!("cannot expose the motion clock: {error:?}");
    }
}
