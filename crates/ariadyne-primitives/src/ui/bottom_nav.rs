//! Safe-area-aware bottom navigation bar and destination items.
//!
//! Exports [`BottomNav`] and [`BottomNavItem`].

use crate::attributes::{AsChild, Slot, attributes, merge};
use crate::motion::{
    FlowKind, FlowOptions, MorphCategory, use_flow_group, use_flow_press, use_morph,
};
use dioxus::prelude::*;

/// Primary bottom navigation landmark with optional fixed positioning and safe-area padding.
#[component]
pub fn BottomNav(
    /// Accessible name for the navigation landmark.
    #[props(default = "Primary navigation".to_string(), into)]
    aria_label: String,
    /// Pins the bar to the bottom edge of the viewport when `true`.
    #[props(default)]
    fixed: bool,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Surfaces);
    let flow = use_flow_group(FlowOptions {
        kind: Some(FlowKind::Pill),
        items: Some(".v-bottom-nav__item"),
        active: Some(r#"[aria-current="page"],[data-state="active"]"#),
    });
    let base = attributes!(nav {
        class: "v-bottom-nav",
        aria_label,
        "data-slot": "bottom-nav",
        "data-fixed": if fixed { "true" } else { "false" },
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            flow.call(event);
        },
    });

    rsx! {
        nav { ..merge(vec![base, attributes]), {children} }
    }
}

/// Destination link or action button inside a [`BottomNav`].
#[component]
pub fn BottomNavItem(
    /// Marks this destination as the active page (`aria-current="page"`, `data-state="active"`).
    #[props(default)]
    active: bool,
    /// Prevents navigation and click handling when `true`.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Renders an `<a>` element when provided; otherwise renders `<button type="button">`.
    #[props(default, into)]
    href: Option<String>,
    /// Optional trailing badge rendered alongside the item content.
    badge: Option<Element>,
    /// Click handler skipped while disabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a router link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Nav);
    let press = use_flow_press();
    let is_disabled = disabled();
    let is_link = href.is_some();

    let mut base = attributes!(button {
        class: "v-bottom-nav__item",
        aria_current: active.then_some("page"),
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "bottom-nav-item",
        "data-state": if active { "active" } else { "rest" },
        "data-disabled": is_disabled.then_some("true"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event);
        },
        onclick: move |event: MouseEvent| {
            if *disabled.peek() {
                event.prevent_default();
                event.stop_propagation();
                return;
            }
            if let Some(handler) = onclick {
                handler.call(event);
            }
        },
    });

    if let Some(ref destination) = href
        && !is_disabled
    {
        base.extend(attributes!(a {
            href: destination.clone()
        }));
    }

    match r#as {
        None if is_link => {
            if is_disabled {
                base.extend(attributes!(a { tabindex: "-1" }));
            }
        }
        None => base.extend(attributes!(button {
            r#type: "button",
            disabled: is_disabled,
        })),
        Some(_) if is_disabled => base.extend(attributes!(button { tabindex: "-1" })),
        Some(_) => {}
    }

    let inner = rsx! {
        {children}
        if let Some(badge) = badge {
            span {
                class: "v-bottom-nav__badge",
                "data-slot": "bottom-nav-badge",
                {badge}
            }
        }
    };

    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: inner,
        }),
        None if is_link => rsx! { a { ..merged, {inner} } },
        None => rsx! { button { ..merged, {inner} } },
    }
}
