//! Live guide registration for phase4 content b.

use super::{ComponentGuide, PreviewConfig};
use dioxus::prelude::*;

pub(super) fn guide(_name: &str) -> Option<&'static ComponentGuide> {
    None
}

pub(super) fn render(name: &str, _config: &PreviewConfig, _compact: bool) -> Element {
    rsx! { p { "data-chunk": "phase4_content_b", "The {name} example is coming soon." } }
}

pub(super) fn code(_name: &str, _config: &PreviewConfig) -> String {
    String::new()
}
