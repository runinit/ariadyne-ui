use dioxus::prelude::*;
use std::path::Path;
use std::sync::OnceLock;

/// Loads the generated full stylesheet at runtime so CSS edits do not recompile integration tests.
#[allow(dead_code, reason = "every test file compiles this module for itself")]
pub fn full_css() -> &'static str {
    static CSS: OnceLock<String> = OnceLock::new();
    CSS.get_or_init(|| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/ariadyne.css");
        match std::fs::read_to_string(&path) {
            Ok(css) => css,
            Err(err) => panic!("failed to read {}: {err}", path.display()),
        }
    })
}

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
