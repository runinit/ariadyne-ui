//! Action toolbar with orientation-aware roving focus, grouping, toggles, and separators.
//!
//! Exports [`Toolbar`], [`ToolbarOrientation`], [`ToolbarGroup`], [`ToolbarButton`],
//! [`ToolbarToggle`], and [`ToolbarSeparator`].

use super::{Direction, resolve_direction, use_direction};
use crate::attributes::{AsChild, Slot, attributes, merge};
#[cfg(target_arch = "wasm32")]
use crate::motion::use_behaviour;
use crate::motion::{
    FlowKind, FlowOptions, MorphCategory, use_flow_group, use_flow_press, use_morph,
};
use dioxus::prelude::*;

/// Main axis along which a [`Toolbar`] lays out items and handles arrow keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolbarOrientation {
    /// Items flow horizontally; Left/Right arrows move focus (mirrored in RTL).
    #[default]
    Horizontal,
    /// Items flow vertically; Up/Down arrows move focus.
    Vertical,
}

impl ToolbarOrientation {
    /// Returns the ARIA/data attribute value (`"horizontal"` or `"vertical"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }

    /// Returns the perpendicular orientation used by [`ToolbarSeparator`] inside a toolbar.
    #[must_use]
    pub const fn opposite(self) -> Self {
        match self {
            Self::Horizontal => Self::Vertical,
            Self::Vertical => Self::Horizontal,
        }
    }
}

#[derive(Clone, Copy)]
struct ToolbarContext {
    orientation: Memo<ToolbarOrientation>,
}

/// Computes the next enabled toolbar item index for an arrow, Home, or End key.
#[cfg(any(target_arch = "wasm32", test))]
fn find_enabled(enabled: &[bool], mut indices: impl Iterator<Item = usize>) -> Option<usize> {
    indices.find(|&idx| enabled.get(idx).copied().unwrap_or(false))
}

#[cfg(any(target_arch = "wasm32", test))]
fn next_toolbar_index(
    current: usize,
    enabled: &[bool],
    key: &Key,
    orientation: ToolbarOrientation,
    dir: Direction,
    wrap: bool,
) -> Option<usize> {
    let len = enabled.len();
    if current >= len {
        return None;
    }
    match key {
        Key::Home => find_enabled(enabled, 0..len),
        Key::End => find_enabled(enabled, (0..len).rev()),
        Key::ArrowRight | Key::ArrowLeft if orientation == ToolbarOrientation::Horizontal => {
            let forward = (*key == Key::ArrowRight) != (dir == Direction::Rtl);
            if forward {
                let tail = if wrap { current + 1 } else { 0 };
                find_enabled(enabled, (current + 1..len).chain(0..tail))
            } else {
                let head = if wrap { current } else { len };
                find_enabled(enabled, (0..current).rev().chain((head..len).rev()))
            }
        }
        Key::ArrowDown if orientation == ToolbarOrientation::Vertical => {
            let tail = if wrap { current + 1 } else { 0 };
            find_enabled(enabled, (current + 1..len).chain(0..tail))
        }
        Key::ArrowUp if orientation == ToolbarOrientation::Vertical => {
            let head = if wrap { current } else { len };
            find_enabled(enabled, (0..current).rev().chain((head..len).rev()))
        }
        _ => None,
    }
}

#[cfg(target_arch = "wasm32")]
fn is_toolbar_item_disabled(el: &web_sys::HtmlElement) -> bool {
    el.has_attribute("disabled")
        || el.get_attribute("data-disabled").as_deref() == Some("true")
        || el.get_attribute("aria-disabled").as_deref() == Some("true")
}

#[cfg(target_arch = "wasm32")]
fn move_toolbar_focus(
    root: &web_sys::HtmlElement,
    key: &Key,
    orientation: ToolbarOrientation,
    dir: Direction,
    wrap: bool,
) -> bool {
    use wasm_bindgen::JsCast;

    let Some(doc) = root.owner_document() else {
        return false;
    };
    let Some(active) = doc
        .active_element()
        .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
    else {
        return false;
    };
    let owned_active = active
        .closest(r#"[role="toolbar"]"#)
        .ok()
        .flatten()
        .is_some_and(|owner| owner.is_same_node(Some(root.as_ref())));
    if !owned_active {
        return false;
    }
    let Ok(nodes) = root.query_selector_all("[data-toolbar-item]") else {
        return false;
    };
    let mut items = Vec::new();
    for index in 0..nodes.length() {
        let Some(item) = nodes
            .item(index)
            .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
        else {
            continue;
        };
        let owned = item
            .closest(r#"[role="toolbar"]"#)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(root.as_ref())));
        if owned {
            items.push(item);
        }
    }
    let Some(current) = items
        .iter()
        .position(|item| item.is_same_node(Some(active.as_ref())))
    else {
        return false;
    };
    let enabled: Vec<bool> = items
        .iter()
        .map(|item| !is_toolbar_item_disabled(item))
        .collect();
    let Some(next) = next_toolbar_index(current, &enabled, key, orientation, dir, wrap) else {
        return false;
    };
    for (idx, item) in items.iter().enumerate() {
        if enabled[idx] {
            let _ = item.set_attribute("tabindex", if idx == next { "0" } else { "-1" });
        }
    }
    let _ = items[next].focus();
    true
}

/// Container with `role="toolbar"`, reading-direction awareness, and arrow-key roving focus.
#[component]
pub fn Toolbar(
    /// Layout and arrow-key navigation axis.
    #[props(default)]
    orientation: ToolbarOrientation,
    /// Optional reading-direction override; inherits [`use_direction`] when omitted.
    #[props(default)]
    dir: Option<Direction>,
    /// Accessible name for the toolbar landmark.
    #[props(default, into)]
    aria_label: Option<String>,
    /// Whether arrow-key navigation wraps around the ends of the toolbar.
    #[props(default = true)]
    roving_loop: bool,
    /// Called when the toolbar mounts, after internal roving-focus setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Called on keydown before internal arrow-key focus movement.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let resolved_dir = resolve_direction(dir, use_direction());
    let orientation_sig = use_memo(use_reactive(&orientation, |o| o));
    let morph = use_morph(MorphCategory::Nav);
    let flow = use_flow_group(FlowOptions {
        kind: Some(FlowKind::Pill),
        items: Some("[data-toolbar-item]"),
        active: Some(r#"[aria-pressed="true"],[data-state="on"]"#),
    });
    #[cfg(target_arch = "wasm32")]
    let dir_sig = use_memo(use_reactive(&resolved_dir, |d| d));
    #[cfg(target_arch = "wasm32")]
    let roving_loop_sig = use_memo(use_reactive(&roving_loop, |l| l));
    #[cfg(not(target_arch = "wasm32"))]
    let _ = roving_loop;
    #[cfg(target_arch = "wasm32")]
    let mut root_el = use_signal(|| None::<web_sys::HtmlElement>);
    #[cfg(target_arch = "wasm32")]
    let mount_root = use_behaviour(move |el: web_sys::HtmlElement| {
        root_el.set(Some(el));
        struct ClearRoot(Signal<Option<web_sys::HtmlElement>>);
        impl Drop for ClearRoot {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut slot| *slot = None);
            }
        }
        ClearRoot(root_el)
    });

    use_context_provider(|| ToolbarContext {
        orientation: orientation_sig,
    });

    let base = attributes!(div {
        class: "v-toolbar",
        role: "toolbar",
        aria_label,
        aria_orientation: orientation.as_str(),
        dir: resolved_dir.as_str(),
        "data-slot": "toolbar",
        "data-orientation": orientation.as_str(),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            flow.call(event.clone());
            #[cfg(target_arch = "wasm32")]
            mount_root.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            #[cfg(target_arch = "wasm32")]
            if !event.is_composing() && !super::event_helpers::is_key_default_prevented(&event) {
                let mods = event.modifiers();
                if !mods.alt()
                    && !mods.ctrl()
                    && !mods.meta()
                    && !mods.shift()
                    && let Some(root) = root_el.peek().clone()
                    && move_toolbar_focus(
                        &root,
                        &event.key(),
                        *orientation_sig.peek(),
                        *dir_sig.peek(),
                        *roving_loop_sig.peek(),
                    )
                {
                    event.prevent_default();
                    event.stop_propagation();
                }
            }
        },
    });

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Logical group of related controls inside a [`Toolbar`].
#[component]
pub fn ToolbarGroup(
    /// Optional accessible name for this group.
    #[props(default, into)]
    aria_label: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-toolbar__group",
        role: "group",
        aria_label,
        "data-slot": "toolbar-group",
    });

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Action button participating in [`Toolbar`] roving focus.
#[component]
pub fn ToolbarButton(
    /// Prevents activation and skips this item during arrow-key navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Click handler skipped while disabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as an anchor link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let press = use_flow_press();
    let is_disabled = disabled();
    let mut base = attributes!(button {
        class: "v-toolbar__button",
        "data-slot": "toolbar-button",
        "data-toolbar-item": "",
        "data-disabled": is_disabled.then_some("true"),
        aria_disabled: is_disabled.then_some("true"),
        onmounted: move |event: MountedEvent| press.call(event),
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
    match r#as {
        None => base.extend(attributes!(button {
            r#type: "button",
            disabled: is_disabled,
        })),
        Some(_) if is_disabled => base.extend(attributes!(button { tabindex: "-1" })),
        Some(_) => {}
    }

    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { button { ..merged, {children} } },
    }
}

/// Two-state toggle button inside a [`Toolbar`], supporting controlled and uncontrolled modes.
#[component]
pub fn ToolbarToggle(
    /// Controlled pressed state.
    #[props(default, into)]
    pressed: crate::Controlled<bool>,
    /// Initial pressed state when uncontrolled.
    #[props(default)]
    default_pressed: bool,
    /// Called with the next pressed state when toggled.
    #[props(default)]
    on_pressed_change: Callback<bool>,
    /// Prevents activation and skips this item during arrow-key navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called before toggling state; call `event.prevent_default()` to veto.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Buttons);
    let press = use_flow_press();
    let (current, set_pressed) =
        crate::controlled::use_controlled_state(pressed, default_pressed, on_pressed_change);
    let is_pressed = current();
    let is_disabled = disabled();

    let base = attributes!(button {
        class: "v-toolbar__toggle",
        r#type: "button",
        disabled: is_disabled,
        aria_pressed: if is_pressed { "true" } else { "false" },
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "toolbar-toggle",
        "data-toolbar-item": "",
        "data-state": if is_pressed { "on" } else { "off" },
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
                handler.call(event.clone());
            }
            if !super::event_helpers::is_mouse_default_prevented(&event) {
                let next = !*current.peek();
                set_pressed.call(next);
            }
        },
    });

    rsx! {
        button { ..merge(vec![base, attributes]), {children} }
    }
}

/// Separator rule oriented perpendicular to its enclosing [`Toolbar`] unless overridden.
#[component]
pub fn ToolbarSeparator(
    /// Explicit separator axis; defaults to the opposite of the enclosing toolbar's axis.
    #[props(default)]
    orientation: Option<ToolbarOrientation>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let toolbar_ctx = try_use_context::<ToolbarContext>();
    let resolved = orientation.unwrap_or_else(|| {
        toolbar_ctx
            .map(|ctx| (ctx.orientation)().opposite())
            .unwrap_or(ToolbarOrientation::Vertical)
    });
    let base = attributes!(div {
        class: "v-toolbar__separator",
        role: "separator",
        aria_orientation: resolved.as_str(),
        "data-slot": "toolbar-separator",
        "data-orientation": resolved.as_str(),
    });

    rsx! {
        div { ..merge(vec![base, attributes]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orientation_helpers_return_expected_axis_strings() {
        assert_eq!(ToolbarOrientation::Horizontal.as_str(), "horizontal");
        assert_eq!(ToolbarOrientation::Vertical.as_str(), "vertical");
        assert_eq!(
            ToolbarOrientation::Horizontal.opposite(),
            ToolbarOrientation::Vertical
        );
        assert_eq!(
            ToolbarOrientation::Vertical.opposite(),
            ToolbarOrientation::Horizontal
        );
    }

    #[test]
    fn next_toolbar_index_respects_orientation_dir_disabled_and_wrap() {
        let enabled = [true, false, true, true];

        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowRight,
                ToolbarOrientation::Horizontal,
                Direction::Ltr,
                true,
            ),
            Some(2)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowLeft,
                ToolbarOrientation::Horizontal,
                Direction::Ltr,
                true,
            ),
            Some(3)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowLeft,
                ToolbarOrientation::Horizontal,
                Direction::Ltr,
                false,
            ),
            None
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowRight,
                ToolbarOrientation::Horizontal,
                Direction::Rtl,
                true,
            ),
            Some(3)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowDown,
                ToolbarOrientation::Horizontal,
                Direction::Ltr,
                true,
            ),
            None
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowDown,
                ToolbarOrientation::Vertical,
                Direction::Ltr,
                true,
            ),
            Some(2)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowUp,
                ToolbarOrientation::Vertical,
                Direction::Ltr,
                true,
            ),
            Some(3)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::ArrowRight,
                ToolbarOrientation::Vertical,
                Direction::Ltr,
                true,
            ),
            None
        );
        assert_eq!(
            next_toolbar_index(
                3,
                &enabled,
                &Key::Home,
                ToolbarOrientation::Horizontal,
                Direction::Ltr,
                false,
            ),
            Some(0)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &enabled,
                &Key::End,
                ToolbarOrientation::Vertical,
                Direction::Ltr,
                false,
            ),
            Some(3)
        );
        assert_eq!(
            next_toolbar_index(
                0,
                &[false, false],
                &Key::ArrowRight,
                ToolbarOrientation::Horizontal,
                Direction::Ltr,
                true,
            ),
            None
        );
    }
}
