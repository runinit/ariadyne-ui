//! Tabbed interface that switches between related content panels with roving keyboard focus,
//! travelling flow selection paint, morphing triggers, and cross-fading managed panels.
//!
//! Exports [`Tabs`], [`TabsList`], [`TabsTrigger`], [`TabsContent`], [`TabsVariant`],
//! [`TabsOrientation`], and [`TabsActivationMode`].
//!
//! Per D5 and D6, this module uses `Controlled` directly rather than
//! wrapping `dioxus_primitives::tabs::Tabs`: the primitive emits Rust `bool` on `data-disabled`
//! (rendering `"false"` which still matches `[data-disabled]`), omits `aria-orientation` and
//! `data-orientation` on `TabsList` and `TabsTrigger`, omits `dir`, `activation_mode`,
//! `force_mount`, and `Home`/`End`/`PageUp`/`PageDown` direction handling, forces `hidden` on
//! inactive panels instead of `MotionPresence`/`MotionSurface`, and requires an explicit `index`
//! prop on every trigger and panel. Upstream Radix's `loop` prop on `TabsList` is named
//! `roving_loop` to match `dioxus_primitives::tabs` and avoid the Rust keyword.

use super::{Direction, resolve_direction, use_direction};
use super::{
    event_helpers::{is_key_default_prevented, is_mouse_default_prevented, is_self_key_event},
    presence::{MotionPresence, MotionSurface, PresencePreset},
};
use crate::{
    attributes::{Slot, merge, style},
    motion::{
        BROWSER, FlowKind, FlowOptions, MorphCategory,
        browser::dom::{self, Listener},
        use_behaviour, use_flow_group, use_morph,
    },
    surface::{
        SurfaceRole, SurfaceStyle, render_surface_face, surface_attributes, use_resolved_surface,
    },
};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use wasm_bindgen::JsCast;
use web_sys::{Event, FocusEvent as WebFocusEvent, HtmlElement, Node};

/// Visual appearance of a [`Tabs`] set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsVariant {
    /// Quiet beige pills at default control height with an ink active lozenge.
    #[default]
    Default,
    /// Compact quiet beige pills with an ink active lozenge.
    Pills,
    /// Reading-size labels on a ruled baseline with a travelling pink marker.
    Underline,
    /// Quiet labels with a travelling beige lens.
    Lenses,
    /// Paper sheet tabs attached to the top edge of the active panel.
    Notebook,
    /// Vertical section index alongside the panel.
    Rail,
}

impl TabsVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Pills => "pills",
            Self::Underline => "underline",
            Self::Lenses => "lenses",
            Self::Notebook => "notebook",
            Self::Rail => "rail",
        }
    }

    fn list_class(self) -> &'static str {
        match self {
            Self::Default => "v-tabs -pills -default",
            Self::Pills => "v-tabs -pills",
            Self::Underline => "v-tabs -underline",
            Self::Lenses => "v-tabs -lenses",
            Self::Notebook => "v-tabs -notebook",
            Self::Rail => "v-tabs -rail",
        }
    }
}

/// Layout and arrow-key navigation axis of a [`Tabs`] set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsOrientation {
    /// Horizontal tab row navigated with Left and Right arrows.
    #[default]
    Horizontal,
    /// Vertical tab column navigated with Up and Down arrows.
    Vertical,
}

impl TabsOrientation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Whether keyboard focus movement activates tabs immediately.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TabsActivationMode {
    /// Arrow keys, Home, and End move focus and immediately activate the tab.
    #[default]
    Automatic,
    /// Arrow keys, Home, and End only move focus; Space or Enter activates the tab.
    Manual,
}

#[derive(Clone, Copy)]
struct TabsContext {
    base_id: Memo<String>,
    variant: Memo<TabsVariant>,
    surface: Memo<Option<SurfaceStyle>>,
    value: Memo<String>,
    set_value: Callback<String>,
    orientation: Memo<TabsOrientation>,
    dir: Memo<Direction>,
    activation_mode: TabsActivationMode,
}

#[derive(Clone, Copy)]
struct TabsListContext {
    surface: Memo<Option<SurfaceStyle>>,
    roving_loop: bool,
    list_el: Signal<Option<HtmlElement>>,
    trigger_els: Signal<Vec<(usize, HtmlElement)>>,
    current_tab_stop: Signal<Option<usize>>,
    tabbing_back_out: Signal<bool>,
    focusable_count: Signal<usize>,
}

fn state_str(active: bool) -> &'static str {
    if active { "active" } else { "inactive" }
}

fn make_trigger_id(base_id: &str, value: &str) -> String {
    format!("{base_id}-trigger-{value}")
}

fn make_content_id(base_id: &str, value: &str) -> String {
    format!("{base_id}-content-{value}")
}

/// Resolves the effective tab orientation, switching stacked rail tabs to horizontal on narrow viewports.
fn resolve_tabs_orientation(
    variant: TabsVariant,
    explicit: TabsOrientation,
    narrow_rail: bool,
) -> TabsOrientation {
    if variant == TabsVariant::Rail && narrow_rail {
        TabsOrientation::Horizontal
    } else {
        explicit
    }
}

/// Computes the next enabled tab index for a keyboard navigation event.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn next_tab_index(
    current: usize,
    enabled: &[bool],
    key: &str,
    orientation: TabsOrientation,
    dir: Direction,
    roving_loop: bool,
) -> Option<usize> {
    if enabled.is_empty() {
        return None;
    }
    let rtl = dir == Direction::Rtl;
    let step: isize = match key {
        "Home" | "PageUp" => return enabled.iter().position(|&on| on),
        "End" | "PageDown" => return enabled.iter().rposition(|&on| on),
        "ArrowDown" if orientation == TabsOrientation::Vertical => 1,
        "ArrowUp" if orientation == TabsOrientation::Vertical => -1,
        "ArrowRight" if orientation == TabsOrientation::Horizontal => {
            if rtl {
                -1
            } else {
                1
            }
        }
        "ArrowLeft" if orientation == TabsOrientation::Horizontal => {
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

fn owned_triggers(list: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(nodes) = list.query_selector_all(r#"[data-slot="tabs-trigger"]"#) else {
        return Vec::new();
    };
    let mut triggers = Vec::with_capacity(nodes.length() as usize);
    for idx in 0..nodes.length() {
        let Some(node) = nodes.item(idx) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let owned = el
            .closest(r#"[data-slot="tabs-list"]"#)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(list)));
        if owned {
            triggers.push(el);
        }
    }
    triggers
}

fn is_trigger_disabled(el: &HtmlElement) -> bool {
    el.has_attribute("disabled") || el.has_attribute("data-disabled")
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

/// Coordinates a [`TabsList`], its [`TabsTrigger`] buttons, and matching [`TabsContent`] panels.
#[component]
pub fn Tabs(
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Controlled value of the active tab.
    #[props(default, into)]
    value: crate::Controlled<String>,
    /// Initial active tab value when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called when the user selects a different tab.
    #[props(default)]
    on_value_change: Callback<String>,
    /// Visual appearance inherited by [`TabsList`] unless overridden there.
    #[props(default)]
    variant: TabsVariant,
    /// Layout and arrow-key orientation.
    #[props(default)]
    orientation: TabsOrientation,
    /// Horizontal reading direction for Left/Right arrow navigation.
    #[props(default)]
    dir: Option<Direction>,
    /// Whether focusing a tab with the keyboard selects it immediately.
    #[props(default)]
    activation_mode: TabsActivationMode,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let resolved_dir = resolve_direction(dir, use_direction());
    let dir = use_memo(use_reactive(&resolved_dir, |dir| dir));
    let base_id = crate::id::use_instance_id("cojeev-tabs");
    let base_id = use_memo(move || base_id.clone());
    let (selected, set_selected) = crate::controlled::use_controlled_state(
        value,
        default_value.unwrap_or_default(),
        on_value_change,
    );
    let set_value = use_callback(move |next: String| {
        if *selected.peek() != next {
            set_selected.call(next);
        }
    });
    let mut narrow_rail = use_signal(|| false);
    let sync_narrow_rail = use_callback(move |next: bool| {
        if narrow_rail.try_read().is_ok_and(|cur| *cur != next) {
            let _ = narrow_rail.try_write().map(|mut cur| *cur = next);
        }
    });
    let mut narrow_listener = use_hook(|| CopyValue::new(None::<Listener>));
    // Sync effective orientation with the <=480px stacked horizontal Rail stylesheet rule after mount.
    use_effect(move || {
        narrow_listener.set(None);
        if !BROWSER {
            return;
        }
        let Some(query) = dom::media("(max-width: 480px)") else {
            return;
        };
        sync_narrow_rail.call(query.matches());
        let listener = dom::listen(&query, "change", move |_: Event| {
            let matches = dom::media("(max-width: 480px)").is_some_and(|m| m.matches());
            sync_narrow_rail.call(matches);
        });
        narrow_listener.set(Some(listener));
    });
    use_drop(move || {
        let _ = narrow_listener.try_write().map(|mut slot| *slot = None);
    });
    let effective_orientation = use_memo(use_reactive(
        (&variant, &orientation),
        move |(variant, orientation)| resolve_tabs_orientation(variant, orientation, narrow_rail()),
    ));

    let surface = use_resolved_surface(surface, None, SurfaceRole::Action);
    let surface = use_memo(use_reactive(&surface, |surface| surface));
    let root_variant = use_memo(use_reactive(&variant, |variant| variant));
    use_context_provider(|| TabsContext {
        surface,
        base_id,
        variant: root_variant,
        value: selected,
        set_value,
        orientation: effective_orientation,
        dir,
        activation_mode,
    });

    let base = attributes!(div {
        class: "v-tabs-root",
        dir: resolved_dir.as_str(),
        "data-slot": "tabs",
        "data-tabs-appearance": variant.as_str(),
        "data-orientation": effective_orientation().as_str(),
    });

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Container holding [`TabsTrigger`] buttons with roving keyboard focus and travelling flow paint.
#[component]
pub fn TabsList(
    /// Optional visual variant overriding the enclosing [`Tabs`] variant.
    variant: Option<TabsVariant>,
    /// Whether arrow navigation wraps from the last enabled tab back to the first.
    #[props(default = true)]
    roving_loop: bool,
    /// Optional mounted handler forwarded alongside internal flow and focus setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional mousedown handler forwarded alongside click-focus tracking.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside roving entry focus.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional focusout handler forwarded alongside tab-out reset.
    onfocusout: Option<EventHandler<FocusEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<TabsContext>();
    let resolved = variant.unwrap_or_else(|| (ctx.variant)());
    // A list can override the root variant. Its underline and triggers share one decision.
    let surface = use_memo(use_reactive(&resolved, move |variant| {
        (ctx.surface)().filter(|_| variant != TabsVariant::Underline)
    }));

    let mut list_el = use_signal(|| None::<HtmlElement>);
    let trigger_els = use_signal(Vec::<(usize, HtmlElement)>::new);
    let current_tab_stop = use_signal(|| None::<usize>);
    let mut tabbing_back_out = use_signal(|| false);
    let focusable_count = use_signal(|| 0usize);
    let mut is_click_focus = use_signal(|| false);

    use_context_provider(|| TabsListContext {
        surface,
        roving_loop,
        list_el,
        trigger_els,
        current_tab_stop,
        tabbing_back_out,
        focusable_count,
    });

    let flow = use_flow_group(FlowOptions {
        kind: Some(if resolved == TabsVariant::Underline {
            FlowKind::Bar
        } else {
            FlowKind::Pill
        }),
        items: Some(r#"[data-slot="tabs-trigger"]"#),
        active: Some(r#"[aria-selected="true"]"#),
    });

    let mount_list = use_behaviour(move |el| -> Option<Vec<Listener>> {
        list_el.set(Some(el.clone()));
        let mut listeners = Vec::with_capacity(4);
        listeners.push(dom::listen(&el, "mousedown", move |_: Event| {
            is_click_focus.set(true);
        }));
        let child_root = el.clone();
        // Native `focus` does not bubble; clear `is_click_focus` when focus lands on a child trigger.
        listeners.push(dom::listen(&el, "focusin", move |event: WebFocusEvent| {
            let is_self = event
                .target()
                .and_then(|t| t.dyn_into::<Node>().ok())
                .is_some_and(|n| n.is_same_node(Some(child_root.as_ref())));
            if !is_self {
                is_click_focus.set(false);
            }
        }));
        let focus_root = el.clone();
        // Handle entry focus on non-bubbling `focus` so `target.focus()` cannot re-enter this closure.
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
            let triggers: Vec<HtmlElement> = owned_triggers(&focus_root)
                .into_iter()
                .filter(|t| !is_trigger_disabled(t))
                .collect();
            let active = triggers
                .iter()
                .find(|t| t.get_attribute("aria-selected").as_deref() == Some("true"));
            let tab_stop = current_tab_stop.peek().and_then(|stop| {
                let els = trigger_els.peek();
                let stop_el = els.iter().find(|(id, _)| *id == stop).map(|(_, el)| el)?;
                triggers.iter().find(|t| t.is_same_node(Some(stop_el)))
            });
            if let Some(target) = active.or(tab_stop).or_else(|| triggers.first()) {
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

    use_drop(move || {
        let _ = list_el.try_write().map(|mut slot| *slot = None);
    });

    let list_tabindex = if tabbing_back_out() || focusable_count() == 0 {
        -1
    } else {
        0
    };
    let mut base = attributes!(div {
        role: "tablist",
        class: resolved.list_class(),
        tabindex: list_tabindex,
        aria_orientation: (ctx.orientation)().as_str(),
        "data-slot": "tabs-list",
        "data-part": "root",
        "data-flow-group": "",
        "data-orientation": (ctx.orientation)().as_str(),
        onmounted: move |event: MountedEvent| {
            flow.call(event.clone());
            mount_list.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onmousedown: move |event: MouseEvent| {
            if let Some(handler) = onmousedown {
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
    });
    base.push(style("outline", "none"));
    base.extend(surface_attributes(surface(), SurfaceRole::Action));

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

fn allow_focus(
    disabled: ReadSignal<bool>,
    handler: Option<EventHandler<FocusEvent>>,
    event: FocusEvent,
) -> bool {
    if *disabled.peek() {
        return false;
    }
    if let Some(handler) = handler {
        handler.call(event.clone());
    }
    event.default_action_enabled()
}

/// Interactive tab button that selects its matching [`TabsContent`] panel.
#[component]
pub fn TabsTrigger(
    /// Value matching the corresponding [`TabsContent`].
    #[props(into)]
    value: String,
    /// Disables selection and skips this trigger during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional mounted handler forwarded alongside morph and focus registration.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional mousedown handler forwarded alongside primary-button activation.
    onmousedown: Option<EventHandler<MouseEvent>>,
    /// Optional click handler forwarded alongside programmatic click activation.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside roving focus and automatic activation.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded alongside arrow/Home/End/Enter/Space navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<TabsContext>();
    let mut list_ctx = use_context::<TabsListContext>();
    let item_id = crate::id::use_instance_uid();

    let morph = use_morph(MorphCategory::Nav);
    let mut button_el = use_signal(|| None::<HtmlElement>);

    let mut counted = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let should_count = !disabled();
        let was_counted = *counted.peek();
        if should_count && !was_counted {
            counted.set(true);
            let next = list_ctx.focusable_count.peek().saturating_add(1);
            list_ctx.focusable_count.set(next);
        } else if !should_count && was_counted {
            counted.set(false);
            let next = list_ctx.focusable_count.peek().saturating_sub(1);
            list_ctx.focusable_count.set(next);
        }
    });
    use_drop(move || {
        if *counted.peek() {
            let _ = list_ctx
                .focusable_count
                .try_write()
                .map(|mut c| *c = c.saturating_sub(1));
        }
    });

    let mount_item = use_behaviour(move |el| {
        button_el.set(Some(el.clone()));
        list_ctx.trigger_els.write().push((item_id, el));
        struct Clear {
            item_id: usize,
            button_el: Signal<Option<HtmlElement>>,
            trigger_els: Signal<Vec<(usize, HtmlElement)>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.button_el.try_write().map(|mut slot| *slot = None);
                let _ = self
                    .trigger_els
                    .try_write()
                    .map(|mut els| els.retain(|(id, _)| *id != self.item_id));
            }
        }
        Clear {
            item_id,
            button_el,
            trigger_els: list_ctx.trigger_els,
        }
    });

    let surface = (list_ctx.surface)();
    let has_cut_face = surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let is_disabled = disabled();
    let is_selected = (ctx.value)() == value;
    let is_tab_stop = !is_disabled && (list_ctx.current_tab_stop)() == Some(item_id);
    let base_id = (ctx.base_id)();
    let trigger_id = make_trigger_id(&base_id, &value);
    let content_id = make_content_id(&base_id, &value);

    let down_value = value.clone();
    let click_value = value.clone();
    let focus_value = value.clone();
    let key_value = value;

    let base = attributes!(button {
        r#type: "button",
        role: "tab",
        id: trigger_id,
        class: "v-tab",
        tabindex: if is_tab_stop { 0 } else { -1 },
        disabled: is_disabled,
        aria_selected: if is_selected { "true" } else { "false" },
        aria_controls: content_id,
        "data-slot": "tabs-trigger",
        "data-part": "trigger",
        "data-state": state_str(is_selected),
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": (ctx.orientation)().as_str(),
        "data-radix-collection-item": "",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_item.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onmousedown: move |event: MouseEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onmousedown {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) {
                return;
            }
            let primary = event.trigger_button() == Some(MouseButton::Primary);
            if primary && !event.modifiers().ctrl() {
                list_ctx.current_tab_stop.set(Some(item_id));
                ctx.set_value.call(down_value.clone());
            } else {
                event.prevent_default();
            }
        },
        onclick: move |event: MouseEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) {
                return;
            }
            list_ctx.current_tab_stop.set(Some(item_id));
            ctx.set_value.call(click_value.clone());
        },
        onfocus: move |event: FocusEvent| {
            if !allow_focus(disabled, onfocus, event) { return; }
            list_ctx.current_tab_stop.set(Some(item_id));
            if ctx.activation_mode == TabsActivationMode::Automatic
                && *ctx.value.peek() != focus_value
            {
                ctx.set_value.call(focus_value.clone());
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) {
                return;
            }
            let key = event.key();
            if key == Key::Tab && event.modifiers().shift() {
                list_ctx.tabbing_back_out.set(true);
                return;
            }
            if !is_self_key_event(&event, button_el.peek().as_ref()) {
                return;
            }
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                ctx.set_value.call(key_value.clone());
                return;
            }
            let Some(name) = key_name(&key) else {
                return;
            };
            if event.modifiers().intersects(
                Modifiers::ALT | Modifiers::CONTROL | Modifiers::META | Modifiers::SHIFT,
            ) {
                return;
            }
            let list_guard = list_ctx.list_el.peek();
            let self_guard = button_el.peek();
            let (Some(list), Some(self_el)) = (list_guard.as_ref(), self_guard.as_ref()) else {
                return;
            };
            let triggers = owned_triggers(list);
            let Some(current) = triggers
                .iter()
                .position(|el| el.is_same_node(Some(self_el)))
            else {
                return;
            };
            let enabled: Vec<bool> = triggers.iter().map(|el| !is_trigger_disabled(el)).collect();
            if let Some(target_idx) = next_tab_index(
                current,
                &enabled,
                name,
                *ctx.orientation.peek(),
                *ctx.dir.peek(),
                list_ctx.roving_loop,
            ) {
                event.prevent_default();
                if let Some(target) = triggers.get(target_idx) {
                    let _ = target.focus();
                }
            }
        },
    });

    rsx! {
        button { ..merge(vec![base, surface_attributes(surface, SurfaceRole::Action), attributes]),
            {render_surface_face(has_cut_face)}
            {children}
        }
    }
}

/// Content panel associated with a [`TabsTrigger`] of the same `value`.
///
/// By default, panels are wrapped in [`MotionPresence`] and [`MotionSurface`] with
/// [`PresencePreset::Fade`] so entering and exiting content cross-fade in one grid cell.
/// Pass `force_mount: true` to keep the panel permanently mounted under caller control.
#[component]
pub fn TabsContent(
    /// Value matching the corresponding [`TabsTrigger`].
    #[props(into)]
    value: String,
    /// When `true`, skips managed presence/cross-fade and keeps the panel mounted.
    #[props(default)]
    force_mount: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<TabsContext>();
    let selected = use_memo(use_reactive((&value,), move |(v,)| (ctx.value)() == v));
    let base_id = (ctx.base_id)();
    let trigger_id = make_trigger_id(&base_id, &value);
    let content_id = make_content_id(&base_id, &value);
    let is_selected = selected();

    let base = attributes!(div {
        id: content_id,
        role: "tabpanel",
        tabindex: "0",
        aria_labelledby: trigger_id,
        "data-slot": "tabs-content",
        "data-part": "content",
        "data-state": state_str(is_selected),
        "data-orientation": (ctx.orientation)().as_str(),
        "data-tabs-managed": (!force_mount).then_some("true"),
    });
    let merged = merge(vec![base, attributes]);

    let render_panel = use_callback(|slot: Slot| {
        rsx! { div { ..slot.attributes, {slot.children} } }
    });

    if force_mount {
        return rsx! {
            div { ..merged, {children} }
        };
    }

    rsx! {
        MotionPresence {
            present: selected,
            MotionSurface {
                preset: PresencePreset::Fade,
                r#as: render_panel,
                attributes: merged,
                {children}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_blocks_the_caller_and_prevent_default_vetoes_activation() {
        struct Focus;
        impl dioxus::html::HasFocusData for Focus {
            fn as_any(&self) -> &dyn std::any::Any {
                self
            }
        }
        let mut dom = VirtualDom::new(|| {
            let disabled = use_signal(|| true);
            let mut calls = use_signal(|| 0);
            let veto = use_callback(move |event: FocusEvent| {
                calls += 1;
                event.prevent_default();
            });
            provide_context((disabled, calls, veto));
            rsx! {}
        });
        dom.rebuild_in_place();
        type Controls = (Signal<bool>, Signal<i32>, Callback<FocusEvent>);
        let (mut disabled, calls, veto) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
        dom.in_scope(ScopeId::APP, || {
            let disabled_read = ReadSignal::from(disabled);
            let event = || FocusEvent::new(std::rc::Rc::new(FocusData::new(Focus)), true);
            assert!(!allow_focus(disabled_read, Some(veto), event()));
            assert_eq!(calls(), 0);
            disabled.set(false);
            assert!(!allow_focus(disabled_read, Some(veto), event()));
            assert_eq!(calls(), 1);
            assert!(allow_focus(disabled_read, None, event()));
        });
    }

    #[test]
    fn horizontal_navigation_skips_disabled_and_loops() {
        let enabled = [true, false, true, true];
        assert_eq!(
            next_tab_index(
                0,
                &enabled,
                "ArrowRight",
                TabsOrientation::Horizontal,
                Direction::Ltr,
                true
            ),
            Some(2)
        );
        assert_eq!(
            next_tab_index(
                3,
                &enabled,
                "ArrowRight",
                TabsOrientation::Horizontal,
                Direction::Ltr,
                true
            ),
            Some(0)
        );
        assert_eq!(
            next_tab_index(
                3,
                &enabled,
                "ArrowRight",
                TabsOrientation::Horizontal,
                Direction::Ltr,
                false
            ),
            None
        );
        assert_eq!(
            next_tab_index(
                0,
                &enabled,
                "ArrowLeft",
                TabsOrientation::Horizontal,
                Direction::Ltr,
                true
            ),
            Some(3)
        );
        assert_eq!(
            next_tab_index(
                0,
                &enabled,
                "ArrowRight",
                TabsOrientation::Horizontal,
                Direction::Rtl,
                true
            ),
            Some(3)
        );
        assert_eq!(
            next_tab_index(
                0,
                &enabled,
                "ArrowLeft",
                TabsOrientation::Horizontal,
                Direction::Rtl,
                true
            ),
            Some(2)
        );
    }

    #[test]
    fn vertical_navigation_and_home_end_ignore_other_axis() {
        let enabled = [false, true, false, true, false];
        assert_eq!(
            next_tab_index(
                1,
                &enabled,
                "ArrowDown",
                TabsOrientation::Vertical,
                Direction::Ltr,
                true
            ),
            Some(3)
        );
        assert_eq!(
            next_tab_index(
                1,
                &enabled,
                "ArrowUp",
                TabsOrientation::Vertical,
                Direction::Ltr,
                true
            ),
            Some(3)
        );
        assert_eq!(
            next_tab_index(
                1,
                &enabled,
                "ArrowRight",
                TabsOrientation::Vertical,
                Direction::Ltr,
                true
            ),
            None
        );
        assert_eq!(
            next_tab_index(
                1,
                &enabled,
                "ArrowDown",
                TabsOrientation::Horizontal,
                Direction::Ltr,
                true
            ),
            None
        );
        assert_eq!(
            next_tab_index(
                3,
                &enabled,
                "Home",
                TabsOrientation::Horizontal,
                Direction::Ltr,
                false
            ),
            Some(1)
        );
        assert_eq!(
            next_tab_index(
                1,
                &enabled,
                "End",
                TabsOrientation::Vertical,
                Direction::Ltr,
                false
            ),
            Some(3)
        );
    }

    #[test]
    fn resolves_orientation_for_narrow_stacked_rail() {
        assert_eq!(
            resolve_tabs_orientation(TabsVariant::Rail, TabsOrientation::Vertical, true),
            TabsOrientation::Horizontal
        );
        assert_eq!(
            resolve_tabs_orientation(TabsVariant::Rail, TabsOrientation::Vertical, false),
            TabsOrientation::Vertical
        );
        assert_eq!(
            resolve_tabs_orientation(TabsVariant::Rail, TabsOrientation::Horizontal, false),
            TabsOrientation::Horizontal
        );
        assert_eq!(
            resolve_tabs_orientation(TabsVariant::Pills, TabsOrientation::Vertical, true),
            TabsOrientation::Vertical
        );
        assert_eq!(
            resolve_tabs_orientation(TabsVariant::Underline, TabsOrientation::Vertical, true),
            TabsOrientation::Vertical
        );
    }
}
