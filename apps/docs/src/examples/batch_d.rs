//! Stub batch D — replaced in Stage 2 by parallel worker.

use super::ComponentGuide;
use crate::preview::PreviewConfig;
use dioxus::prelude::*;

pub(crate) fn guide(_name: &str) -> Option<&'static ComponentGuide> {
    None
}

pub(crate) fn render(_name: &str, _config: &PreviewConfig, _compact: bool) -> Element {
    rsx! {}
}

pub(crate) fn code(_name: &str, _config: &PreviewConfig) -> String {
    String::new()
}
