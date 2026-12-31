//! Single-choice radio group with roving keyboard focus, organic selector glyphs, and flow motion.
//!
//! Exports [`RadioGroup`], [`RadioGroupItem`], [`RadioGroupBody`], [`RadioGroupAppearance`],
//! and [`RadioGroupOrientation`]. Re-exports [`SelectorShape`],
//! [`SelectorTone`], [`SelectorSize`], and [`SelectorIndicator`] from `selector`.
//!
//! Per D5 and D6, this module uses `Controlled` directly rather than
//! wrapping `dioxus_primitives::radio_group::RadioGroup`: the primitive emits Rust `bool` on
//! `data-disabled` (which renders `"false"` and still matches `[data-disabled]`), omits selection
//! on `Home`/`End`, restricts arrow axes when no orientation is specified, and requires an explicit
//! `index` prop on every item. Upstream Radix's `loop` prop is named `roving_loop` to match
//! `dioxus_primitives::radio_group` and avoid the Rust keyword.

pub use super::button::ControlRadius;
use super::event_helpers::{is_key_default_prevented, is_mouse_default_prevented};
use super::selector::{SelectorGlyph, SelectorKind, SelectorState, selector_styles};
pub use super::selector::{SelectorIndicator, SelectorShape, SelectorSize, SelectorTone};
use super::{Direction, resolve_direction, use_direction};
use crate::{
    attributes::{merge, style},
    motion::{
        BROWSER, FlowOptions,
        browser::dom::{self, Listener},
        use_behaviour, use_flow_group,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use wasm_bindgen::JsCast;
use web_sys::{Event, FocusEvent as WebFocusEvent, HtmlElement, HtmlInputElement, Node};

/// Layout composition for a [`RadioGroup`] or individual [`RadioGroupItem`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RadioGroupAppearance {
    /// Full-width bottom-ruled list row.
    Row,
    /// Bordered card surface.
    Card,
    /// Compact pill chip.
    Chip,
}

impl RadioGroupAppearance {
    fn name(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Card => "card",
            Self::Chip => "chip",
        }
    }
}

/// Arrow-key orientation of a [`RadioGroup`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RadioGroupOrientation {
    /// Left and right arrows navigate items.
    Horizontal,
    /// Up and down arrows navigate items.
    Vertical,
}

impl RadioGroupOrientation {
    fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct RadioGroupStyle {
    appearance: Option<RadioGroupAppearance>,
    pictographic: bool,
    shape: SelectorShape,
    tone: SelectorTone,
    size: Option<SelectorSize>,
    indicator: SelectorIndicator,
    show_indicator: bool,
}

#[derive(Clone, Copy)]
struct RadioGroupContext {
    style: Memo<RadioGroupStyle>,
    disabled: ReadSignal<bool>,
    required: Memo<bool>,
    name: Signal<Option<String>>,
    form: Signal<Option<String>>,
    in_form: Memo<bool>,
    orientation: Memo<Option<RadioGroupOrientation>>,
    dir: Memo<Direction>,
    roving_loop: Memo<bool>,
    selected: Memo<Option<String>>,
    select_value: Callback<String>,
    root_el: Signal<Option<HtmlElement>>,
    item_els: Signal<Vec<(usize, HtmlElement)>>,
    current_tab_stop: Signal<Option<usize>>,
    tabbing_back_out: Signal<bool>,
    focusable_count: Signal<usize>,
}

/// Computes the next enabled radio index for a keyboard navigation event.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn next_radio_index(
    current: usize,
    enabled: &[bool],
    key: &str,
    orientation: Option<RadioGroupOrientation>,
    dir: Direction,
    roving_loop: bool,
) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let horizontal_ok = orientation != Some(RadioGroupOrientation::Vertical);
    let vertical_ok = orientation != Some(RadioGroupOrientation::Horizontal);
    let rtl = dir == Direction::Rtl;
    let step: isize = match key {
        "Home" => return enabled.iter().position(|&is_on| is_on),
        "End" => return enabled.iter().rposition(|&is_on| is_on),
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

fn owned_radios(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(r#"[role="radio"]"#) else {
        return Vec::new();
    };
    let mut radios = Vec::with_capacity(list.length() as usize);
    for idx in 0..list.length() {
        let Some(node) = list.item(idx) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let owned = el
            .closest(r#"[data-slot="radio-group"]"#)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(root)));
        if owned {
            radios.push(el);
        }
    }
    radios
}

fn is_radio_disabled(el: &HtmlElement) -> bool {
    el.has_attribute("disabled") || el.has_attribute("data-disabled")
}

fn key_name(key: &Key) -> Option<&'static str> {
    match key {
        Key::Home => Some("Home"),
        Key::End => Some("End"),
        Key::ArrowUp => Some("ArrowUp"),
        Key::ArrowDown => Some("ArrowDown"),
        Key::ArrowLeft => Some("ArrowLeft"),
        Key::ArrowRight => Some("ArrowRight"),
        _ => None,
    }
}

/// Group of mutually exclusive [`RadioGroupItem`] choices.
#[component]
pub fn RadioGroup(
    /// Controlled selected value.
    #[props(default, into)]
    value: crate::Controlled<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called when the user selects a different option.
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    /// Disables the entire group and every item within it.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Marks selection as required for form validation.
    #[props(default)]
    required: bool,
    /// Field name used when rendered inside a `<form>`.
    #[props(default, into)]
    name: Option<String>,
    /// External `<form>` element ID to associate with.
    #[props(default, into)]
    form: Option<String>,
    /// Optional arrow-key axis restriction. When omitted, both vertical and horizontal arrows work.
    orientation: Option<RadioGroupOrientation>,
    /// Horizontal reading direction for left/right arrow keys.
    #[props(default)]
    dir: Option<Direction>,
    /// Whether arrow navigation wraps from the last option back to the first.
    #[props(default = true)]
    roving_loop: bool,
    /// Enables the icon-tile layout with a travelling flow surface.
    #[props(default)]
    pictographic: bool,
    /// Default silhouette for item indicators.
    #[props(default)]
    shape: SelectorShape,
    /// Default accent colour for item indicators.
    #[props(default)]
    tone: SelectorTone,
    /// Default indicator size (defaults to 16px in pictographic mode, 28px otherwise).
    size: Option<SelectorSize>,
    /// Default inner mark for selected items.
    #[props(default)]
    indicator: SelectorIndicator,
    /// Whether selected items draw their inner mark.
    #[props(default = true)]
    show_indicator: bool,
    /// Shared composition layout (`row`, `card`, or `chip`). Overrides `pictographic`.
    appearance: Option<RadioGroupAppearance>,
    /// Corner radius override inherited by items.
    radius: Option<ControlRadius>,
    /// Optional focus handler forwarded alongside internal roving-focus handling.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional focusout handler forwarded alongside internal roving-focus handling.
    onfocusout: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded on the group root.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Optional pointerdown handler forwarded on the group root.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let resolved_dir = resolve_direction(dir, use_direction());
    let dir = use_memo(use_reactive(&resolved_dir, |dir| dir));
    let pictographic_group = pictographic && appearance.is_none();
    let group_style = RadioGroupStyle {
        appearance,
        pictographic: pictographic_group,
        shape,
        tone,
        size,
        indicator,
        show_indicator,
    };
    let style_memo = use_memo(use_reactive(&group_style, |s| s));
    let required_memo = use_memo(use_reactive(&required, |r| r));
    let orientation_memo = use_memo(use_reactive(&orientation, |o| o));
    let roving_loop_memo = use_memo(use_reactive(&roving_loop, |l| l));
    let (selected, set_selected, reset) =
        crate::controlled::use_controlled_resettable(value, default_value, on_value_change);
    let select_value = use_callback(move |next: String| {
        if *disabled.peek() {
            return;
        }
        if selected.peek().as_deref() == Some(next.as_str()) {
            return;
        }
        set_selected.call(Some(next));
    });

    let mut name_sig = use_signal(|| name.clone());
    let mut form_sig = use_signal(|| form.clone());
    if *name_sig.peek() != name {
        name_sig.set(name.clone());
    }
    if *form_sig.peek() != form {
        form_sig.set(form.clone());
    }

    let mut root_el = use_signal(|| None::<HtmlElement>);
    crate::form::use_form_reset(root_el.into(), form, reset);
    let in_form = use_memo(move || {
        form_sig().is_some()
            || root_el().is_some_and(|el| crate::form::resolve_associated_form(&el, None).is_some())
    });
    let item_els = use_signal(Vec::<(usize, HtmlElement)>::new);
    let current_tab_stop = use_signal(|| None::<usize>);
    let mut tabbing_back_out = use_signal(|| false);
    let focusable_count = use_signal(|| 0usize);
    let mut is_click_focus = use_signal(|| false);

    use_context_provider(|| RadioGroupContext {
        style: style_memo,
        disabled,
        required: required_memo,
        name: name_sig,
        form: form_sig,
        in_form,
        orientation: orientation_memo,
        dir,
        roving_loop: roving_loop_memo,
        selected,
        select_value,
        root_el,
        item_els,
        current_tab_stop,
        tabbing_back_out,
        focusable_count,
    });

    let flow = use_flow_group(FlowOptions {
        kind: None,
        items: Some(r#"[data-slot="radio-group-item"]"#),
        active: Some(r#"[data-state="checked"]"#),
    });

    let mount_root = use_behaviour(move |el| -> Option<Vec<Listener>> {
        root_el.set(Some(el.clone()));
        let mut listeners = Vec::with_capacity(3);
        let focus_root = el.clone();
        listeners.push(dom::listen(&el, "mousedown", move |event: Event| {
            // Child clicks bubble, but their focus never reaches the root's focus listener.
            is_click_focus.set(event.target() == event.current_target());
        }));
        listeners.push(dom::listen(&el, "focus", move |event: WebFocusEvent| {
            let is_self = event
                .target()
                .and_then(|t| t.dyn_into::<Node>().ok())
                .is_some_and(|n| n.is_same_node(Some(focus_root.as_ref())));
            let click_focus = *is_click_focus.peek();
            is_click_focus.set(false);
            if !is_self || click_focus || *tabbing_back_out.peek() {
                return;
            }
            let radios: Vec<HtmlElement> = owned_radios(&focus_root)
                .into_iter()
                .filter(|r| !is_radio_disabled(r))
                .collect();
            let active = radios
                .iter()
                .find(|r| r.get_attribute("data-state").as_deref() == Some("checked"));
            let tab_stop = current_tab_stop.peek().and_then(|stop| {
                let els = item_els.peek();
                let stop_el = els.iter().find(|(id, _)| *id == stop).map(|(_, el)| el)?;
                radios.iter().find(|r| r.is_same_node(Some(stop_el)))
            });
            if let Some(target) = active.or(tab_stop).or_else(|| radios.first()) {
                let _ = target.focus();
            }
        }));
        let blur_root = el.clone();
        listeners.push(dom::listen(&el, "focusout", move |event: WebFocusEvent| {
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

    // Clear the mounted root ref if the group unmounts.
    use_drop(move || {
        let _ = root_el.try_write().map(|mut slot| *slot = None);
    });

    let class = if pictographic_group {
        "v-radios v-iradios"
    } else {
        "v-radios"
    };
    let root_tabindex = if tabbing_back_out() || focusable_count() == 0 {
        -1
    } else {
        0
    };
    let mut base = attributes!(div {
        role: "radiogroup",
        class: class,
        tabindex: root_tabindex,
        dir: resolved_dir.as_str(),
        "aria-required": if required { "true" } else { "false" },
        "aria-orientation": orientation.map(RadioGroupOrientation::name),
        "data-orientation": orientation.map(RadioGroupOrientation::name),
        "data-disabled": disabled().then_some("true"),
        "data-slot": "radio-group",
        "data-part": "root",
        "data-appearance": appearance.map(RadioGroupAppearance::name),
        "data-flow-group": pictographic_group.then_some(""),
        "data-flow": (!pictographic_group).then_some("off"),
        onmounted: move |event: MountedEvent| {
            flow.call(event.clone());
            mount_root.call(event);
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
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event);
            }
        },
        onpointerdown: move |event: PointerEvent| {
            if let Some(handler) = onpointerdown {
                handler.call(event);
            }
        },
    });
    base.push(style("outline", "none"));
    if let Some(radius) = radius {
        base.push(radius.style());
    }

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Selectable option inside a [`RadioGroup`].
#[component]
pub fn RadioGroupItem(
    /// Value emitted when this option is selected.
    #[props(into)]
    value: String,
    /// Disables this individual option.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional composition override (`row`, `card`, or `chip`).
    appearance: Option<RadioGroupAppearance>,
    /// Corner radius override.
    radius: Option<ControlRadius>,
    /// Optional pictographic tile mode override.
    pictographic: Option<bool>,
    /// Indicator silhouette override.
    shape: Option<SelectorShape>,
    /// Indicator accent colour override.
    tone: Option<SelectorTone>,
    /// Indicator size override.
    size: Option<SelectorSize>,
    /// Inner mark override.
    indicator: Option<SelectorIndicator>,
    /// Whether the inner mark is drawn when checked.
    show_indicator: Option<bool>,
    /// Optional click handler forwarded before internal selection.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs before changing the roving tab stop.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Optional keydown handler forwarded before internal arrow navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Optional focus handler forwarded before internal roving-focus tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx: RadioGroupContext = use_context();
    let item_id = crate::id::use_instance_uid();

    let is_disabled = (ctx.disabled)() || disabled();
    let blocked = move || *ctx.disabled.peek() || *disabled.peek();
    let group_style = (ctx.style)();
    let effective_appearance = appearance.or(group_style.appearance);
    let icon = effective_appearance.is_none() && pictographic.unwrap_or(group_style.pictographic);
    let selected_shape = shape.unwrap_or(group_style.shape);
    let selected_tone = tone.unwrap_or(group_style.tone);
    let effective_size = size.or(group_style.size).unwrap_or(if icon {
        SelectorSize::Px(16.0)
    } else {
        SelectorSize::Default
    });
    let effective_indicator = indicator.unwrap_or(group_style.indicator);
    let effective_show_indicator = show_indicator.unwrap_or(group_style.show_indicator);

    let item_value = value.clone();
    let checked = (ctx.selected)().as_deref() == Some(item_value.as_str());
    let is_tab_stop = !is_disabled && (ctx.current_tab_stop)() == Some(item_id);

    let mut counted = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let should_count = !(ctx.disabled)() && !disabled();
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

    let mut button_el = use_signal(|| None::<HtmlElement>);
    let mount_item = use_behaviour(move |el| {
        button_el.set(Some(el.clone()));
        ctx.item_els.write().push((item_id, el));
        struct Clear {
            item_id: usize,
            button_el: Signal<Option<HtmlElement>>,
            item_els: Signal<Vec<(usize, HtmlElement)>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.button_el.try_write().map(|mut slot| *slot = None);
                let _ = self
                    .item_els
                    .try_write()
                    .map(|mut els| els.retain(|(id, _)| *id != self.item_id));
            }
        }
        Some(Clear {
            item_id,
            button_el,
            item_els: ctx.item_els,
        })
    });

    let class = if icon { "v-iradio" } else { "v-radio" };
    let click_value = value.clone();
    let mut base = attributes!(button {
        r#type: "button",
        role: "radio",
        class: class,
        value: value.clone(),
        tabindex: if is_tab_stop { 0 } else { -1 },
        "aria-checked": if checked { "true" } else { "false" },
        "data-state": if checked { "checked" } else { "unchecked" },
        "data-orientation": (ctx.orientation)().map(RadioGroupOrientation::name),
        "data-disabled": is_disabled.then_some("true"),
        disabled: is_disabled,
        "data-radix-collection-item": "",
        "data-slot": "radio-group-item",
        "data-part": "item",
        "data-appearance": effective_appearance.map(RadioGroupAppearance::name),
        "data-selector-shape": selected_shape.name(),
        "data-pictographic": icon.then_some("true"),
        onmounted: move |event: MountedEvent| mount_item.call(event),
        onmousedown: move |event: MouseEvent| {
            if blocked() {
                event.prevent_default();
                return;
            }
            if let Some(handler) = onmousedown {
                handler.call(event.clone());
            }
            if !is_mouse_default_prevented(&event) {
                ctx.current_tab_stop.set(Some(item_id));
            }
        },
        onclick: move |event: MouseEvent| {
            if blocked() { return; }
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if !is_mouse_default_prevented(&event) {
                ctx.select_value.call(click_value.clone());
            }
        },
        onfocus: move |event: FocusEvent| {
            if blocked() { return; }
            if let Some(handler) = onfocus {
                handler.call(event.clone());
            }
            if !event.default_action_enabled() { return; }
            ctx.current_tab_stop.set(Some(item_id));
        },
        onkeydown: move |event: KeyboardEvent| {
            if blocked() { return; }
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) {
                return;
            }
            let key = event.key();
            let mods = event.modifiers();
            if key == Key::Enter {
                event.prevent_default();
                return;
            }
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
            let (Some(root), Some(self_el)) = (ctx.root_el.peek().clone(), button_el.peek().clone())
            else {
                return;
            };
            let radios = owned_radios(&root);
            let Some(current) = radios.iter().position(|el| el.is_same_node(Some(&self_el))) else {
                return;
            };
            let enabled: Vec<bool> = radios.iter().map(|el| !is_radio_disabled(el)).collect();
            let Some(next_idx) = next_radio_index(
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
            let target = &radios[next_idx];
            if let Some((next_id, _)) = ctx
                .item_els
                .peek()
                .iter()
                .find(|(_, el)| el.is_same_node(Some(target)))
            {
                ctx.current_tab_stop.set(Some(*next_id));
            }
            let _ = target.focus();
            if let Some(next_value) = target.get_attribute("value") {
                ctx.select_value.call(next_value);
            }
        },
    });
    base.extend(selector_styles(selected_tone, effective_size));
    if let Some(radius) = radius {
        base.push(radius.style());
    }

    let in_form = (ctx.in_form)();
    let form_name = (ctx.name)();
    let form_id = (ctx.form)();
    let mut bubble_input_el = use_signal(|| None::<HtmlInputElement>);
    let synced_bubble = bubble_input_el;
    use_effect(move || {
        if !BROWSER {
            return;
        }
        if let Some(input) = synced_bubble() {
            input.set_checked(checked);
        }
    });
    use_drop(move || {
        let _ = bubble_input_el.try_write().map(|mut slot| *slot = None);
    });

    rsx! {
        button { ..merge(vec![base, attributes]),
            span { "data-slot": "radio-group-indicator", "data-part": "indicator",
                SelectorGlyph {
                    shape: selected_shape,
                    tone: selected_tone,
                    state: if checked {
                        SelectorState::Checked
                    } else {
                        SelectorState::Unchecked
                    },
                    kind: SelectorKind::Radio,
                    disabled: is_disabled,
                    indicator: effective_indicator,
                    show_indicator: effective_show_indicator,
                }
            }
            {children}
        }
        if in_form {
            input {
                r#type: "radio",
                "aria-hidden": "true",
                tabindex: -1,
                name: form_name,
                form: form_id,
                value: value,
                required: (ctx.required)(),
                disabled: is_disabled,
                checked: checked,
                initial_checked: cfg!(target_arch = "wasm32").then_some(checked),
                style: "position:absolute;pointer-events:none;opacity:0;margin:0;width:0;height:0;transform:translateX(-100%)",
                onmounted: move |event: MountedEvent| {
                    if let Some(el) = event
                        .data()
                        .downcast::<web_sys::Element>()
                        .and_then(|el| el.dyn_ref::<HtmlInputElement>().cloned())
                    {
                        let mut sig = bubble_input_el;
                        sig.set(Some(el));
                    }
                },
            }
        }
    }
}

/// Structured label and description beside a [`RadioGroupItem`] indicator.
#[component]
pub fn RadioGroupBody(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-radio__body",
        "data-slot": "radio-group-body",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_choice_and_local_direction_override_inherited_defaults() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                crate::ui::DirectionProvider { dir: Direction::Rtl,
                    RadioGroup { name: "plan", form: "profile", value: None, default_value: "daily",
                        RadioGroupItem { value: "daily", "Daily" }
                    }
                    RadioGroup { dir: Direction::Ltr, default_value: "daily",
                        RadioGroupItem { value: "daily", "Daily" }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let (inherited, local) = html.split_once("dir=\"ltr\"").unwrap();
        assert!(
            inherited.contains("dir=\"rtl\"") && inherited.contains("aria-checked=\"false\""),
            "{html}"
        );
        assert!(
            inherited.contains("form=\"profile\"") && inherited.contains("name=\"plan\""),
            "{html}"
        );
        assert!(local.contains("aria-checked=\"true\""), "{html}");
    }

    #[test]
    fn arrow_navigation_skips_disabled_and_loops() {
        let enabled = [true, false, true];
        assert_eq!(
            next_radio_index(0, &enabled, "ArrowDown", None, Direction::Ltr, true),
            Some(2)
        );
        assert_eq!(
            next_radio_index(2, &enabled, "ArrowDown", None, Direction::Ltr, true),
            Some(0)
        );
        assert_eq!(
            next_radio_index(2, &enabled, "ArrowDown", None, Direction::Ltr, false),
            None
        );
        assert_eq!(
            next_radio_index(0, &enabled, "ArrowUp", None, Direction::Ltr, true),
            Some(2)
        );
    }

    #[test]
    fn orientation_and_rtl_govern_arrow_axes() {
        let enabled = [true, true, true];
        assert_eq!(
            next_radio_index(
                0,
                &enabled,
                "ArrowRight",
                Some(RadioGroupOrientation::Vertical),
                Direction::Ltr,
                true,
            ),
            None
        );
        assert_eq!(
            next_radio_index(
                0,
                &enabled,
                "ArrowDown",
                Some(RadioGroupOrientation::Horizontal),
                Direction::Ltr,
                true,
            ),
            None
        );
        assert_eq!(
            next_radio_index(
                0,
                &enabled,
                "ArrowRight",
                Some(RadioGroupOrientation::Horizontal),
                Direction::Rtl,
                true,
            ),
            Some(2)
        );
        assert_eq!(
            next_radio_index(
                0,
                &enabled,
                "ArrowLeft",
                Some(RadioGroupOrientation::Horizontal),
                Direction::Rtl,
                true,
            ),
            Some(1)
        );
    }

    #[test]
    fn home_and_end_pick_extreme_enabled_items() {
        let enabled = [false, true, true, false];
        assert_eq!(
            next_radio_index(2, &enabled, "Home", None, Direction::Ltr, false),
            Some(1)
        );
        assert_eq!(
            next_radio_index(1, &enabled, "End", None, Direction::Ltr, false),
            Some(2)
        );
        assert_eq!(
            next_radio_index(0, &[false, false], "Home", None, Direction::Ltr, true),
            None
        );
    }
}
