//! Horizontal application command bar with roving keyboard focus, hover menu switching,
//! nested submenus, checkbox and radio items, scroll containment, and flow/morph motion.
//!
//! Exports [`Menubar`], [`MenubarCheckboxItem`], [`MenubarContent`], [`MenubarGroup`],
//! [`MenubarItem`], [`MenubarLabel`], [`MenubarMenu`], [`MenubarPortal`], [`MenubarRadioGroup`],
//! [`MenubarRadioItem`], [`MenubarSeparator`], [`MenubarShortcut`], [`MenubarSub`],
//! [`MenubarSubContent`], [`MenubarSubTrigger`] and [`MenubarTrigger`], plus [`MenubarDir`],
//! [`MenubarItemVariant`], [`CheckboxState`], and [`Side`], [`Align`], [`Sticky`], [`Padding`]
//! re-exported from [`crate::position`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
//! wrapping `dioxus_primitives::menubar::Menubar`. The primitive emits Rust `bool` on
//! `data-disabled` (which still matches `[data-disabled]` selectors), requires explicit `index`
//! props on every menu and item, lacks `MenubarPortal`, `MenubarGroup`, `MenubarLabel`,
//! `MenubarRadioGroup`, `MenubarRadioItem`, `MenubarCheckboxItem`, `MenubarShortcut`,
//! `MenubarSub`, `MenubarSubTrigger`, `MenubarSubContent`, collision-aware positioning, top-layer
//! (`popover="manual"`) rendering, and LIFO submenu Escape/outside-pointer dismissal.
//!
//! By Phase 3 design, pressing `Escape` inside an open submenu dismisses only that topmost
//! submenu layer (returning focus to its `MenubarSubTrigger`), and a second `Escape` closes the
//! root menu (returning focus to its `MenubarTrigger`). Outside pointer-downs inside an ancestor
//! menu content close only the submenu; outside the whole menu tree close the root menu too.

use super::{
    animated_icon::{AnimatedIcon, IconMotion, StateChevron, StateChevronDirection},
    icon::{IconSize, icons},
    item_adornment::{ItemAdornmentValue, adorn_item, adorn_menu_item},
    scroll_area::ScrollAreaList,
};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        FlowAppearanceKind, FlowOptions, MorphCategory, OverlayLayerConfig,
        browser::{
            dom::{self, Listener},
            timer::{self, Timer},
        },
        restore_focus, use_behaviour, use_flow_appearance, use_flow_group, use_morph,
        use_overlay_layer, use_overlay_position,
    },
    position::PositionOptions,
};
use dioxus::core::AttributeValue;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{FocusEvent as WebFocusEvent, HtmlElement, Node};

pub use crate::position::{Align, Padding, Side, Sticky};
pub use dioxus_primitives::checkbox::CheckboxState;

const BROWSER: bool = cfg!(target_arch = "wasm32");
const SUB_OPEN_DELAY_MS: f64 = 100.0;
const SUB_CLOSE_DELAY_MS: f64 = 120.0;
const TYPEAHEAD_RESET_MS: f64 = 500.0;
const PANEL_SELECTOR: &str = r#"[data-slot="menubar-content"],[data-slot="menubar-sub-content"]"#;
const ITEM_SELECTOR: &str = r#"[data-slot="menubar-item"],[data-slot="menubar-sub-trigger"],[data-slot="menubar-checkbox-item"],[data-slot="menubar-radio-item"]"#;
const TRIGGER_SELECTOR: &str = r#"[data-slot="menubar-trigger"]"#;

static NEXT_MENUBAR_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_MENU_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_PANEL_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_SUB_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_ITEM_ID: AtomicUsize = AtomicUsize::new(1);

/// Horizontal reading direction for Left/Right arrow navigation in [`Menubar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenubarDir {
    /// Left-to-right.
    #[default]
    Ltr,
    /// Right-to-left.
    Rtl,
}

impl MenubarDir {
    fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

/// Visual tone for [`MenubarItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenubarItemVariant {
    /// Standard menu row.
    #[default]
    Default,
    /// Destructive action styled with `--v-danger-ink`.
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuOpenFocus {
    Container,
    First,
    Last,
}

#[derive(Clone, PartialEq)]
struct SubPortalEntry {
    id: usize,
    bar_ctx: MenubarContext,
    sub_ctx: MenubarSubContext,
    side_offset: f64,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
}

#[derive(Clone, Copy, PartialEq)]
struct MenubarContext {
    root_el: Signal<Option<HtmlElement>>,
    open_value: Memo<String>,
    set_open_value: Callback<String>,
    dir: MenubarDir,
    roving_loop: bool,
    current_tab_stop: Signal<Option<String>>,
    focused_trigger: Signal<Option<String>>,
    open_focus: Signal<MenuOpenFocus>,
    last_pointer_target: CopyValue<Rc<RefCell<Option<Node>>>>,
    open_panels: Signal<Vec<(usize, Option<usize>, HtmlElement)>>,
    sub_portals: Signal<Vec<SubPortalEntry>>,
    interacted_outside: Signal<bool>,
    trigger_map: Signal<Vec<(String, HtmlElement)>>,
    switch_menu: Callback<(String, isize)>,
    open_menu_with_focus: Callback<(String, MenuOpenFocus)>,
    close_all_menus: Callback<bool>,
}

#[derive(Clone, Copy)]
struct MenubarMenuContext {
    value: Memo<String>,
    trigger_id: Memo<String>,
    content_id: Memo<String>,
    is_open: Memo<bool>,
    trigger_el: Signal<Option<HtmlElement>>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

#[derive(Clone, Copy, PartialEq)]
struct MenuPanelContext {
    panel_id: usize,
    content_el: Signal<Option<HtmlElement>>,
    is_open: Memo<bool>,
    highlighted_id: Signal<Option<usize>>,
    active_sub_id: Signal<Option<usize>>,
    sub_close_timer: CopyValue<Option<Timer>>,
    typeahead: CopyValue<(String, f64)>,
}

#[derive(Clone, Copy, PartialEq)]
struct MenubarSubContext {
    parent_panel: MenuPanelContext,
    open: Memo<bool>,
    set_open: Callback<bool>,
    trigger_id: Memo<String>,
    content_id: Memo<String>,
    trigger_el: Signal<Option<HtmlElement>>,
    content_el: Signal<Option<HtmlElement>>,
    auto_focus: Signal<MenuOpenFocus>,
    open_timer: CopyValue<Option<Timer>>,
    close_timer: CopyValue<Option<Timer>>,
}

#[derive(Clone, Copy)]
struct MenubarRadioGroupContext {
    value: Memo<String>,
    set_value: Callback<String>,
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn checked_state_str(state: CheckboxState) -> &'static str {
    match state {
        CheckboxState::Checked => "checked",
        CheckboxState::Unchecked => "unchecked",
        CheckboxState::Indeterminate => "indeterminate",
    }
}

fn checked_aria_str(state: CheckboxState) -> &'static str {
    match state {
        CheckboxState::Checked => "true",
        CheckboxState::Unchecked => "false",
        CheckboxState::Indeterminate => "mixed",
    }
}

fn toggle_checkbox_state(current: CheckboxState) -> CheckboxState {
    match current {
        CheckboxState::Checked => CheckboxState::Unchecked,
        CheckboxState::Unchecked | CheckboxState::Indeterminate => CheckboxState::Checked,
    }
}

fn find_attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|a| {
        if a.name == name {
            match &a.value {
                AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn is_el_disabled(el: &HtmlElement) -> bool {
    el.has_attribute("disabled") || el.has_attribute("data-disabled")
}

/// Computes the next enabled index along a roving horizontal or vertical list.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn next_enabled_index(
    current: Option<usize>,
    enabled: &[bool],
    step: isize,
    roving_loop: bool,
) -> Option<usize> {
    if enabled.is_empty() || step == 0 {
        return None;
    }
    let len = enabled.len() as isize;
    let mut idx = match current {
        Some(c) => c as isize + step,
        None if step > 0 => 0,
        None => len - 1,
    };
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

/// Maps a key event inside a horizontal menubar trigger row to a navigation step or boundary jump.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
enum TriggerNav {
    Step(isize),
    First,
    Last,
}

#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn resolve_trigger_nav(key: &str, dir: MenubarDir) -> Option<TriggerNav> {
    let rtl = dir == MenubarDir::Rtl;
    match key {
        "ArrowRight" => Some(TriggerNav::Step(if rtl { -1 } else { 1 })),
        "ArrowLeft" => Some(TriggerNav::Step(if rtl { 1 } else { -1 })),
        "Home" => Some(TriggerNav::First),
        "End" => Some(TriggerNav::Last),
        _ => None,
    }
}

/// Computes the next typeahead match starting after `current`, wrapping through `labels`.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn next_typeahead_index(
    labels: &[String],
    enabled: &[bool],
    query: &str,
    current: Option<usize>,
) -> Option<usize> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() || labels.is_empty() {
        return None;
    }
    let len = labels.len();
    let start = current.map_or(0, |c| (c + 1) % len);
    for offset in 0..len {
        let idx = (start + offset) % len;
        if enabled.get(idx).copied().unwrap_or(false)
            && labels[idx].trim().to_ascii_lowercase().starts_with(&needle)
        {
            return Some(idx);
        }
    }
    None
}

/// Pure classifier deciding what a submenu's outside pointer-down should close.
#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OutsideAction {
    /// Target is inside an ancestor menu content: close only this submenu.
    CloseSubOnly,
    /// Target is inside an enabled trigger of the same menubar: close submenu and let that trigger
    /// handle opening/toggling its own menu.
    SwitchTrigger,
    /// Target is completely outside the menu tree: close submenu and root menu.
    CloseAll,
}

#[cfg_attr(not(any(test, target_arch = "wasm32")), allow(dead_code))]
fn classify_sub_outside_pointer(
    in_ancestor_content: bool,
    in_enabled_menubar_trigger: bool,
) -> OutsideAction {
    if in_ancestor_content {
        OutsideAction::CloseSubOnly
    } else if in_enabled_menubar_trigger {
        OutsideAction::SwitchTrigger
    } else {
        OutsideAction::CloseAll
    }
}

fn owned_triggers(root: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(nodes) = root.query_selector_all(TRIGGER_SELECTOR) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(nodes.length() as usize);
    for i in 0..nodes.length() {
        let Some(node) = nodes.item(i) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let owned = el
            .closest(r#"[data-slot="menubar"]"#)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(root)));
        if owned {
            out.push(el);
        }
    }
    out
}

fn owned_items(panel: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(nodes) = panel.query_selector_all(ITEM_SELECTOR) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(nodes.length() as usize);
    for i in 0..nodes.length() {
        let Some(node) = nodes.item(i) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let owned = el
            .closest(PANEL_SELECTOR)
            .ok()
            .flatten()
            .is_some_and(|owner| owner.is_same_node(Some(panel)));
        if owned {
            out.push(el);
        }
    }
    out
}

fn is_ancestor_panel_of(
    panels: &[(usize, Option<usize>, HtmlElement)],
    panel_id: usize,
    target: &Node,
) -> bool {
    let mut current_parent = panels
        .iter()
        .find(|(id, _, _)| *id == panel_id)
        .and_then(|(_, parent, _)| *parent);
    let mut guard = 0usize;
    while let Some(pid) = current_parent {
        if guard > 32 {
            break;
        }
        guard += 1;
        if let Some((_, next_parent, el)) = panels.iter().find(|(id, _, _)| *id == pid) {
            if el.contains(Some(target)) {
                return true;
            }
            current_parent = *next_parent;
        } else {
            break;
        }
    }
    false
}

fn is_in_enabled_menubar_trigger(root: Option<&HtmlElement>, target: &Node) -> bool {
    let Some(root) = root else {
        return false;
    };
    owned_triggers(root)
        .into_iter()
        .any(|t| !is_el_disabled(&t) && t.contains(Some(target)))
}

fn is_mouse_default_prevented(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Event>()
            .is_some_and(web_sys::Event::default_prevented)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

fn is_key_default_prevented(event: &KeyboardEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Event>()
            .is_some_and(web_sys::Event::default_prevented)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

fn is_self_key_event(event: &KeyboardEvent, host: Option<&HtmlElement>) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(host) = host else {
            return true;
        };
        event
            .data()
            .downcast::<web_sys::Event>()
            .and_then(|e| e.target())
            .and_then(|t| t.dyn_into::<Node>().ok())
            .is_none_or(|n| n.is_same_node(Some(host.as_ref())))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (event, host);
        true
    }
}

fn focus_panel_item(panel: &HtmlElement, focus_mode: MenuOpenFocus) {
    let items = owned_items(panel);
    let enabled: Vec<HtmlElement> = items.into_iter().filter(|el| !is_el_disabled(el)).collect();
    let target = match focus_mode {
        MenuOpenFocus::Container => {
            let _ = panel.focus();
            return;
        }
        MenuOpenFocus::First => enabled.first(),
        MenuOpenFocus::Last => enabled.last(),
    };
    if let Some(el) = target {
        let _ = el.focus();
    } else {
        let _ = panel.focus();
    }
}

fn handle_panel_keydown(
    event: &KeyboardEvent,
    panel_ctx: MenuPanelContext,
    mut bar_ctx: MenubarContext,
    sub_ctx: Option<MenubarSubContext>,
) {
    if is_key_default_prevented(event) {
        return;
    }
    let key = event.key();
    let mods = event.modifiers();
    let rtl = bar_ctx.dir == MenubarDir::Rtl;

    if key == Key::Tab {
        bar_ctx.interacted_outside.set(true);
        bar_ctx.close_all_menus.call(false);
        return;
    }

    let panel_guard = panel_ctx.content_el.peek();
    let Some(panel) = panel_guard.as_ref() else {
        return;
    };

    if matches!(key, Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End) {
        if mods.intersects(Modifiers::ALT | Modifiers::CONTROL | Modifiers::META) {
            return;
        }
        let items = owned_items(panel);
        let enabled: Vec<bool> = items.iter().map(|el| !is_el_disabled(el)).collect();
        let active = dom::document().and_then(|d| d.active_element());
        let current = active
            .as_ref()
            .and_then(|a| items.iter().position(|el| el.is_same_node(Some(a))));
        let next = match key {
            Key::ArrowDown => next_enabled_index(current, &enabled, 1, true),
            Key::ArrowUp => next_enabled_index(current, &enabled, -1, true),
            Key::Home => enabled.iter().position(|&on| on),
            Key::End => enabled.iter().rposition(|&on| on),
            _ => None,
        };
        if let Some(idx) = next
            && let Some(target) = items.get(idx)
        {
            event.prevent_default();
            event.stop_propagation();
            let _ = target.focus();
        }
        return;
    }

    let close_sub_key = if rtl { Key::ArrowRight } else { Key::ArrowLeft };
    let next_menu_key = if rtl { Key::ArrowLeft } else { Key::ArrowRight };

    if key == close_sub_key {
        event.prevent_default();
        event.stop_propagation();
        if let Some(sub) = sub_ctx {
            // Closing a submenu returns focus to its MenubarSubTrigger while parent stays open.
            sub.set_open.call(false);
            if BROWSER && let Some(trigger) = sub.trigger_el.peek().as_ref() {
                restore_focus(trigger);
            }
        } else {
            let current = bar_ctx.open_value.peek().clone();
            bar_ctx.switch_menu.call((current, -1));
        }
        return;
    }

    if key == next_menu_key {
        // SubTrigger intercepts its own ArrowRight to open the submenu; anything reaching the panel
        // switches directly to the adjacent top-level menu.
        event.prevent_default();
        event.stop_propagation();
        let current = bar_ctx.open_value.peek().clone();
        bar_ctx.switch_menu.call((current, 1));
        return;
    }

    if let Key::Character(ch) = &key
        && !mods.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META)
        && ch.chars().count() == 1
        && ch != " "
    {
        let now = dom::now();
        let mut buf = panel_ctx.typeahead.peek().clone();
        if now - buf.1 > TYPEAHEAD_RESET_MS {
            buf.0.clear();
        }
        buf.0.push_str(ch);
        buf.1 = now;
        let query = buf.0.clone();
        let mut ta = panel_ctx.typeahead;
        ta.set(buf);

        let items = owned_items(panel);
        let labels: Vec<String> = items
            .iter()
            .map(|el| el.text_content().unwrap_or_default())
            .collect();
        let enabled: Vec<bool> = items.iter().map(|el| !is_el_disabled(el)).collect();
        let active = dom::document().and_then(|d| d.active_element());
        let current = active
            .as_ref()
            .and_then(|a| items.iter().position(|el| el.is_same_node(Some(a))));
        if let Some(idx) = next_typeahead_index(&labels, &enabled, &query, current)
            && let Some(target) = items.get(idx)
        {
            event.prevent_default();
            event.stop_propagation();
            let _ = target.focus();
        }
    }
}

/// Horizontal row of menu triggers coordinating open state, roving keyboard focus, hover menu
/// switching, and shared outside-pointer tracking.
#[component]
pub fn Menubar(
    /// Controlled value of the currently open [`MenubarMenu`]. Use `""` for all closed.
    value: ReadSignal<Option<String>>,
    /// Initial open menu value when uncontrolled.
    default_value: Option<String>,
    /// Called whenever the open menu changes (`""` when all close).
    #[props(default)]
    on_value_change: Callback<String>,
    /// Whether arrow navigation wraps from the last trigger back to the first.
    #[props(default = true)]
    roving_loop: bool,
    /// Horizontal reading direction for Left/Right arrow navigation.
    #[props(default)]
    dir: MenubarDir,
    /// Optional mounted handler forwarded alongside internal morph and focus setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let _menubar_id = use_hook(|| NEXT_MENUBAR_ID.fetch_add(1, Ordering::Relaxed));
    let (open_value, set_open_raw) =
        use_controlled(value, default_value.unwrap_or_default(), on_value_change);
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let mut current_tab_stop = use_signal(|| None::<String>);
    let mut focused_trigger = use_signal(|| None::<String>);
    let mut open_focus = use_signal(|| MenuOpenFocus::Container);
    let mut last_open_menu = use_signal(|| None::<String>);
    let last_pointer_target = use_hook(|| CopyValue::new(Rc::new(RefCell::new(None::<Node>))));
    let open_panels = use_signal(Vec::<(usize, Option<usize>, HtmlElement)>::new);
    let sub_portals = use_signal(Vec::<SubPortalEntry>::new);
    let mut interacted_outside = use_signal(|| false);
    let trigger_map = use_signal(Vec::<(String, HtmlElement)>::new);

    let set_open_value = use_callback(move |next: String| {
        if !next.is_empty() {
            last_open_menu.set(Some(next.clone()));
            current_tab_stop.set(Some(next.clone()));
        }
        if *open_value.peek() != next {
            set_open_raw.call(next);
        }
    });

    let open_menu_with_focus = use_callback(move |(menu_value, mode): (String, MenuOpenFocus)| {
        interacted_outside.set(false);
        open_focus.set(mode);
        set_open_value.call(menu_value);
    });

    let switch_menu = use_callback(move |(current_value, step): (String, isize)| {
        let Some(root) = root_el.peek().clone() else {
            return;
        };
        let triggers = owned_triggers(&root);
        let map = trigger_map.peek().clone();
        let enabled: Vec<bool> = triggers.iter().map(|el| !is_el_disabled(el)).collect();
        let current_idx = map
            .iter()
            .find(|(v, _)| *v == current_value)
            .and_then(|(_, target)| triggers.iter().position(|el| el.is_same_node(Some(target))));
        if let Some(next_idx) = next_enabled_index(current_idx, &enabled, step, roving_loop)
            && let Some(target_el) = triggers.get(next_idx)
            && let Some((next_value, _)) =
                map.iter().find(|(_, el)| el.is_same_node(Some(target_el)))
        {
            interacted_outside.set(false);
            open_focus.set(MenuOpenFocus::Container);
            let next_value = next_value.clone();
            current_tab_stop.set(Some(next_value.clone()));
            set_open_value.call(next_value);
        }
    });

    let close_all_menus = use_callback(move |restore: bool| {
        let menu_to_focus = last_open_menu.peek().clone();
        set_open_value.call(String::new());
        if restore
            && BROWSER
            && let Some(val) = menu_to_focus
        {
            let map = trigger_map.peek();
            if let Some((_, el)) = map.iter().find(|(v, _)| *v == val) {
                restore_focus(el);
            }
        }
    });

    // Record every pointerdown target on `window` capture phase so it runs before
    // `overlay.rs`'s `document` capture listener and submenus can inspect the exact target.
    let mut pointer_capture = use_hook(|| CopyValue::new(None::<Listener>));
    let target_cell = last_pointer_target.peek().clone();
    use_effect(move || {
        pointer_capture.set(None);
        if !BROWSER || open_value().is_empty() {
            return;
        }
        let Some(window) = dom::window() else {
            return;
        };
        let target_cell = target_cell.clone();
        pointer_capture.set(Some(dom::capture(
            &window,
            "pointerdown",
            move |e: web_sys::PointerEvent| {
                let node = e.target().and_then(|t| t.dyn_into::<Node>().ok());
                *target_cell.borrow_mut() = node;
            },
        )));
    });

    use_context_provider(|| MenubarContext {
        root_el,
        open_value,
        set_open_value,
        dir,
        roving_loop,
        current_tab_stop,
        focused_trigger,
        open_focus,
        last_pointer_target,
        open_panels,
        sub_portals,
        interacted_outside,
        trigger_map,
        switch_menu,
        open_menu_with_focus,
        close_all_menus,
    });

    let morph = use_morph(MorphCategory::Nav);
    let mount_root = use_behaviour(move |el| -> Option<Vec<Listener>> {
        root_el.set(Some(el.clone()));
        let focus_root = el.clone();
        let on_focus = dom::listen(&el, "focus", move |event: WebFocusEvent| {
            let is_self = event
                .target()
                .and_then(|t| t.dyn_into::<Node>().ok())
                .is_some_and(|n| n.is_same_node(Some(focus_root.as_ref())));
            if !is_self {
                return;
            }
            let triggers: Vec<HtmlElement> = owned_triggers(&focus_root)
                .into_iter()
                .filter(|t| !is_el_disabled(t))
                .collect();
            let stop = current_tab_stop.peek().clone().and_then(|v| {
                let map = trigger_map.peek();
                let target = map.iter().find(|(k, _)| *k == v).map(|(_, el)| el)?;
                triggers.iter().find(|t| t.is_same_node(Some(target)))
            });
            if let Some(target) = stop.or_else(|| triggers.first()) {
                let _ = target.focus();
            }
        });
        let blur_root = el.clone();
        let on_focusout = dom::listen(&el, "focusout", move |event: WebFocusEvent| {
            let stays_inside = event
                .related_target()
                .and_then(|t| t.dyn_into::<Node>().ok())
                .is_some_and(|n| blur_root.contains(Some(&n)));
            if !stays_inside && open_value.peek().is_empty() {
                focused_trigger.set(None);
            }
        });
        Some(vec![on_focus, on_focusout])
    });

    use_drop(move || {
        let _ = root_el.try_write().map(|mut slot| *slot = None);
    });

    let base = attributes!(div {
        role: "menubar",
        class: "v-menubar",
        tabindex: "0",
        "data-slot": "menubar",
        "data-part": "root",
        "data-orientation": "horizontal",
        style: "outline:none",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_root.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
    });

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
        for entry in sub_portals() {
            MenubarSubPortalHost { key: "{entry.id}", entry }
        }
    }
}

/// Pure context provider for one command menu within a [`Menubar`]. Renders no wrapper element.
#[component]
pub fn MenubarMenu(
    /// Optional unique menu value. Generated automatically when omitted.
    value: Option<String>,
    children: Element,
) -> Element {
    let bar_ctx = use_context::<MenubarContext>();
    let generated = use_hook(|| {
        let id = NEXT_MENU_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-menubar-menu-{id}")
    });
    let menu_value = value.unwrap_or(generated);
    let value_memo = use_memo(move || menu_value.clone());
    let trigger_id = use_memo(move || format!("{}-trigger", value_memo()));
    let content_id = use_memo(move || format!("{}-content", value_memo()));
    let is_open = use_memo(move || (bar_ctx.open_value)() == value_memo());
    let trigger_el = use_signal(|| None::<HtmlElement>);

    use_context_provider(|| MenubarMenuContext {
        value: value_memo,
        trigger_id,
        content_id,
        is_open,
        trigger_el,
    });

    rsx! { {children} }
}

/// Provides optional `force_mount` context for [`MenubarContent`] and [`MenubarSubContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a separate portal container.
#[component]
pub fn MenubarPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Button in the [`Menubar`] row that opens, closes, and switches its [`MenubarMenu`].
#[component]
pub fn MenubarTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Show the trailing disclosure chevron. Defaults to `true`.
    #[props(default = true)]
    chevron: bool,
    /// Disables opening and skips this trigger during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional mounted handler forwarded alongside morph and focus registration.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional pointerdown handler forwarded alongside primary-button toggle.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Optional pointerenter handler forwarded alongside hover menu switching.
    onpointerenter: Option<EventHandler<PointerEvent>>,
    /// Optional click handler forwarded alongside activation fallback.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside highlight tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional blur handler forwarded alongside highlight cleanup.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded alongside roving arrow navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut bar_ctx = use_context::<MenubarContext>();
    let mut menu_ctx = use_context::<MenubarMenuContext>();
    let morph = use_morph(MorphCategory::Buttons);
    let my_value = (menu_ctx.value)();
    let reg_value = my_value.clone();
    let hover_value = my_value.clone();

    let mount_trigger = use_behaviour(move |el| {
        menu_ctx.trigger_el.set(Some(el.clone()));
        bar_ctx
            .trigger_map
            .write()
            .push((reg_value.clone(), el.clone()));
        // Switch open menus on native `pointerover` (before `pointerenter` fires) so morph
        // attaches its `pointerenter` listener in time to set `data-hover` on the new trigger.
        let hover_value = hover_value.clone();
        let hover_listener = dom::listen(&el, "pointerover", move |_: web_sys::Event| {
            if !*disabled.peek()
                && !bar_ctx.open_value.peek().is_empty()
                && *bar_ctx.open_value.peek() != hover_value
            {
                bar_ctx
                    .open_menu_with_focus
                    .call((hover_value.clone(), MenuOpenFocus::Container));
            }
        });
        struct Clear {
            value: String,
            trigger_el: Signal<Option<HtmlElement>>,
            trigger_map: Signal<Vec<(String, HtmlElement)>>,
            _hover: Listener,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.trigger_el.try_write().map(|mut slot| *slot = None);
                let _ = self
                    .trigger_map
                    .try_write()
                    .map(|mut map| map.retain(|(v, _)| v != &self.value));
            }
        }
        Clear {
            value: reg_value.clone(),
            trigger_el: menu_ctx.trigger_el,
            trigger_map: bar_ctx.trigger_map,
            _hover: hover_listener,
        }
    });

    let is_disabled = disabled();
    let is_open = (menu_ctx.is_open)();
    let is_focused = !is_disabled && (bar_ctx.focused_trigger)().as_deref() == Some(&my_value);
    let is_highlighted = is_focused;
    let is_tab_stop = !is_disabled && (bar_ctx.current_tab_stop)().as_deref() == Some(&my_value);
    let controls = is_open.then(|| (menu_ctx.content_id)());

    let down_value = my_value.clone();
    let click_value = my_value.clone();
    let focus_value = my_value.clone();
    let blur_value = my_value.clone();
    let key_value = my_value;

    let base = attributes!(button {
        r#type: "button",
        role: "menuitem",
        id: (menu_ctx.trigger_id)(),
        class: "v-menubar__trigger",
        disabled: is_disabled,
        tabindex: if is_tab_stop { "0" } else { "-1" },
        aria_haspopup: "menu",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        "data-slot": "menubar-trigger",
        "data-part": "trigger",
        "data-menu": "",
        "data-state": state_str(is_open),
        "data-orientation": "horizontal",
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-radix-collection-item": "",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_trigger.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onpointerdown: move |event: PointerEvent| {
            if let Some(handler) = onpointerdown {
                handler.call(event.clone());
            }
            if *disabled.peek() || event.trigger_button() != Some(MouseButton::Primary) || event.modifiers().ctrl() {
                return;
            }
            event.prevent_default();
            if *menu_ctx.is_open.peek() {
                bar_ctx.set_open_value.call(String::new());
            } else {
                bar_ctx
                    .open_menu_with_focus
                    .call((down_value.clone(), MenuOpenFocus::Container));
            }
        },
        onpointerenter: move |event: PointerEvent| {
            if let Some(handler) = onpointerenter {
                handler.call(event);
            }
        },
        onclick: move |event: MouseEvent| {
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) || *disabled.peek() {
                return;
            }
            // Programmatic `.click()` (no pointerdown) still toggles the menu.
            if event.coordinates().client().x == 0.0 && event.coordinates().client().y == 0.0 {
                if *menu_ctx.is_open.peek() {
                    bar_ctx.set_open_value.call(String::new());
                } else {
                    bar_ctx
                        .open_menu_with_focus
                        .call((click_value.clone(), MenuOpenFocus::Container));
                }
            }
        },
        onfocus: move |event: FocusEvent| {
            if let Some(handler) = onfocus {
                handler.call(event);
            }
            if !*disabled.peek() {
                bar_ctx.focused_trigger.set(Some(focus_value.clone()));
                bar_ctx.current_tab_stop.set(Some(focus_value.clone()));
            }
        },
        onblur: move |event: FocusEvent| {
            if let Some(handler) = onblur {
                handler.call(event);
            }
            if bar_ctx.focused_trigger.peek().as_deref() == Some(&blur_value) {
                bar_ctx.focused_trigger.set(None);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) || *disabled.peek() {
                return;
            }
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") || key == Key::ArrowDown {
                event.prevent_default();
                bar_ctx
                    .open_menu_with_focus
                    .call((key_value.clone(), MenuOpenFocus::First));
                return;
            }
            if key == Key::ArrowUp {
                event.prevent_default();
                bar_ctx
                    .open_menu_with_focus
                    .call((key_value.clone(), MenuOpenFocus::Last));
                return;
            }
            let name = match key {
                Key::ArrowLeft => "ArrowLeft",
                Key::ArrowRight => "ArrowRight",
                Key::Home => "Home",
                Key::End => "End",
                _ => return,
            };
            let Some(nav) = resolve_trigger_nav(name, bar_ctx.dir) else {
                return;
            };
            let Some(root) = bar_ctx.root_el.peek().clone() else {
                return;
            };
            let triggers = owned_triggers(&root);
            let enabled: Vec<bool> = triggers.iter().map(|el| !is_el_disabled(el)).collect();
            let self_guard = menu_ctx.trigger_el.peek();
            let current = self_guard
                .as_ref()
                .and_then(|s| triggers.iter().position(|el| el.is_same_node(Some(s))));
            let target_idx = match nav {
                TriggerNav::Step(step) => {
                    next_enabled_index(current, &enabled, step, bar_ctx.roving_loop)
                }
                TriggerNav::First => enabled.iter().position(|&on| on),
                TriggerNav::Last => enabled.iter().rposition(|&on| on),
            };
            if let Some(idx) = target_idx
                && let Some(target) = triggers.get(idx)
            {
                event.prevent_default();
                let _ = target.focus();
            }
        },
    });
    let merged = merge(vec![base, attributes]);
    let trailing = chevron.then(|| rsx! { StateChevron { open: is_open } });
    let content = adorn_item(children, Some(ItemAdornmentValue::None), "", true, trailing);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { button { ..merged, {content} } },
    }
}

/// Floating root menu panel anchored below its [`MenubarTrigger`].
#[component]
pub fn MenubarContent(
    /// Preferred side relative to the trigger.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Distance in pixels from the trigger along the main axis.
    #[props(default = 6.0)]
    side_offset: f64,
    /// Preferred alignment along the cross axis.
    #[props(default = Align::Start)]
    align: Align,
    /// Offset in pixels along the alignment axis.
    #[props(default = 0.0)]
    align_offset: f64,
    /// Flip and shift to stay within the viewport.
    #[props(default = true)]
    avoid_collisions: bool,
    /// Padding kept clear inside the viewport edge.
    #[props(default)]
    collision_padding: Padding,
    /// Collision stickiness along the cross axis.
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the overlay when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`MenubarPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let menu_ctx = use_context::<MenubarMenuContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *menu_ctx.is_open.peek());

    use_effect(move || {
        if (force_mount || (menu_ctx.is_open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if !force_mount && !(menu_ctx.is_open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        MenubarContentInner {
            side,
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*menu_ctx.is_open.peek() {
                    mounted.set(false);
                }
            },
            attributes,
            {children}
        }
    }
}

#[component]
fn MenubarContentInner(
    side: Side,
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut bar_ctx = use_context::<MenubarContext>();
    let menu_ctx = use_context::<MenubarMenuContext>();
    let panel_id = use_hook(|| NEXT_PANEL_ID.fetch_add(1, Ordering::Relaxed));
    let is_open = (menu_ctx.is_open)();
    let open_signal: ReadSignal<bool> = menu_ctx.is_open.into();

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let highlighted_id = use_signal(|| None::<usize>);
    let active_sub_id = use_signal(|| None::<usize>);
    let mut sub_close_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let typeahead = use_hook(|| CopyValue::new((String::new(), 0.0_f64)));

    use_drop(move || {
        let _ = sub_close_timer.try_write().map(|mut t| *t = None);
    });

    let panel_ctx = MenuPanelContext {
        panel_id,
        content_el,
        is_open: menu_ctx.is_open,
        highlighted_id,
        active_sub_id,
        sub_close_timer,
        typeahead,
    };
    use_context_provider(|| panel_ctx);

    let options = use_memo(move || PositionOptions {
        side,
        align,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        arrow_width: 0.0,
        arrow_height: 0.0,
        rtl: bar_ctx.dir == MenubarDir::Rtl,
    });
    use_overlay_position(
        menu_ctx.trigger_el.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "menubar",
        portal,
        hide_when_detached,
    );

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let flow_group_mount = use_flow_group(FlowOptions {
        kind: None,
        items: Some(".v-menu__item"),
        active: Some("[data-highlighted]"),
    });
    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Grow,
        (!force_mount).then_some(on_exit_complete),
    );

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        wrapper_el.set(el);
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        flow_group_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el) = el.as_ref() {
            bar_ctx
                .open_panels
                .write()
                .push((panel_id, None, el.clone()));
        }
        content_el.set(el);
    });
    use_drop(move || {
        let _ = bar_ctx
            .open_panels
            .try_write()
            .map(|mut panels| panels.retain(|(id, _, _)| *id != panel_id));
        let _ = content_el.try_write().map(|mut slot| *slot = None);
    });

    // Focus content (or first/last item for keyboard open) when opening.
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (menu_ctx.is_open)();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            let mode = *bar_ctx.open_focus.peek();
            focus_panel_item(&content, mode);
        } else if !open {
            auto_focused.set(false);
        }
    });

    // Register on shared LIFO overlay stack. `active` drops immediately when closing starts so a
    // retained exiting menu never intercepts Escape or outside clicks for the next menu.
    let on_escape = use_callback(move |()| {
        bar_ctx.interacted_outside.set(false);
        bar_ctx.set_open_value.call(String::new());
        if BROWSER && let Some(trigger) = menu_ctx.trigger_el.peek().as_ref() {
            restore_focus(trigger);
        }
    });
    let on_outside_pointer = use_callback(move |_: bool| {
        let target = bar_ctx.last_pointer_target.peek().borrow().clone();
        if let Some(node) = target.as_ref()
            && is_in_enabled_menubar_trigger(bar_ctx.root_el.peek().as_ref(), node)
        {
            // Another enabled trigger in the same menubar will handle toggling/switching itself.
            return;
        }
        bar_ctx.interacted_outside.set(true);
        bar_ctx.set_open_value.call(String::new());
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(menu_ctx.trigger_el.into()),
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let on_keydown = use_callback(move |event: KeyboardEvent| {
        handle_panel_keydown(&event, panel_ctx, bar_ctx, None);
    });

    let base = attributes!(div {
        id: (menu_ctx.content_id)(),
        role: "menu",
        dir: bar_ctx.dir.as_str(),
        class: "v-menu",
        tabindex: "-1",
        style: "outline:none",
        aria_orientation: "vertical",
        aria_labelledby: (menu_ctx.trigger_id)(),
        "data-slot": "menubar-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-orientation": "vertical",
        "data-radix-menu-content": "",
        "data-radix-menubar-content": "",
        onmounted: on_content_mount,
        onkeydown: on_keydown,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: bar_ctx.dir.as_str(),
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div { ..merged,
                ScrollAreaList { {children} }
            }
        }
    }
}

/// Pure context provider for a nested submenu within a [`MenubarContent`] or another
/// [`MenubarSubContent`]. Renders no wrapper element.
#[component]
pub fn MenubarSub(
    /// Controlled open state of the submenu.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the submenu opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    children: Element,
) -> Element {
    let mut parent_panel = use_context::<MenuPanelContext>();
    let sub_id = use_hook(|| NEXT_SUB_ID.fetch_add(1, Ordering::Relaxed));
    let base_id = use_hook(|| format!("cojeev-menubar-sub-{sub_id}"));
    let trigger_base = base_id.clone();
    let trigger_id = use_memo(move || format!("{trigger_base}-trigger"));
    let content_id = use_memo(move || format!("{base_id}-content"));
    let (is_open, set_open_raw) = use_controlled(open, default_open, on_open_change);
    let trigger_el = use_signal(|| None::<HtmlElement>);
    let content_el = use_signal(|| None::<HtmlElement>);
    let auto_focus = use_signal(|| MenuOpenFocus::Container);
    let mut open_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let mut close_timer = use_hook(|| CopyValue::new(None::<Timer>));

    let set_open = use_callback(move |next: bool| {
        open_timer.set(None);
        close_timer.set(None);
        if next {
            parent_panel.active_sub_id.set(Some(sub_id));
        } else if *parent_panel.active_sub_id.peek() == Some(sub_id) {
            parent_panel.active_sub_id.set(None);
        }
        if *is_open.peek() != next {
            set_open_raw.call(next);
        }
    });

    // Close this submenu when a sibling submenu in the same parent opens, or when parent closes.
    use_effect(move || {
        let parent_open = (parent_panel.is_open)();
        let active_sub = (parent_panel.active_sub_id)();
        if (!parent_open || (active_sub.is_some() && active_sub != Some(sub_id))) && *is_open.peek()
        {
            set_open_raw.call(false);
        }
    });

    use_drop(move || {
        let _ = open_timer.try_write().map(|mut t| *t = None);
        let _ = close_timer.try_write().map(|mut t| *t = None);
    });

    use_context_provider(|| MenubarSubContext {
        parent_panel,
        open: is_open,
        set_open,
        trigger_id,
        content_id,
        trigger_el,
        content_el,
        auto_focus,
        open_timer,
        close_timer,
    });

    rsx! { {children} }
}

/// Menu row that opens a nested [`MenubarSubContent`].
#[component]
pub fn MenubarSubTrigger(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Optional adornment mode or override configuration.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity string for deterministic adornment resolution.
    adornment_id: Option<String>,
    /// Text identity fallback used for deterministic adornment resolution.
    text_value: Option<String>,
    /// Set to `true` when `children` already include an explicit icon or adornment.
    #[props(default)]
    has_visual: bool,
    /// Indents the row label to align with rows that carry leading indicators.
    #[props(default)]
    inset: bool,
    /// Disables opening and skips this row during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional mounted handler forwarded alongside morph and focus registration.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional pointermove handler forwarded alongside highlight and hover open.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional pointerleave handler forwarded alongside hover close delay.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Optional click handler forwarded alongside immediate open.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside highlight tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded alongside ArrowRight/Enter/Space submenu open.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let bar_ctx = use_context::<MenubarContext>();
    let mut sub_ctx = use_context::<MenubarSubContext>();
    let mut panel_ctx = sub_ctx.parent_panel;
    let item_id = use_hook(|| NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed));
    let morph = use_morph(MorphCategory::Nav);

    let mount_item = use_behaviour(move |el| {
        sub_ctx.trigger_el.set(Some(el));
        struct Clear {
            trigger_el: Signal<Option<HtmlElement>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.trigger_el.try_write().map(|mut slot| *slot = None);
            }
        }
        Clear {
            trigger_el: sub_ctx.trigger_el,
        }
    });

    let is_disabled = disabled();
    let is_open = (sub_ctx.open)();
    let is_highlighted = !is_disabled && ((panel_ctx.highlighted_id)() == Some(item_id) || is_open);
    let controls = is_open.then(|| (sub_ctx.content_id)());
    let id_attr = find_attr_text(&attributes, "id");
    let identity = adornment_id.or(text_value).or(id_attr).unwrap_or_default();

    let base = attributes!(div {
        role: "menuitem",
        id: (sub_ctx.trigger_id)(),
        class: "v-menu__item",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_haspopup: "menu",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "menubar-sub-trigger",
        "data-part": "item",
        "data-state": state_str(is_open),
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-inset": inset.then_some("true"),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        "data-radix-menubar-subtrigger": "",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_item.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onpointermove: move |event: PointerEvent| {
            if let Some(handler) = onpointermove {
                handler.call(event);
            }
            if *disabled.peek() {
                return;
            }
            if let Some(el) = sub_ctx.trigger_el.peek().as_ref() {
                let _ = el.focus();
            }
            panel_ctx.highlighted_id.set(Some(item_id));
            panel_ctx.sub_close_timer.set(None);
            sub_ctx.close_timer.set(None);
            if !*sub_ctx.open.peek() && sub_ctx.open_timer.peek().is_none() {
                let mut open_timer = sub_ctx.open_timer;
                let mut auto_focus = sub_ctx.auto_focus;
                let set_open = sub_ctx.set_open;
                open_timer.set(Some(timer::after(SUB_OPEN_DELAY_MS, move || {
                    open_timer.set(None);
                    auto_focus.set(MenuOpenFocus::Container);
                    set_open.call(true);
                })));
            }
        },
        onpointerleave: move |event: PointerEvent| {
            if let Some(handler) = onpointerleave {
                handler.call(event);
            }
            sub_ctx.open_timer.set(None);
        },
        onclick: move |event: MouseEvent| {
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) || *disabled.peek() {
                return;
            }
            sub_ctx.auto_focus.set(MenuOpenFocus::Container);
            sub_ctx.set_open.call(true);
        },
        onfocus: move |event: FocusEvent| {
            if let Some(handler) = onfocus {
                handler.call(event);
            }
            if !*disabled.peek() {
                panel_ctx.highlighted_id.set(Some(item_id));
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) || *disabled.peek() {
                return;
            }
            let key = event.key();
            let open_key = if bar_ctx.dir == MenubarDir::Rtl {
                Key::ArrowLeft
            } else {
                Key::ArrowRight
            };
            if key == open_key || key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                event.prevent_default();
                event.stop_propagation();
                sub_ctx.auto_focus.set(MenuOpenFocus::First);
                if *sub_ctx.open.peek() {
                    if let Some(content) = sub_ctx.content_el.peek().as_ref() {
                        focus_panel_item(content, MenuOpenFocus::First);
                    }
                } else {
                    sub_ctx.set_open.call(true);
                }
            }
        },
    });
    let merged = merge(vec![base, attributes]);
    let content = adorn_menu_item(
        children,
        adornment,
        &identity,
        has_visual || r#as.is_some(),
        Some(rsx! { StateChevron { open: is_open, direction: StateChevronDirection::Right } }),
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { div { ..merged, {content} } },
    }
}

/// Floating panel for a nested [`MenubarSub`], anchored to its [`MenubarSubTrigger`].
#[component]
pub fn MenubarSubContent(
    /// Distance in pixels from the sub-trigger along the main axis.
    #[props(default = 0.0)]
    side_offset: f64,
    /// Offset in pixels along the alignment axis.
    #[props(default = 0.0)]
    align_offset: f64,
    /// Flip and shift to stay within the viewport.
    #[props(default = true)]
    avoid_collisions: bool,
    /// Padding kept clear inside the viewport edge.
    #[props(default)]
    collision_padding: Padding,
    /// Collision stickiness along the cross axis.
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the overlay when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`MenubarPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut bar_ctx = use_context::<MenubarContext>();
    let sub_ctx = use_context::<MenubarSubContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *sub_ctx.open.peek());
    let portal_id = use_hook(|| NEXT_PANEL_ID.fetch_add(1, Ordering::Relaxed));

    use_effect(move || {
        if (force_mount || (sub_ctx.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    let on_exit_complete = use_callback(move |()| {
        if !force_mount && !*sub_ctx.open.peek() {
            mounted.set(false);
        }
    });

    let is_mounted = force_mount || (sub_ctx.open)() || mounted();
    let entry = is_mounted.then(|| SubPortalEntry {
        id: portal_id,
        bar_ctx,
        sub_ctx,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        portal,
        hide_when_detached,
        force_mount,
        on_exit_complete,
        attributes: attributes.clone(),
        children: children.clone(),
    });

    // In the browser, portal submenu wrappers next to `Menubar`'s root element so nested
    // wrappers are siblings rather than descendants (matching Radix's body portal and preventing
    // ancestor CSS transforms from affecting `position: fixed`).
    use_effect(use_reactive(&entry, move |entry| {
        if !BROWSER {
            return;
        }
        let Some(entry) = entry else {
            if bar_ctx.sub_portals.peek().iter().any(|e| e.id == portal_id) {
                bar_ctx.sub_portals.write().retain(|e| e.id != portal_id);
            }
            return;
        };
        let unchanged = bar_ctx
            .sub_portals
            .peek()
            .iter()
            .find(|e| e.id == portal_id)
            .is_some_and(|existing| existing == &entry);
        if !unchanged {
            let mut list = bar_ctx.sub_portals.write();
            if let Some(pos) = list.iter().position(|e| e.id == portal_id) {
                list[pos] = entry;
            } else {
                list.push(entry);
            }
        }
    }));

    use_drop(move || {
        let _ = bar_ctx
            .sub_portals
            .try_write()
            .map(|mut list| list.retain(|e| e.id != portal_id));
    });

    if BROWSER || !is_mounted {
        return rsx! {};
    }

    rsx! {
        MenubarSubContentInner {
            side_offset,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            force_mount,
            on_exit_complete,
            attributes,
            {children}
        }
    }
}

#[component]
fn MenubarSubPortalHost(entry: SubPortalEntry) -> Element {
    use_context_provider(|| entry.bar_ctx);
    use_context_provider(|| entry.sub_ctx);
    rsx! {
        MenubarSubContentInner {
            side_offset: entry.side_offset,
            align_offset: entry.align_offset,
            avoid_collisions: entry.avoid_collisions,
            collision_padding: entry.collision_padding,
            sticky: entry.sticky,
            portal: entry.portal,
            hide_when_detached: entry.hide_when_detached,
            force_mount: entry.force_mount,
            on_exit_complete: entry.on_exit_complete,
            attributes: entry.attributes,
            {entry.children}
        }
    }
}

#[component]
fn MenubarSubContentInner(
    side_offset: f64,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut bar_ctx = use_context::<MenubarContext>();
    let mut sub_ctx = use_context::<MenubarSubContext>();
    let panel_id = use_hook(|| NEXT_PANEL_ID.fetch_add(1, Ordering::Relaxed));
    let parent_panel_id = Some(sub_ctx.parent_panel.panel_id);
    let is_open = (sub_ctx.open)();
    let open_signal: ReadSignal<bool> = sub_ctx.open.into();
    let preferred_side = if bar_ctx.dir == MenubarDir::Rtl {
        Side::Left
    } else {
        Side::Right
    };

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let highlighted_id = use_signal(|| None::<usize>);
    let active_sub_id = use_signal(|| None::<usize>);
    let mut sub_close_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let typeahead = use_hook(|| CopyValue::new((String::new(), 0.0_f64)));

    use_drop(move || {
        let _ = sub_close_timer.try_write().map(|mut t| *t = None);
    });

    let panel_ctx = MenuPanelContext {
        panel_id,
        content_el,
        is_open: sub_ctx.open,
        highlighted_id,
        active_sub_id,
        sub_close_timer,
        typeahead,
    };
    use_context_provider(|| panel_ctx);

    let options = use_memo(move || PositionOptions {
        side: preferred_side,
        align: Align::Start,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        arrow_width: 0.0,
        arrow_height: 0.0,
        rtl: bar_ctx.dir == MenubarDir::Rtl,
    });
    use_overlay_position(
        sub_ctx.trigger_el.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "menubar",
        portal,
        hide_when_detached,
    );

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let flow_group_mount = use_flow_group(FlowOptions {
        kind: None,
        items: Some(".v-menu__item"),
        active: Some("[data-highlighted]"),
    });
    let flow_mount = use_flow_appearance(
        open_signal,
        FlowAppearanceKind::Grow,
        (!force_mount).then_some(on_exit_complete),
    );

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        wrapper_el.set(el);
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        flow_group_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el) = el.as_ref() {
            bar_ctx
                .open_panels
                .write()
                .push((panel_id, parent_panel_id, el.clone()));
        }
        sub_ctx.content_el.set(el.clone());
        content_el.set(el);
    });
    use_drop(move || {
        let _ = bar_ctx
            .open_panels
            .try_write()
            .map(|mut panels| panels.retain(|(id, _, _)| *id != panel_id));
        let _ = sub_ctx.content_el.try_write().map(|mut slot| *slot = None);
        let _ = content_el.try_write().map(|mut slot| *slot = None);
    });

    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (sub_ctx.open)();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            let mode = *sub_ctx.auto_focus.peek();
            // Opening a submenu by pointer keeps focus on its trigger (matching Radix); keyboard
            // open moves focus to the first/last submenu item.
            if mode != MenuOpenFocus::Container {
                focus_panel_item(&content, mode);
            }
        } else if !open {
            auto_focused.set(false);
        }
    });

    // Submenu registers its own LIFO layer:
    // - 1st Escape closes ONLY this submenu and returns focus to MenubarSubTrigger.
    // - Outside pointer inside an ancestor menu content closes ONLY this submenu.
    // - Outside pointer outside the entire menu tree closes the root menu too (matching Radix).
    let on_escape = use_callback(move |()| {
        sub_ctx.set_open.call(false);
        if BROWSER && let Some(trigger) = sub_ctx.trigger_el.peek().as_ref() {
            restore_focus(trigger);
        }
    });
    let on_outside_pointer = use_callback(move |_: bool| {
        let target = bar_ctx.last_pointer_target.peek().borrow().clone();
        let in_ancestor = target
            .as_ref()
            .is_some_and(|node| is_ancestor_panel_of(&bar_ctx.open_panels.peek(), panel_id, node));
        let in_trigger = target.as_ref().is_some_and(|node| {
            is_in_enabled_menubar_trigger(bar_ctx.root_el.peek().as_ref(), node)
        });
        match classify_sub_outside_pointer(in_ancestor, in_trigger) {
            OutsideAction::CloseSubOnly | OutsideAction::SwitchTrigger => {
                sub_ctx.set_open.call(false);
            }
            OutsideAction::CloseAll => {
                sub_ctx.set_open.call(false);
                bar_ctx.interacted_outside.set(true);
                bar_ctx.set_open_value.call(String::new());
            }
        }
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(sub_ctx.trigger_el.into()),
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let on_keydown = use_callback(move |event: KeyboardEvent| {
        handle_panel_keydown(&event, panel_ctx, bar_ctx, Some(sub_ctx));
    });

    let base = attributes!(div {
        id: (sub_ctx.content_id)(),
        role: "menu",
        dir: bar_ctx.dir.as_str(),
        class: "v-menu",
        tabindex: "-1",
        style: "outline:none",
        aria_orientation: "vertical",
        aria_labelledby: (sub_ctx.trigger_id)(),
        "data-slot": "menubar-sub-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": preferred_side.as_str(),
        "data-align": "start",
        "data-orientation": "vertical",
        "data-radix-menu-content": "",
        "data-radix-menubar-content": "",
        onmounted: on_content_mount,
        onkeydown: on_keydown,
        onpointerenter: move |_| {
            sub_ctx.parent_panel.sub_close_timer.set(None);
            sub_ctx.close_timer.set(None);
        },
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: bar_ctx.dir.as_str(),
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div { ..merged,
                ScrollAreaList { {children} }
            }
        }
    }
}

/// Groups related menu items under an optional [`MenubarLabel`].
#[component]
pub fn MenubarGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        role: "group",
        "data-slot": "menubar-group",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Non-interactive heading labeling a group of menu items.
#[component]
pub fn MenubarLabel(
    /// Indents the heading to align with rows that carry leading indicators.
    #[props(default)]
    inset: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-menu__group",
        "data-slot": "menubar-label",
        "data-part": "group",
        "data-inset": inset.then_some("true"),
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Action row inside a [`MenubarContent`] or [`MenubarSubContent`].
#[component]
pub fn MenubarItem(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Visual tone (`Default` or `Danger`).
    #[props(default)]
    variant: MenubarItemVariant,
    /// Optional adornment mode or override configuration.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity string for deterministic adornment resolution.
    adornment_id: Option<String>,
    /// Text identity fallback used for deterministic adornment resolution.
    text_value: Option<String>,
    /// Set to `true` when `children` already include an explicit icon or adornment.
    #[props(default)]
    has_visual: bool,
    /// Indents the row label to align with rows that carry leading indicators.
    #[props(default)]
    inset: bool,
    /// Disables selection and skips this item during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called when the user selects this item via pointer or keyboard.
    #[props(default)]
    on_select: Callback<()>,
    /// Optional mounted handler forwarded alongside morph setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional pointermove handler forwarded alongside highlight tracking.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional pointerleave handler forwarded alongside highlight cleanup.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Optional click handler forwarded alongside selection.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside highlight tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded alongside Enter/Space selection.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let bar_ctx = use_context::<MenubarContext>();
    let mut panel_ctx = use_context::<MenuPanelContext>();
    let item_id = use_hook(|| NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed));
    let mut item_el = use_signal(|| None::<HtmlElement>);
    let morph = use_morph(MorphCategory::Nav);

    let mount_item = use_behaviour(move |el| {
        item_el.set(Some(el));
        struct Clear {
            item_el: Signal<Option<HtmlElement>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.item_el.try_write().map(|mut slot| *slot = None);
            }
        }
        Clear { item_el }
    });

    let is_disabled = disabled();
    let is_highlighted = !is_disabled && (panel_ctx.highlighted_id)() == Some(item_id);
    let class = match variant {
        MenubarItemVariant::Default => "v-menu__item",
        MenubarItemVariant::Danger => "v-menu__item -danger",
    };
    let id_attr = find_attr_text(&attributes, "id");
    let identity = adornment_id.or(text_value).or(id_attr).unwrap_or_default();

    let base = attributes!(div {
        role: "menuitem",
        class,
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "menubar-item",
        "data-part": "item",
        "data-inset": inset.then_some("true"),
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_item.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onpointermove: move |event: PointerEvent| {
            if let Some(handler) = onpointermove {
                handler.call(event);
            }
            if *disabled.peek() {
                return;
            }
            if let Some(el) = item_el.peek().as_ref() {
                let _ = el.focus();
            }
            panel_ctx.highlighted_id.set(Some(item_id));
            if panel_ctx.active_sub_id.peek().is_some() {
                let mut active = panel_ctx.active_sub_id;
                let mut close_timer = panel_ctx.sub_close_timer;
                close_timer.set(Some(timer::after(SUB_CLOSE_DELAY_MS, move || {
                    close_timer.set(None);
                    active.set(None);
                })));
            }
        },
        onpointerleave: move |event: PointerEvent| {
            if let Some(handler) = onpointerleave {
                handler.call(event);
            }
            if *panel_ctx.highlighted_id.peek() == Some(item_id) {
                panel_ctx.highlighted_id.set(None);
                if *panel_ctx.is_open.peek() && let Some(panel) = panel_ctx.content_el.peek().as_ref() {
                    let _ = panel.focus();
                }
            }
        },
        onclick: move |event: MouseEvent| {
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) || *disabled.peek() {
                return;
            }
            on_select.call(());
            bar_ctx.close_all_menus.call(true);
        },
        onfocus: move |event: FocusEvent| {
            if let Some(handler) = onfocus {
                handler.call(event);
            }
            if !*disabled.peek() {
                panel_ctx.highlighted_id.set(Some(item_id));
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) || *disabled.peek() {
                return;
            }
            if !is_self_key_event(&event, item_el.peek().as_ref()) {
                return;
            }
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                event.prevent_default();
                event.stop_propagation();
                on_select.call(());
                bar_ctx.close_all_menus.call(true);
            }
        },
    });
    let merged = merge(vec![base, attributes]);
    let content = adorn_menu_item(
        children,
        adornment,
        &identity,
        has_visual || r#as.is_some(),
        None,
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { div { ..merged, {content} } },
    }
}

/// Toggleable checkbox row inside a [`MenubarContent`] or [`MenubarSubContent`].
#[component]
pub fn MenubarCheckboxItem(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Controlled check state.
    checked: ReadSignal<Option<CheckboxState>>,
    /// Initial check state when uncontrolled.
    #[props(default = CheckboxState::Unchecked)]
    default_checked: CheckboxState,
    /// Called with the next state when toggled.
    #[props(default)]
    on_checked_change: Callback<CheckboxState>,
    /// Optional adornment mode or override configuration.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity string for deterministic adornment resolution.
    adornment_id: Option<String>,
    /// Text identity fallback used for deterministic adornment resolution.
    text_value: Option<String>,
    /// Set to `true` when `children` already include an explicit icon or adornment.
    #[props(default)]
    has_visual: bool,
    /// Disables toggling and skips this item during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called when the user selects this item.
    #[props(default)]
    on_select: Callback<()>,
    /// Optional mounted handler forwarded alongside morph setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional pointermove handler forwarded alongside highlight tracking.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional pointerleave handler forwarded alongside highlight cleanup.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Optional click handler forwarded alongside toggling.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside highlight tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded alongside Enter/Space toggling.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let bar_ctx = use_context::<MenubarContext>();
    let mut panel_ctx = use_context::<MenuPanelContext>();
    let (state, set_state) = use_controlled(checked, default_checked, on_checked_change);
    let item_id = use_hook(|| NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed));
    let mut item_el = use_signal(|| None::<HtmlElement>);
    let morph = use_morph(MorphCategory::Nav);

    let mount_item = use_behaviour(move |el| {
        item_el.set(Some(el));
        struct Clear {
            item_el: Signal<Option<HtmlElement>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.item_el.try_write().map(|mut slot| *slot = None);
            }
        }
        Clear { item_el }
    });

    let current = state();
    let is_disabled = disabled();
    let is_highlighted = !is_disabled && (panel_ctx.highlighted_id)() == Some(item_id);
    let show_indicator = current != CheckboxState::Unchecked;
    let id_attr = find_attr_text(&attributes, "id");
    let identity = adornment_id.or(text_value).or(id_attr).unwrap_or_default();

    let toggle = use_callback(move |()| {
        let next = toggle_checkbox_state(*state.peek());
        set_state.call(next);
        on_select.call(());
        bar_ctx.close_all_menus.call(true);
    });

    let base = attributes!(div {
        role: "menuitemcheckbox",
        class: "v-menu__item",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_checked: checked_aria_str(current),
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "menubar-checkbox-item",
        "data-part": "item",
        "data-state": checked_state_str(current),
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_item.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onpointermove: move |event: PointerEvent| {
            if let Some(handler) = onpointermove {
                handler.call(event);
            }
            if *disabled.peek() {
                return;
            }
            if let Some(el) = item_el.peek().as_ref() {
                let _ = el.focus();
            }
            panel_ctx.highlighted_id.set(Some(item_id));
            if panel_ctx.active_sub_id.peek().is_some() {
                let mut active = panel_ctx.active_sub_id;
                let mut close_timer = panel_ctx.sub_close_timer;
                close_timer.set(Some(timer::after(SUB_CLOSE_DELAY_MS, move || {
                    close_timer.set(None);
                    active.set(None);
                })));
            }
        },
        onpointerleave: move |event: PointerEvent| {
            if let Some(handler) = onpointerleave {
                handler.call(event);
            }
            if *panel_ctx.highlighted_id.peek() == Some(item_id) {
                panel_ctx.highlighted_id.set(None);
                if *panel_ctx.is_open.peek() && let Some(panel) = panel_ctx.content_el.peek().as_ref() {
                    let _ = panel.focus();
                }
            }
        },
        onclick: move |event: MouseEvent| {
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) || *disabled.peek() {
                return;
            }
            toggle.call(());
        },
        onfocus: move |event: FocusEvent| {
            if let Some(handler) = onfocus {
                handler.call(event);
            }
            if !*disabled.peek() {
                panel_ctx.highlighted_id.set(Some(item_id));
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) || *disabled.peek() {
                return;
            }
            if !is_self_key_event(&event, item_el.peek().as_ref()) {
                return;
            }
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                event.prevent_default();
                event.stop_propagation();
                toggle.call(());
            }
        },
    });
    let merged = merge(vec![base, attributes]);
    let trailing = rsx! {
        span { class: "v-menu__check", "aria-hidden": "true",
            if show_indicator {
                span {
                    "data-slot": "menubar-item-indicator",
                    "data-part": "indicator",
                    "data-state": checked_state_str(current),
                    AnimatedIcon { icon: icons::CHECK, preset: IconMotion::Validation, size: IconSize::Default }
                }
            }
        }
    };
    let content = adorn_menu_item(
        children,
        adornment,
        &identity,
        has_visual || r#as.is_some(),
        Some(trailing),
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { div { ..merged, {content} } },
    }
}

/// Exclusive selection group for [`MenubarRadioItem`] rows.
#[component]
pub fn MenubarRadioGroup(
    /// Controlled selected value.
    value: ReadSignal<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(default)]
    default_value: String,
    /// Called when the selected radio item changes.
    #[props(default)]
    on_value_change: Callback<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (current, set_value) = use_controlled(value, default_value, on_value_change);
    use_context_provider(|| MenubarRadioGroupContext {
        value: current,
        set_value,
    });
    let base = attributes!(div {
        role: "group",
        "data-slot": "menubar-radiogroup",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Radio option row inside a [`MenubarRadioGroup`].
#[component]
pub fn MenubarRadioItem(
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Value identifying this option inside [`MenubarRadioGroup`].
    value: String,
    /// Optional adornment mode or override configuration.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity string for deterministic adornment resolution.
    adornment_id: Option<String>,
    /// Text identity fallback used for deterministic adornment resolution.
    text_value: Option<String>,
    /// Set to `true` when `children` already include an explicit icon or adornment.
    #[props(default)]
    has_visual: bool,
    /// Disables selection and skips this item during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called when the user selects this item.
    #[props(default)]
    on_select: Callback<()>,
    /// Optional mounted handler forwarded alongside morph setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional pointermove handler forwarded alongside highlight tracking.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional pointerleave handler forwarded alongside highlight cleanup.
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Optional click handler forwarded alongside selection.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Optional focus handler forwarded alongside highlight tracking.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional keydown handler forwarded alongside Enter/Space selection.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let bar_ctx = use_context::<MenubarContext>();
    let mut panel_ctx = use_context::<MenuPanelContext>();
    let radio_ctx = use_context::<MenubarRadioGroupContext>();
    let item_id = use_hook(|| NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed));
    let mut item_el = use_signal(|| None::<HtmlElement>);
    let morph = use_morph(MorphCategory::Nav);

    let mount_item = use_behaviour(move |el| {
        item_el.set(Some(el));
        struct Clear {
            item_el: Signal<Option<HtmlElement>>,
        }
        impl Drop for Clear {
            fn drop(&mut self) {
                let _ = self.item_el.try_write().map(|mut slot| *slot = None);
            }
        }
        Clear { item_el }
    });

    let is_checked = (radio_ctx.value)() == value;
    let is_disabled = disabled();
    let is_highlighted = !is_disabled && (panel_ctx.highlighted_id)() == Some(item_id);
    let id_attr = find_attr_text(&attributes, "id");
    let identity = adornment_id.or(text_value).or(id_attr).unwrap_or_default();

    let select = use_callback(move |()| {
        radio_ctx.set_value.call(value.clone());
        on_select.call(());
        bar_ctx.close_all_menus.call(true);
    });

    let base = attributes!(div {
        role: "menuitemradio",
        class: "v-menu__item",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_checked: if is_checked { "true" } else { "false" },
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "menubar-radio-item",
        "data-part": "item",
        "data-state": if is_checked { "checked" } else { "unchecked" },
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            mount_item.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onpointermove: move |event: PointerEvent| {
            if let Some(handler) = onpointermove {
                handler.call(event);
            }
            if *disabled.peek() {
                return;
            }
            if let Some(el) = item_el.peek().as_ref() {
                let _ = el.focus();
            }
            panel_ctx.highlighted_id.set(Some(item_id));
            if panel_ctx.active_sub_id.peek().is_some() {
                let mut active = panel_ctx.active_sub_id;
                let mut close_timer = panel_ctx.sub_close_timer;
                close_timer.set(Some(timer::after(SUB_CLOSE_DELAY_MS, move || {
                    close_timer.set(None);
                    active.set(None);
                })));
            }
        },
        onpointerleave: move |event: PointerEvent| {
            if let Some(handler) = onpointerleave {
                handler.call(event);
            }
            if *panel_ctx.highlighted_id.peek() == Some(item_id) {
                panel_ctx.highlighted_id.set(None);
                if *panel_ctx.is_open.peek() && let Some(panel) = panel_ctx.content_el.peek().as_ref() {
                    let _ = panel.focus();
                }
            }
        },
        onclick: move |event: MouseEvent| {
            if let Some(handler) = onclick {
                handler.call(event.clone());
            }
            if is_mouse_default_prevented(&event) || *disabled.peek() {
                return;
            }
            select.call(());
        },
        onfocus: move |event: FocusEvent| {
            if let Some(handler) = onfocus {
                handler.call(event);
            }
            if !*disabled.peek() {
                panel_ctx.highlighted_id.set(Some(item_id));
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if let Some(handler) = onkeydown {
                handler.call(event.clone());
            }
            if is_key_default_prevented(&event) || *disabled.peek() {
                return;
            }
            if !is_self_key_event(&event, item_el.peek().as_ref()) {
                return;
            }
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                event.prevent_default();
                event.stop_propagation();
                select.call(());
            }
        },
    });
    let merged = merge(vec![base, attributes]);
    let trailing = rsx! {
        span { class: "v-menu__check", "aria-hidden": "true",
            if is_checked {
                span {
                    "data-slot": "menubar-item-indicator",
                    "data-part": "indicator",
                    "data-state": "checked",
                    AnimatedIcon { icon: icons::DOT, preset: IconMotion::Validation, size: IconSize::Default }
                }
            }
        }
    };
    let content = adorn_menu_item(
        children,
        adornment,
        &identity,
        has_visual || r#as.is_some(),
        Some(trailing),
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { div { ..merged, {content} } },
    }
}

/// Visual divider separating groups of menu items.
#[component]
pub fn MenubarSeparator(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        role: "separator",
        class: "v-menu__sep",
        aria_orientation: "horizontal",
        "data-slot": "menubar-separator",
        "data-part": "separator",
    });
    rsx! {
        div { ..merge(vec![base, attributes]) }
    }
}

/// Trailing keyboard shortcut hint aligned to the end of a menu item.
#[component]
pub fn MenubarShortcut(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": "menubar-shortcut",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roving_index_skips_disabled_and_respects_loop() {
        let enabled = [true, false, true, true];
        assert_eq!(next_enabled_index(Some(0), &enabled, 1, true), Some(2));
        assert_eq!(next_enabled_index(Some(3), &enabled, 1, true), Some(0));
        assert_eq!(next_enabled_index(Some(3), &enabled, 1, false), None);
        assert_eq!(next_enabled_index(Some(0), &enabled, -1, true), Some(3));
        assert_eq!(next_enabled_index(Some(0), &enabled, -1, false), None);
        assert_eq!(next_enabled_index(None, &enabled, 1, true), Some(0));
        assert_eq!(next_enabled_index(None, &enabled, -1, true), Some(3));
        assert_eq!(next_enabled_index(Some(0), &[false, false], 1, true), None);
    }

    #[test]
    fn trigger_nav_flips_horizontal_arrows_in_rtl() {
        assert!(matches!(
            resolve_trigger_nav("ArrowRight", MenubarDir::Ltr),
            Some(TriggerNav::Step(1))
        ));
        assert!(matches!(
            resolve_trigger_nav("ArrowLeft", MenubarDir::Ltr),
            Some(TriggerNav::Step(-1))
        ));
        assert!(matches!(
            resolve_trigger_nav("ArrowRight", MenubarDir::Rtl),
            Some(TriggerNav::Step(-1))
        ));
        assert!(matches!(
            resolve_trigger_nav("ArrowLeft", MenubarDir::Rtl),
            Some(TriggerNav::Step(1))
        ));
        assert!(matches!(
            resolve_trigger_nav("Home", MenubarDir::Ltr),
            Some(TriggerNav::First)
        ));
        assert!(matches!(
            resolve_trigger_nav("End", MenubarDir::Ltr),
            Some(TriggerNav::Last)
        ));
        assert!(resolve_trigger_nav("ArrowDown", MenubarDir::Ltr).is_none());
    }

    #[test]
    fn typeahead_wraps_and_skips_disabled_items() {
        let labels = vec![
            "New notebook".to_owned(),
            "Notes".to_owned(),
            "Rename".to_owned(),
            "Next".to_owned(),
        ];
        let enabled = [true, false, true, true];
        assert_eq!(
            next_typeahead_index(&labels, &enabled, "n", Some(0)),
            Some(3)
        );
        assert_eq!(
            next_typeahead_index(&labels, &enabled, "n", Some(3)),
            Some(0)
        );
        assert_eq!(next_typeahead_index(&labels, &enabled, "re", None), Some(2));
        assert_eq!(next_typeahead_index(&labels, &enabled, "z", None), None);
        assert_eq!(next_typeahead_index(&labels, &enabled, " ", None), None);
    }

    #[test]
    fn submenu_outside_pointer_classifies_ancestor_trigger_and_outside() {
        assert_eq!(
            classify_sub_outside_pointer(true, false),
            OutsideAction::CloseSubOnly
        );
        assert_eq!(
            classify_sub_outside_pointer(false, true),
            OutsideAction::SwitchTrigger
        );
        assert_eq!(
            classify_sub_outside_pointer(false, false),
            OutsideAction::CloseAll
        );
        // Ancestor containment takes precedence if somehow both are true.
        assert_eq!(
            classify_sub_outside_pointer(true, true),
            OutsideAction::CloseSubOnly
        );
    }

    #[test]
    fn checkbox_state_transitions_and_aria_strings_match_radix() {
        assert_eq!(
            toggle_checkbox_state(CheckboxState::Unchecked),
            CheckboxState::Checked
        );
        assert_eq!(
            toggle_checkbox_state(CheckboxState::Indeterminate),
            CheckboxState::Checked
        );
        assert_eq!(
            toggle_checkbox_state(CheckboxState::Checked),
            CheckboxState::Unchecked
        );
        assert_eq!(checked_aria_str(CheckboxState::Checked), "true");
        assert_eq!(checked_aria_str(CheckboxState::Unchecked), "false");
        assert_eq!(checked_aria_str(CheckboxState::Indeterminate), "mixed");
        assert_eq!(checked_state_str(CheckboxState::Checked), "checked");
        assert_eq!(checked_state_str(CheckboxState::Unchecked), "unchecked");
        assert_eq!(
            checked_state_str(CheckboxState::Indeterminate),
            "indeterminate"
        );
    }
}
