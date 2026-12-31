//! Single source of truth for Phase 3+ examples rendered directly in the docs host.

/// Phase 3+ overlay examples rendered inline in the docs host for full viewport geometry.
#[allow(dead_code)] // Shared by the docs host and docs-embed tests.
pub const INLINE_VIEWPORT_OVERLAYS: &[&str] = &[
    "alert-dialog",
    "date-picker",
    "dialog",
    "drawer",
    "hover-card",
    "linear-modal",
    "motion-drawer",
    "sheet",
];

/// Phase 3+ scroll-linked examples rendered inline in the docs host for native scrolling.
#[allow(dead_code)] // Shared by the docs host and docs-embed tests.
pub const INLINE_SCROLL_LINKED: &[&str] = &["scroll-expand", "scroll-organism"];

/// Returns `true` when a Phase 3+ component slug is hosted inline rather than inside `/embed/`.
#[allow(dead_code)]
pub fn is_host_inline_late(name: &str) -> bool {
    INLINE_VIEWPORT_OVERLAYS.contains(&name) || INLINE_SCROLL_LINKED.contains(&name)
}
