//! Live documentation guides, interactive inline previews, and standalone RSX snippets for
//! practical controls (`Toolbar`, `BottomNav`, and `HoldButton`).

use super::ComponentGuide;
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    Slot,
    ui::{
        Badge, BadgeSize, BadgeVariant, BottomNav, BottomNavItem, ButtonSize, ButtonVariant,
        HoldButton, Inline, LayoutAlign, Space, Stack, Toolbar, ToolbarButton, ToolbarGroup,
        ToolbarOrientation, ToolbarSeparator, ToolbarToggle,
    },
};
use dioxus::prelude::*;

static TOOLBAR_GUIDE: ComponentGuide = ComponentGuide {
    name: "toolbar",
    description: "Action toolbar with orientation-aware arrow-key roving focus, logical groups, toggle controls, and perpendicular separators.",
    variants: &["horizontal", "vertical", "rtl"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Group related buttons and toggles with ToolbarGroup and divide groups with ToolbarSeparator, which automatically flips to the opposite axis.",
        "ToolbarToggle supports both controlled (pressed + on_pressed_change) and uncontrolled (default_pressed) modes with caller-first onclick veto.",
        "Pass r#as on ToolbarButton to emit a link or custom element while keeping toolbar focus participation and disabled protection.",
    ],
    accessibility: &[
        "Sets role=\"toolbar\", aria-orientation, and inherits reading direction from DirectionProvider unless overridden with dir.",
        "Left/Right arrows navigate horizontal toolbars (flipped in RTL), Up/Down navigate vertical toolbars, and Home/End jump to the first or last enabled item while skipping disabled controls.",
    ],
    related: &["toggle-group", "button-group", "separator", "direction"],
    rust_exports: &[
        "Toolbar",
        "ToolbarOrientation",
        "ToolbarGroup",
        "ToolbarButton",
        "ToolbarToggle",
        "ToolbarSeparator",
    ],
    artwork_shape: "pill",
};

static BOTTOM_NAV_GUIDE: ComponentGuide = ComponentGuide {
    name: "bottom-nav",
    description: "Touch-friendly bottom navigation landmark with safe-area bottom inset padding, active-page state, badges, and link or button items.",
    variants: &["inline", "fixed", "badges"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass href on BottomNavItem to render an <a> link; omit href to render a <button type=\"button\"> action.",
        "Set fixed: true on mobile shells to pin the bar to the viewport bottom with env(safe-area-inset-bottom) clearance.",
        "Use r#as to wrap router links while preserving aria-current, badge placement, and disabled guards.",
    ],
    accessibility: &[
        "Emits a <nav> landmark labeled \"Primary navigation\" by default; customize via aria_label when multiple nav landmarks coexist.",
        "Marks only the active destination with aria-current=\"page\" and enforces 44x44px minimum touch targets on every item.",
    ],
    related: &["sidebar", "breadcrumb", "tabs", "badge"],
    rust_exports: &["BottomNav", "BottomNavItem"],
    artwork_shape: "pebble-soft",
};

static HOLD_BUTTON_GUIDE: ComponentGuide = ComponentGuide {
    name: "hold-button",
    description: "Cancellable press-and-hold confirmation button backed by use_press_hold, with an optional single-click accessible alternative.",
    variants: &["danger", "accessible", "disabled"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass duration_ms and on_confirm to guard destructive or irreversible actions behind a sustained press.",
        "Provide instant_label whenever users may need a single-click or standard keyboard activation alternative alongside the hold trigger.",
        "Progress paint is driven by --v-hold-progress (0%..100%) and data-hold-state (idle, holding, completed, cancelled).",
    ],
    accessibility: &[
        "Supports holding either the primary pointer or Space/Enter without auto-repeat glitches, and cancels on release, pointer leave, cancel, or blur.",
        "Respects prefers-reduced-motion: reduce by disabling progress transitions and skipping intermediate animation ticks while preserving the confirmation timer.",
    ],
    related: &["button", "alert-dialog", "progress", "records-workspace"],
    rust_exports: &["HoldButton"],
    artwork_shape: "clover-soft",
};

/// Looks up guide metadata for `"toolbar"`, `"bottom-nav"`, or `"hold-button"`.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    match name {
        "toolbar" => Some(&TOOLBAR_GUIDE),
        "bottom-nav" => Some(&BOTTOM_NAV_GUIDE),
        "hold-button" => Some(&HOLD_BUTTON_GUIDE),
        _ => None,
    }
}

/// Renders the interactive inline preview for `"toolbar"`, `"bottom-nav"`, or `"hold-button"`.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    match name {
        "toolbar" => rsx! { ToolbarDemo { variant: config.variant.clone(), compact } },
        "bottom-nav" => rsx! { BottomNavDemo { variant: config.variant.clone(), compact } },
        "hold-button" => rsx! { HoldButtonDemo { variant: config.variant.clone(), compact } },
        _ => rsx! { p { "No live example registered for {name}." } },
    }
}

/// Returns standalone copyable RSX source for the active practical-control guide variant.
pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match (name, config.variant.as_str()) {
        ("toolbar", "vertical") => r#"use ariadyne_ui::ui::{
    Toolbar, ToolbarButton, ToolbarGroup, ToolbarOrientation, ToolbarSeparator, ToolbarToggle,
};
use dioxus::prelude::*;

rsx! {
    Toolbar {
        orientation: ToolbarOrientation::Vertical,
        aria_label: "Canvas tools",
        ToolbarGroup { aria_label: "Mode",
            ToolbarToggle { default_pressed: true, "Select" }
            ToolbarToggle { "Pan" }
        }
        ToolbarSeparator {}
        ToolbarGroup { aria_label: "Zoom",
            ToolbarButton { "Zoom in" }
            ToolbarButton { disabled: true, "Fit" }
        }
    }
}"#
        .to_string(),
        ("toolbar", "rtl") => r#"use ariadyne_ui::ui::{
    Direction, Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator, ToolbarToggle,
};
use dioxus::prelude::*;

rsx! {
    Toolbar {
        dir: Direction::Rtl,
        aria_label: "تنسيق",
        ToolbarGroup { aria_label: "الخط",
            ToolbarToggle { default_pressed: true, "عريض" }
            ToolbarToggle { "مائل" }
        }
        ToolbarSeparator {}
        ToolbarButton { "تراجع" }
    }
}"#
        .to_string(),
        ("toolbar", _) => r##"use ariadyne_ui::{
    Slot,
    ui::{Toolbar, ToolbarButton, ToolbarGroup, ToolbarSeparator, ToolbarToggle},
};
use dioxus::prelude::*;

rsx! {
    Toolbar { aria_label: "Editor formatting",
        ToolbarGroup { aria_label: "Text style",
            ToolbarToggle { default_pressed: true, "Bold" }
            ToolbarToggle { "Italic" }
            ToolbarToggle { disabled: true, "Underline" }
        }
        ToolbarSeparator {}
        ToolbarGroup { aria_label: "Actions",
            ToolbarButton { "Undo" }
            ToolbarButton {
                r#as: move |slot: Slot| rsx! { a { href: "#shortcuts", ..slot.attributes, {slot.children} } },
                "Help"
            }
        }
    }
}"##
        .to_string(),
        ("bottom-nav", "fixed") => r##"use ariadyne_ui::ui::{BottomNav, BottomNavItem};
use dioxus::prelude::*;

rsx! {
    BottomNav { aria_label: "Workspace navigation", fixed: true,
        BottomNavItem { active: true, href: "#home", "Home" }
        BottomNavItem { href: "#inbox", "Inbox" }
        BottomNavItem { href: "#settings", "Settings" }
    }
}"##
        .to_string(),
        ("bottom-nav", "badges") => r##"use ariadyne_ui::ui::{Badge, BadgeSize, BadgeVariant, BottomNav, BottomNavItem};
use dioxus::prelude::*;

rsx! {
    BottomNav { aria_label: "Primary navigation",
        BottomNavItem { active: true, href: "#home", "Home" }
        BottomNavItem {
            href: "#alerts",
            badge: rsx! { Badge { variant: BadgeVariant::Pink, size: BadgeSize::Sm, "3" } },
            "Alerts"
        }
        BottomNavItem { disabled: true, href: "#billing", "Billing" }
    }
}"##
        .to_string(),
        ("bottom-nav", _) => r##"use ariadyne_ui::ui::{BottomNav, BottomNavItem};
use dioxus::prelude::*;

rsx! {
    BottomNav { aria_label: "Primary navigation",
        BottomNavItem { active: true, href: "#home", "Home" }
        BottomNavItem { href: "#explore", "Explore" }
        BottomNavItem { "Create" }
    }
}"##
        .to_string(),
        ("hold-button", "accessible") => r#"use ariadyne_ui::ui::{ButtonVariant, HoldButton};
use dioxus::prelude::*;

rsx! {
    HoldButton {
        variant: ButtonVariant::Danger,
        duration_ms: 900,
        instant_label: "Delete immediately",
        on_confirm: move |()| {},
        "Hold to delete"
    }
}"#
        .to_string(),
        ("hold-button", "disabled") => r#"use ariadyne_ui::ui::{ButtonVariant, HoldButton};
use dioxus::prelude::*;

rsx! {
    HoldButton {
        variant: ButtonVariant::Danger,
        disabled: true,
        instant_label: "Delete immediately",
        "Hold to delete"
    }
}"#
        .to_string(),
        ("hold-button", _) => r#"use ariadyne_ui::ui::{ButtonSize, ButtonVariant, HoldButton};
use dioxus::prelude::*;

rsx! {
    HoldButton {
        variant: ButtonVariant::Danger,
        size: ButtonSize::Default,
        duration_ms: 900,
        on_confirm: move |()| {},
        "Hold to delete"
    }
}"#
        .to_string(),
        _ => String::new(),
    }
}

#[component]
fn ToolbarDemo(variant: String, compact: bool) -> Element {
    let mut bold = use_signal(|| true);
    let mut italic = use_signal(|| false);
    let mut count = use_signal(|| 0u32);
    let vertical = variant == "vertical";
    let rtl = variant == "rtl";

    rsx! {
        Stack { gap: Space::Sm, align: Some(LayoutAlign::Start),
            Toolbar {
                orientation: if vertical { ToolbarOrientation::Vertical } else { ToolbarOrientation::Horizontal },
                dir: rtl.then_some(ariadyne_ui::ui::Direction::Rtl),
                aria_label: if rtl { "تنسيق" } else { "Editor formatting" },
                ToolbarGroup { aria_label: if rtl { "الخط" } else { "Text style" },
                    ToolbarToggle {
                        pressed: bold,
                        on_pressed_change: move |next| bold.set(next),
                        if rtl { "عريض" } else { "Bold" }
                    }
                    ToolbarToggle {
                        pressed: italic,
                        on_pressed_change: move |next| italic.set(next),
                        if rtl { "مائل" } else { "Italic" }
                    }
                    if !compact {
                        ToolbarToggle { disabled: true, if rtl { "تسطير" } else { "Underline" } }
                    }
                }
                ToolbarSeparator {}
                ToolbarGroup { aria_label: if rtl { "إجراءات" } else { "Actions" },
                    ToolbarButton {
                        onclick: move |_| count += 1,
                        if rtl { "تراجع" } else { "Undo" }
                    }
                    if !compact {
                        ToolbarButton {
                            r#as: move |slot: Slot| rsx! { a { href: "#toolbar-help", ..slot.attributes, {slot.children} } },
                            if rtl { "مساعدة" } else { "Help" }
                        }
                    }
                }
            }
            if !compact {
                span { "Bold: {bold()} · Italic: {italic()} · Undo clicks: {count()}" }
            }
        }
    }
}

#[component]
fn BottomNavDemo(variant: String, compact: bool) -> Element {
    let mut active = use_signal(|| "home");
    let show_badges = variant == "badges";
    let fixed_preview = variant == "fixed";

    rsx! {
        div { style: "width:min(100%,26rem)",
            Stack { gap: Space::Sm,
                BottomNav {
                    aria_label: if fixed_preview { "Workspace navigation" } else { "Primary navigation" },
                    fixed: false,
                    BottomNavItem {
                        active: active() == "home",
                        onclick: move |_| active.set("home"),
                        "Home"
                    }
                    BottomNavItem {
                        active: active() == "alerts",
                        badge: show_badges.then(|| rsx! {
                            Badge { variant: BadgeVariant::Pink, size: BadgeSize::Sm, "3" }
                        }),
                        onclick: move |_| active.set("alerts"),
                        if show_badges { "Alerts" } else { "Explore" }
                    }
                    BottomNavItem {
                        active: active() == "settings",
                        disabled: show_badges,
                        onclick: move |_| active.set("settings"),
                        if show_badges { "Billing" } else { "Settings" }
                    }
                }
                if !compact && fixed_preview {
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center),
                        Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "Preview stays inline" }
                        span { "Set fixed: true on your app shell to pin with safe-area padding." }
                    }
                }
            }
        }
    }
}

#[component]
fn HoldButtonDemo(variant: String, compact: bool) -> Element {
    let mut confirmations = use_signal(|| 0u32);
    let disabled = variant == "disabled";
    let accessible = variant == "accessible" || variant == "disabled";

    rsx! {
        Stack { gap: Space::Sm, align: Some(LayoutAlign::Start),
            HoldButton {
                variant: ButtonVariant::Danger,
                size: if compact { ButtonSize::Sm } else { ButtonSize::Default },
                duration_ms: 900,
                disabled,
                instant_label: accessible.then(|| "Delete immediately".to_string()),
                on_confirm: move |()| confirmations += 1,
                "Hold to delete"
            }
            if !compact {
                span { "Confirmations: {confirmations()}" }
            }
        }
    }
}
