use dioxus::prelude::*;

/// The HTML a server would send. Signal props need the runtime that `render_element` lacks.
pub fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

/// Fails with the whole document when a part is missing.
#[track_caller]
#[allow(dead_code, reason = "every test file compiles this module for itself")]
pub fn assert_has(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(html.contains(part), "missing {part} in {html}");
    }
}

/// Fails with the whole document when a part is there.
#[track_caller]
#[allow(dead_code, reason = "every test file compiles this module for itself")]
pub fn assert_lacks(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(!html.contains(part), "unexpected {part} in {html}");
    }
}
