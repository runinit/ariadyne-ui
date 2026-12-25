//! What `just parity` needs from the page: its query string and its theme.

use dioxus::prelude::*;

/// A value from the page's query string.
pub fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(name)
}

/// Sets the theme on the document element, where the stylesheet reads it.
pub fn set_mode(dark: bool) {
    let mode = if dark { "dark" } else { "light" };
    let root = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element());
    if let Some(Err(error)) = root.map(|root| root.set_attribute("data-mode", mode)) {
        error!("cannot set the theme: {error:?}");
    }
}
