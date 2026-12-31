//! Group of pressable [`ToggleGroupItem`] buttons with single or multiple selection and roving focus.
//!
//! Exports [`ToggleGroup`], [`ToggleGroupItem`], [`ToggleGroupMode`],
//! and [`ToggleGroupOrientation`]. Re-exports [`ToggleVariant`] from
//! `toggle`.
//!
//! Per D5 and D6, this module uses `Controlled` rather than wrapping
//! `dioxus_primitives::toggle_group::ToggleGroup`: the primitive uses `HashSet<usize>` with
//! mandatory item indices instead of string values, emits `data-allow-multiple-pressed` instead of
//! `data-togglegroup` / `data-flow`, omits `role="radiogroup"` / `role="toolbar"`, wraps
//! `dioxus_primitives::toggle::Toggle` (which emits `data-disabled="false"` and omits `r#as` slot
//! support), and lacks `PageUp`/`PageDown` and RTL roving focus.
//!
//! Upstream `type` is named `mode` and `loop` is named `roving_loop` to avoid Rust keywords.
//! Single-mode selection uses `value` / `default_value` / `on_value_change`; multiple-mode
//! selection uses `values` / `default_values` / `on_values_change`.

use super::event_helpers::{is_key_default_prevented, is_mouse_default_prevented};
pub use super::toggle::ToggleVariant;
use super::{Direction, resolve_direction, use_direction};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowOptions, MorphCategory,
        browser::dom::{self, Listener},
        use_behaviour, use_flow_group, use_flow_press, use_live_behaviour, use_morph,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use wasm_bindgen::JsCast;
use web_sys::{Event, FocusEvent as WebFocusEvent, HtmlElement, Node};

/// Selection mode of a [`ToggleGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToggleGroupMode {
    /// At most one item is pressed at a time (`role="radiogroup"`, `data-togglegroup="single"`).
    #[default]
    Single,
    /// Any number of items may be pressed at once (`role="toolbar"`, `data-togglegroup="multi"`).
    Multiple,
}

impl ToggleGroupMode {
    fn role(self) -> &'static str {
        match self {
            Self::Single => "radiogroup",
            Self::Multiple => "toolbar",
        }
    }

    fn data_name(self) -> &'static str {
        match self {
            Self::Single => "single",
            Self::Multiple => "multi",
        }
    }
}

/// Arrow-key orientation of a [`ToggleGroup`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToggleGroupOrientation {
    /// Left and right arrows navigate items.
    Horizontal,
    /// Up and down arrows navigate items.
    Vertical,
}

impl ToggleGroupOrientation {
    fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Returns whether any `class` attribute carries the standalone `v-seg` token.
fn has_seg_class(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attr| {
        attr.name == "class"
            && match &attr.value {
                AttributeValue::Text(text) => text.split_whitespace().any(|tok| tok == "v-seg"),
                _ => false,
            }
    })
}

/// Computes the next focusable item index for a roving-focus keyboard event.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn next_item_index(
    current: usize,
    enabled: &[bool],
    key: &str,
    orientation: Option<ToggleGroupOrientation>,
    dir: Direction,
    roving_loop: bool,
) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let horizontal_ok = orientation != Some(ToggleGroupOrientation::Vertical);
    let vertical_ok = orientation != Some(ToggleGroupOrientation::Horizontal);
    let rtl = dir == Direction::Rtl;
    let step: isize = match key {
        "Home" | "PageUp" => return enabled.iter().position(|&on| on),
        "End" | "PageDown" => return enabled.iter().rposition(|&on| on),
        "ArrowDown" if vertical_ok => 1,
        "ArrowUp" if vertical_ok => -1,
        "ArrowRight" if horizontal_ok => {
            if rtl {
                -1
            } else {
                1
            }
        }
        "ArrowLeft" if horizontal_ok => {
            if rtl {
                1
            } else {
                -1
            }
        }
        _ => return None,
    };
    let len = enabled.len() as isize;
    let mut idx = current as isize + step;
    for _ in 0..enabled.len() {
        if idx < 0 || idx >= len {
            if !roving_loop {
                return None;
            }
            idx = idx.rem_euclid(len);
        }
        if enabled[idx as usize] {
            return Some(idx as usize);
        }
        idx += step;
    }
    None
}

fn owned_items(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(r#"[data-slot="toggle-group-item"]"#) else {
        return Vec::new();
    };
    let mut items = Vec::with_capacity(list.length() as usize);
    for idx in 0..list.length() {
        let Some(node) = list.item(idx) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let owned = el
            .closest(r#"[data-slot="toggle-group"]"#)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(root)));
        if owned {
            items.push(el);
        }
    }
    items
}

fn is_item_disabled(el: &HtmlElement) -> bool {
    el.has_attribute("disabled") || el.has_attribute("data-disabled")
}

fn is_item_active(el: &HtmlElement) -> bool {
    el.get_attribute("aria-pressed").as_deref() == Some("true")
        || el.get_attribute("aria-checked").as_deref() == Some("true")
}

fn key_name(key: &Key) -> Option<&'static str> {
    match key {
        Key::Home => Some("Home"),
        Key::End => Some("End"),
        Key::PageUp => Some("PageUp"),
        Key::PageDown => Some("PageDown"),
        Key::ArrowUp => Some("ArrowUp"),
        Key::ArrowDown => Some("ArrowDown"),
        Key::ArrowLeft => Some("ArrowLeft"),
        Key::ArrowRight => Some("ArrowRight"),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct ToggleGroupContext {
    mode: Memo<ToggleGroupMode>,
    variant: Memo<ToggleVariant>,
    disabled: ReadSignal<bool>,
    roving_focus: Memo<bool>,
    orientation: Memo<Option<ToggleGroupOrientation>>,
    dir: Memo<Direction>,
    roving_loop: Memo<bool>,
    single: Memo<Option<String>>,
    multiple: Memo<Vec<String>>,
    toggle_value: Callback<(String, bool)>,
    root_el: Signal<Option<HtmlElement>>,
    item_els: Signal<Vec<(usize, HtmlElement)>>,
    current_tab_stop: Signal<Option<usize>>,
    tabbing_back_out: Signal<bool>,
    focusable_count: Signal<usize>,
}

/// Groups pressable [`ToggleGroupItem`] choices for single or multiple selection.
#[component]
pub fn ToggleGroup(
    /// Single (`radiogroup`) or multiple (`toolbar`) selection mode.
    #[props(default)]
    mode: ToggleGroupMode,
    /// Controlled selected value in [`ToggleGroupMode::Single`] mode (`None` means none).
    #[props(default, into)]
    value: crate::Controlled<Option<String>>,
    /// Initial selected value in [`ToggleGroupMode::Single`] mode when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called with the next value (`None` when deselected) in [`ToggleGroupMode::Single`] mode.
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    /// Controlled selected values in [`ToggleGroupMode::Multiple`] mode.
    #[props(default, into)]
    values: crate::Controlled<Vec<String>>,
    /// Initial selected values in [`ToggleGroupMode::Multiple`] mode when uncontrolled.
    #[props(default)]
    default_values: Vec<String>,
    /// Called with the next selected values in [`ToggleGroupMode::Multiple`] mode.
    #[props(default)]
    on_values_change: Callback<Vec<String>>,
    /// Default visual variant inherited by items without their own `variant`.
    #[props(default)]
    variant: ToggleVariant,
    /// Disables every item in the group.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Enables roving tabindex and arrow-key navigation between items.
    #[props(default = true)]
    roving_focus: bool,
    /// Optional arrow-key axis restriction. When omitted, both axes navigate.
    orientation: Option<ToggleGroupOrientation>,
    /// Horizontal reading direction for left/right arrow keys.
    #[props(default)]
    dir: Option<Direction>,
    /// Whether arrow navigation wraps from the last item back to the first.
    #[props(default = true)]
    roving_loop: bool,
    /// Called when the root mounts, after internal motion and roving-focus setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional focus handler forwarded alongside internal roving-focus handling.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional focusout handler forwarded alongside internal roving-focus handling.
    onfocusout: Option<EventHandler<FocusEvent>>,
    /// Optional mousedown handler forwarded alongside internal click-focus tracking.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Optional keydown handler forwarded on the group root.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let resolved_dir = resolve_direction(dir, use_direction());
    let dir = use_memo(use_reactive(&resolved_dir, |dir| dir));
    let mode_sig = use_memo(use_reactive(&mode, |m| m));
    let variant_sig = use_memo(use_reactive(&variant, |v| v));
    let roving_focus_sig = use_memo(use_reactive(&roving_focus, |r| r));
    let orientation_sig = use_memo(use_reactive(&orientation, |o| o));
    let roving_loop_sig = use_memo(use_reactive(&roving_loop, |l| l));
    let (single, set_single) =
        crate::controlled::use_controlled_state(value, default_value, on_value_change);
    let (multiple, set_multiple) =
        crate::controlled::use_controlled_state(values, default_values, on_values_change);

    let toggle_value = use_callback(move |(item_value, pressed): (String, bool)| {
        if *disabled.peek() {
            return;
        }
        match *mode_sig.peek() {
            ToggleGroupMode::Single => {
                set_single.call(pressed.then_some(item_value));
            }
            ToggleGroupMode::Multiple => {
                let mut next = multiple.peek().clone();
                if pressed {
                    if !next.iter().any(|v| v == &item_value) {
                        next.push(item_value);
                    }
                } else {
                    next.retain(|v| v != &item_value);
                }
                set_multiple.call(next);
            }
        }
    });

    let mut root_el = use_signal(|| None::<HtmlElement>);
    let item_els = use_signal(Vec::<(usize, HtmlElement)>::new);
    let current_tab_stop = use_signal(|| None::<usize>);
    let mut tabbing_back_out = use_signal(|| false);
    let focusable_count = use_signal(|| 0usize);
    let mut is_click_focus = use_signal(|| false);

    use_context_provider(|| ToggleGroupContext {
        mode: mode_sig,
        variant: variant_sig,
        disabled,
        roving_focus: roving_focus_sig,
        orientation: orientation_sig,
        dir,
        roving_loop: roving_loop_sig,
        single,
        multiple,
        toggle_value,
        root_el,
        item_els,
        current_tab_stop,
        tabbing_back_out,
        focusable_count,
    });

    let morph = use_morph(MorphCategory::Nav);
    let flow = use_flow_group(FlowOptions {
        kind: None,
        items: Some(r#"[data-slot="toggle-group-item"]"#),
        active: Some(r#"[aria-pressed="true"],[aria-checked="true"]"#),
    });

    let mount_root = use_live_behaviour(move |el| -> Option<Vec<Listener>> {
        let mut root_el = root_el;
        root_el.set(Some(el.clone()));
        if !roving_focus_sig() {
            return None;
        }
        let mut listeners = Vec::with_capacity(3);
        let focus_root = el.clone();
        listeners.push(dom::listen(el, "mousedown", move |event: Event| {
            // Child clicks bubble, but their focus never reaches the root's focus listener.
            is_click_focus.set(event.target() == event.current_target());
        }));
        listeners.push(dom::listen(el, "focus", move |event: WebFocusEvent| {
            let is_self = event
                .target()
                .and_then(|t| t.dyn_into::<Node>().ok())
                .is_some_and(|n| n.is_same_node(Some(focus_root.as_ref())));
            let click_focus = *is_click_focus.peek();
            is_click_focus.set(false);
            if !is_self || click_focus || *tabbing_back_out.peek() {
                return;
            }
            let items: Vec<HtmlElement> = owned_items(&focus_root)
                .into_iter()
                .filter(|item| !is_item_disabled(item))
                .collect();
            let active = items.iter().find(|item| is_item_active(item));
            let tab_stop = current_tab_stop.peek().and_then(|stop| {
                let els = item_els.peek();
                let stop_el = els.iter().find(|(id, _)| *id == stop).map(|(_, el)| el)?;
                items.iter().find(|item| item.is_same_node(Some(stop_el)))
            });
            if let Some(target) = active.or(tab_stop).or_else(|| items.first()) {
                let _ = target.focus();
            }
        }));
        let blur_root = el.clone();
        listeners.push(dom::listen(el, "focusout", move |event: WebFocusEvent| {
            let stays_inside = event
                .related_target()
                .and_then(|t| t.dyn_into::<Node>().ok())
                .is_some_and(|n| blur_root.contains(Some(&n)));
            if !stays_inside {
                tabbing_back_out.set(false);
            }
        }));
        Some(listeners)
    });

    use_drop(move || {
        let _ = root_el.try_write().map(|mut slot| *slot = None);
    });

    let flow_off = mode == ToggleGroupMode::Multiple || !has_seg_class(&attributes);
    let root_tabindex = roving_focus.then_some(if tabbing_back_out() || focusable_count() == 0 {
        -1
    } else {
        0
    });

    let mut base = attributes!(div {
        role: mode.role(),
        dir: resolved_dir.as_str(),
        tabindex: root_tabindex,
        "data-orientation": roving_focus.then_some(orientation.map(ToggleGroupOrientation::name)).flatten(),
        "data-slot": "toggle-group",
        "data-part": "root",
        "data-togglegroup": mode.data_name(),
        "data-flow": flow_off.then_some("off"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            flow.call(event.clone());
            mount_root.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onfocus: move |event: FocusEvent| {
            if let Some(handler) = onfocus {
                handler.call(event);
            }
        },
        onfocusout: move |event: FocusEvent| {
            if let Some(handler) = onfocusout {
                handler.call(event);
            }
        },
        onmousedown: move |event: MouseEvent| {
            if let Some(handler) = onmousedown {
                handler.call(event);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event);
            }
        },
    });
    if roving_focus {
        base.push(style("outline", "none"));
    }

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Individual pressable option inside a [`ToggleGroup`].
#[component]
pub fn ToggleGroupItem(
    /// Value identifying this item within the group.
    #[props(into)]
    value: String,
    /// Disables this individual item.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Visual variant override (inherits the group's variant when omitted).
    variant: Option<ToggleVariant>,
    /// Render as another element, omitting default toggle styling and press motion.
    r#as: Option<AsChild>,
    /// Called when the item mounts, after internal motion and roving-focus registration.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Called when clicked, before toggling selection state.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Called on mousedown, before internal roving-focus tracking.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Called on focus, before internal roving-focus tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called on keydown, before internal arrow-key navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx: ToggleGroupContext = use_context();
    let item_id = crate::id::use_instance_uid();
    let morph = use_morph(MorphCategory::Buttons);
    let press = use_flow_press();

    let is_native = r#as.is_none();
    let is_disabled = (ctx.disabled)() || disabled();
    let blocked = move || *ctx.disabled.peek() || *disabled.peek();
    let current_mode = (ctx.mode)();
    let is_roving = (ctx.roving_focus)();
    let is_pressed = match current_mode {
        ToggleGroupMode::Single => {
            let cur = (ctx.single)();
            cur.as_ref() == Some(&value)
        }
        ToggleGroupMode::Multiple => (ctx.multiple)().iter().any(|v| v == &value),
    };
    let is_tab_stop = is_roving && !is_disabled && (ctx.current_tab_stop)() == Some(item_id);

    let mut counted = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let should_count = (ctx.roving_focus)() && !(ctx.disabled)() && !disabled();
        let was_counted = *counted.peek();
        if should_count && !was_counted {
            counted.set(true);
            let next = ctx.focusable_count.peek().saturating_add(1);
            ctx.focusable_count.set(next);
        } else if !should_count && was_counted {
            counted.set(false);
            let next = ctx.focusable_count.peek().saturating_sub(1);
            ctx.focusable_count.set(next);
        }
    });
    use_drop(move || {
        if *counted.peek() {
            let _ = ctx
                .focusable_count
                .try_write()
                .map(|mut c| *c = c.saturating_sub(1));
        }
    });

    let mut item_el = use_signal(|| None::<HtmlElement>);
    let mount_item = use_behaviour(move |el| {
        item_el.set(Some(el.clone()));
        ctx.item_els.write().push((item_id, el));
        struct Clear {
            item_id: usize,
            item_el: Signal<Option<HtmlElement>>,
            item_els: Signal<Vec<(usize, HtmlElement)>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.item_el.try_write().map(|mut slot| *slot = None);
                let _ = self
                    .item_els
                    .try_write()
                    .map(|mut els| els.retain(|(id, _)| *id != self.item_id));
            }
        }
        Some(Clear {
            item_id,
            item_el,
            item_els: ctx.item_els,
        })
    });

    let effective_variant = variant.unwrap_or_else(|| (ctx.variant)());
    let item_class = is_native.then_some(effective_variant.class());
    let click_value = value;
    let role = (current_mode == ToggleGroupMode::Single).then_some("radio");
    let aria_checked = (current_mode == ToggleGroupMode::Single).then_some(if is_pressed {
        "true"
    } else {
        "false"
    });
    let aria_pressed = (current_mode == ToggleGroupMode::Multiple).then_some(if is_pressed {
        "true"
    } else {
        "false"
    });

    let mut base = attributes!(button {
        class: item_class,
        role: role,
        tabindex: is_roving.then_some(if is_tab_stop { 0 } else { -1 }),
        "aria-checked": aria_checked,
        "aria-pressed": aria_pressed,
        "data-state": if is_pressed { "on" } else { "off" },
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": is_roving.then_some((ctx.orientation)().map(ToggleGroupOrientation::name)).flatten(),
        "data-radix-collection-item": is_roving.then_some(""),
        "data-slot": "toggle-group-item",
        "data-part": "item",
        onmounted: move |event: MountedEvent| {
            if is_native {
                morph.call(event.clone());
                press.call(event.clone());
            }
            mount_item.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onmousedown: move |event: MouseEvent| {
            if blocked() {
                event.prevent_default();
                return;
            }
            if let Some(handler) = onmousedown {
                handler.call(event.clone());
            }
            if *ctx.roving_focus.peek() && !is_mouse_default_prevented(&event) {
                ctx.current_tab_stop.set(Some(item_id));
            }
        },
        onclick: move |event: MouseEvent| {
            if blocked() {
                event.prevent_default();
                event.stop_propagation();
                return;
            }
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if !is_mouse_default_prevented(&event) {
                let currently_pressed = match *ctx.mode.peek() {
                    ToggleGroupMode::Single => {
                        let cur = ctx.single.peek();
                        cur.as_ref() == Some(&click_value)
                    }
                    ToggleGroupMode::Multiple => ctx.multiple.peek().iter().any(|v| v == &click_value),
                };
                ctx.toggle_value.call((click_value.clone(), !currently_pressed));
            }
        },
        onfocus: move |event: FocusEvent| {
            if blocked() { return; }
            if let Some(handler) = onfocus {
                handler.call(event.clone());
            }
            if !event.default_action_enabled() { return; }
            if *ctx.roving_focus.peek() {
                ctx.current_tab_stop.set(Some(item_id));
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if blocked() { return; }
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if !*ctx.roving_focus.peek() || is_key_default_prevented(&event) {
                return;
            }
            let key = event.key();
            let mods = event.modifiers();
            if key == Key::Tab && mods.shift() {
                ctx.tabbing_back_out.set(true);
                return;
            }
            if mods.alt() || mods.ctrl() || mods.meta() || mods.shift() {
                return;
            }
            let Some(kname) = key_name(&key) else {
                return;
            };
            if !BROWSER {
                return;
            }
            let (Some(root), Some(self_el)) = (ctx.root_el.peek().clone(), item_el.peek().clone())
            else {
                return;
            };
            let items = owned_items(&root);
            let Some(current) = items.iter().position(|el| el.is_same_node(Some(&self_el))) else {
                return;
            };
            let enabled: Vec<bool> = items.iter().map(|el| !is_item_disabled(el)).collect();
            let Some(next_idx) = next_item_index(
                current,
                &enabled,
                kname,
                *ctx.orientation.peek(),
                *ctx.dir.peek(),
                *ctx.roving_loop.peek(),
            ) else {
                return;
            };
            event.prevent_default();
            let target = &items[next_idx];
            if let Some((next_id, _)) = ctx
                .item_els
                .peek()
                .iter()
                .find(|(_, el)| el.is_same_node(Some(target)))
            {
                ctx.current_tab_stop.set(Some(*next_id));
            }
            let _ = target.focus();
        },
    });

    if is_native {
        base.extend(attributes!(button {
            r#type: "button",
            disabled: is_disabled,
        }));
    } else if is_disabled {
        base.extend(attributes!(button { tabindex: "-1" }));
    }

    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! {
            button { ..merged, {children} }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_navigation_respects_orientation_dir_loop_and_disabled() {
        let enabled = [true, false, true, true];

        assert_eq!(
            next_item_index(0, &enabled, "ArrowRight", None, Direction::Ltr, true),
            Some(2)
        );
        assert_eq!(
            next_item_index(0, &enabled, "ArrowLeft", None, Direction::Ltr, true),
            Some(3)
        );
        assert_eq!(
            next_item_index(0, &enabled, "ArrowLeft", None, Direction::Ltr, false),
            None
        );
        assert_eq!(
            next_item_index(
                0,
                &enabled,
                "ArrowRight",
                Some(ToggleGroupOrientation::Horizontal),
                Direction::Rtl,
                true
            ),
            Some(3)
        );
        assert_eq!(
            next_item_index(
                0,
                &enabled,
                "ArrowDown",
                Some(ToggleGroupOrientation::Horizontal),
                Direction::Ltr,
                true
            ),
            None
        );
        assert_eq!(
            next_item_index(
                0,
                &enabled,
                "ArrowRight",
                Some(ToggleGroupOrientation::Vertical),
                Direction::Ltr,
                true
            ),
            None
        );
        assert_eq!(
            next_item_index(
                2,
                &enabled,
                "ArrowDown",
                Some(ToggleGroupOrientation::Vertical),
                Direction::Ltr,
                true
            ),
            Some(3)
        );
        assert_eq!(
            next_item_index(3, &enabled, "Home", None, Direction::Ltr, false),
            Some(0)
        );
        assert_eq!(
            next_item_index(3, &enabled, "PageUp", None, Direction::Ltr, false),
            Some(0)
        );
        assert_eq!(
            next_item_index(0, &enabled, "End", None, Direction::Ltr, false),
            Some(3)
        );
        assert_eq!(
            next_item_index(0, &enabled, "PageDown", None, Direction::Ltr, false),
            Some(3)
        );
        assert_eq!(
            next_item_index(0, &[false, false], "ArrowRight", None, Direction::Ltr, true),
            None
        );
    }

    #[test]
    fn seg_class_matches_standalone_token_only() {
        let seg = attributes!(div {
            class: "foo v-seg bar"
        });
        assert!(has_seg_class(&seg));

        let prefix = attributes!(div {
            class: "v-segmented"
        });
        assert!(!has_seg_class(&prefix));

        let plain = attributes!(div { class: "custom" });
        assert!(!has_seg_class(&plain));
    }
}
