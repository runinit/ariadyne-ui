//! Gallery query string and standalone page theme/direction helpers (`?only=...&mode=...`).

/// A value from the page's query string.
pub fn query(name: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search)
        .ok()?
        .get(name)
}

/// Sets the document language on the document element for the standalone gallery page.
pub fn set_lang(lang: &str) {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("lang", lang);
    }
}

/// Sets `data-seed` on the document element for deterministic outlines.
#[cfg(feature = "c2-fixture")]
pub fn set_seed(seed: &str) {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-seed", seed);
    }
}

/// Sets the theme on the document element, where the stylesheet reads it.
pub fn set_mode(dark: bool) {
    let mode = if dark { "dark" } else { "light" };
    let root = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element());
    if let Some(Err(error)) = root.map(|root| root.set_attribute("data-mode", mode)) {
        web_sys::console::error_1(&error);
    }
}
