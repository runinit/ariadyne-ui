//! Live guide registration for phase5 charts tools.

use super::{ComponentGuide, PreviewConfig};
use dioxus::prelude::*;

pub(super) fn guide(_name: &str) -> Option<&'static ComponentGuide> {
    None
}

pub(super) fn render(name: &str, _config: &PreviewConfig, _compact: bool) -> Element {
    rsx! { p { "data-chunk": "phase5_charts_tools", "The {name} example is coming soon." } }
}

pub(super) fn code(_name: &str, _config: &PreviewConfig) -> String {
    String::new()
}
