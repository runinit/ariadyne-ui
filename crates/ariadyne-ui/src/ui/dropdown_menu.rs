//! Action menu anchored to a trigger, with checkbox items, radio groups, and nested submenus.
//!
//! Exports [`DropdownMenu`], [`DropdownMenuCheckboxItem`], [`DropdownMenuContent`],
//! [`DropdownMenuGroup`], [`DropdownMenuItem`], [`DropdownMenuLabel`], [`DropdownMenuPortal`],
//! [`DropdownMenuRadioGroup`], [`DropdownMenuRadioItem`], [`DropdownMenuSeparator`],
//! [`DropdownMenuShortcut`], [`DropdownMenuSub`], [`DropdownMenuSubContent`],
//! [`DropdownMenuSubTrigger`], and [`DropdownMenuTrigger`], plus [`DropdownMenuItemVariant`] and
//! [`Side`], [`Align`], [`Sticky`], and [`Padding`] re-exported from [`crate::position`].
//!
//! Per D5 and D6, this module uses the shared controlled state hook directly rather than
//! wrapping `dioxus_primitives::dropdown_menu::DropdownMenu`. The primitive renders
//! `role="listbox"` / `role="option"` with an extra wrapper `<div>`, omits checkbox items, radio
//! groups, submenus, typeahead, `Escape` single-layer dismissal, collision-aware positioning, and
//! top-layer (`popover="manual"`) presentation.
//!
//! Adaptations from upstream React:
//! - Because Dioxus [`Element`] values are opaque, item components cannot extract text from
//!   children (`itemText`) or detect nested icon elements (`hasItemVisual`). Pass `adornment_id`
//!   or `text_value` (or `id`) to derive deterministic icon identities, and `has_visual: true` when
//!   children already include an icon or custom visual.
//! - Use `r#as: Some(AsChild::new(...))` instead of Radix `asChild` (D11).
//! - Item selection receives `on_select: Callback<()>` and `close_on_select: bool` (default `true`)
//!   rather than a synthetic cancellable `Event`.
//! - Boolean presence attributes (`data-highlighted`, `data-disabled`, `data-inset`, `data-open`)
//!   are emitted as `Option<&'static str>` (`cond.then_some("true")`) to match `tools/css.py`.

#[cfg(test)]
use super::item_adornment::{ItemAdornmentConfig, menu_adornment};
use super::{CheckboxState, Direction};
use super::{
    animated_icon::{StateChevron, StateChevronDirection},
    icon::icons,
    item_adornment::{ItemAdornmentValue, adorn_menu_item},
    menu_shared::{
        MENU_CONTENT_SELECTOR, MenuNavKey, MenuPortalContext, MenuRadioGroupContext,
        SUB_OPEN_DELAY_MS, TypeaheadOptions, active_item_index, aria_checked_str,
        checked_state_str, direct_owned_elements, focus_menu_item_in_viewport, is_sub_close_key,
        item_variant_class, menu_overlay_layer_config, mounted_html_element, render_menu_group,
        render_menu_item_indicator, render_menu_label, render_menu_popper_shell_with_surface,
        render_menu_separator, render_menu_shortcut, render_slot_div, resolve_force_mount,
        resolve_item_identity, roving_index, state_str, sub_preferred_side, use_menu_open_focus,
        use_menu_prefixed_id, use_menu_presence, use_menu_surface_motion, use_menu_uid,
        use_window_pointerdown_capture,
    },
};
use crate::{Controlled, controlled::use_controlled_state};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, MorphCategory, PointerGestureResetGuard, arm_pointer_gesture_reset,
        browser::{dom, timer},
        focus_first_or_self, focus_no_scroll, restore_focus, use_closing_wrapper_passthrough,
        use_modal_pointer_shield, use_morph, use_overlay_layer, use_overlay_position,
        use_scroll_lock,
    },
    position::PositionOptions,
    surface::{SurfaceRole, SurfaceStyle, surface_attributes, use_resolved_surface},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::RefCell, rc::Rc};
use web_sys::{HtmlElement, Node};

pub use crate::position::{Align, Padding, Side, Sticky};

const TYPEAHEAD_RESET_MS: f64 = 1000.0;
const DROPDOWN_ITEM_SELECTOR: &str =
    "[data-part=\"item\"]:not([data-disabled=\"true\"]):not([aria-disabled=\"true\"])";

struct DropdownMenuMarker;
type PortalContext = MenuPortalContext<DropdownMenuMarker>;
type RadioGroupContext = MenuRadioGroupContext<DropdownMenuMarker>;

/// Visual tone for [`DropdownMenuItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DropdownMenuItemVariant {
    /// Standard action item.
    #[default]
    Default,
    /// Destructive action rendered in danger ink.
    Danger,
}

#[derive(Clone, Copy, PartialEq)]
struct RootContext {
    trigger_id: Memo<String>,
    content_id: Memo<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    toggle: Callback<()>,
    trigger: Signal<Option<HtmlElement>>,
    modal: bool,
    dir: Memo<Direction>,
    is_using_keyboard: CopyValue<bool>,
    handled_pointer_down: Signal<bool>,
    interacted_outside: Signal<bool>,
    right_click_outside: Signal<bool>,
    last_pointerdown_target: CopyValue<Option<Node>>,
    menu_contents: Signal<Vec<(usize, HtmlElement)>>,
    sub_portals: Signal<Vec<(usize, SubPortalEntry)>>,
}

#[derive(Clone, Copy, PartialEq)]
struct MenuContentContext {
    content_el: Signal<Option<HtmlElement>>,
    highlighted_id: Signal<Option<usize>>,
    text_values: Signal<Vec<(usize, HtmlElement, String)>>,
    is_sub: bool,
    typeahead: CopyValue<String>,
    typeahead_timer: CopyValue<Option<Rc<RefCell<Option<timer::Timer>>>>>,
    close_menu_root: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
struct SubContext {
    open: Memo<bool>,
    set_open: Callback<bool>,
    trigger_id: Memo<String>,
    content_id: Memo<String>,
    trigger: Signal<Option<HtmlElement>>,
    content: Signal<Option<HtmlElement>>,
    opened_by_keyboard: CopyValue<bool>,
    interacted_outside: CopyValue<bool>,
    parent_menu: MenuContentContext,
}

#[derive(Clone, PartialEq)]
struct SubPortalEntry {
    surface: Option<SurfaceStyle>,
    portal_id: usize,
    root_ctx: RootContext,
    sub_ctx: SubContext,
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TriggerGestureState {
    handled_pointer_down: bool,
}

impl TriggerGestureState {
    fn on_pointer_down(
        &mut self,
        pointer_type: &str,
        primary: bool,
        ctrl: bool,
        disabled: bool,
        open: bool,
    ) -> Option<bool> {
        if pointer_type != "mouse" {
            self.handled_pointer_down = false;
            return None;
        }
        if disabled || !primary || ctrl {
            return None;
        }
        self.handled_pointer_down = true;
        Some(!open)
    }

    fn on_click(&mut self, disabled: bool, open: bool) -> Option<bool> {
        if self.handled_pointer_down {
            self.handled_pointer_down = false;
            return None;
        }
        if disabled {
            return None;
        }
        Some(!open)
    }
}

/// Computes the next enabled item index for vertical menu navigation.
pub(crate) fn next_item_index(
    current: Option<usize>,
    len: usize,
    step: isize,
    loop_focus: bool,
) -> Option<usize> {
    let key = if step >= 0 {
        MenuNavKey::Down
    } else {
        MenuNavKey::Up
    };
    roving_index(current, len, key, loop_focus)
}

/// Matches Radix menu typeahead semantics across enabled item labels.
pub(crate) fn typeahead_match(
    labels: &[&str],
    query: &str,
    current: Option<usize>,
) -> Option<usize> {
    super::menu_shared::typeahead_match(labels, None, query, current, TypeaheadOptions::RADIX)
}

fn direct_menu_items(content: &HtmlElement) -> Vec<HtmlElement> {
    direct_owned_elements(content, DROPDOWN_ITEM_SELECTOR, MENU_CONTENT_SELECTOR, true)
}

fn item_label(el: &HtmlElement, menu_ctx: MenuContentContext) -> String {
    if let Some((_, _, val)) = menu_ctx
        .text_values
        .peek()
        .iter()
        .find(|(_, node, _)| node.is_same_node(Some(el.as_ref())))
        && !val.trim().is_empty()
    {
        return val.clone();
    }
    el.text_content().unwrap_or_default()
}

fn focus_menu_item_at(
    content: &HtmlElement,
    menu_ctx: MenuContentContext,
    target: MenuFocusTarget,
) {
    let items = direct_menu_items(content);
    if items.is_empty() {
        return;
    }
    let current = active_item_index(&items);
    let index = match target {
        MenuFocusTarget::First => Some(0),
        MenuFocusTarget::Last => Some(items.len() - 1),
        MenuFocusTarget::Next => next_item_index(current, items.len(), 1, true),
        MenuFocusTarget::Prev => next_item_index(current, items.len(), -1, true),
        MenuFocusTarget::Typeahead(query) => {
            let labels: Vec<String> = items.iter().map(|el| item_label(el, menu_ctx)).collect();
            let refs: Vec<&str> = labels.iter().map(String::as_str).collect();
            typeahead_match(&refs, query, current)
        }
    };
    if let Some(idx) = index
        && let Some(el) = items.get(idx)
    {
        focus_menu_item_in_viewport(el);
    }
}

fn register_text_value(
    mut menu_ctx: MenuContentContext,
    item_id: usize,
    el: HtmlElement,
    text_value: Option<String>,
) {
    let mut list = menu_ctx.text_values.write();
    list.retain(|(id, _, _)| *id != item_id);
    if let Some(val) = text_value
        && !val.trim().is_empty()
    {
        list.push((item_id, el, val));
    }
}

fn unregister_text_value(mut menu_ctx: MenuContentContext, item_id: usize) {
    let _ = menu_ctx
        .text_values
        .try_write()
        .map(|mut list| list.retain(|(id, _, _)| *id != item_id));
}

enum MenuFocusTarget<'a> {
    First,
    Last,
    Next,
    Prev,
    Typeahead(&'a str),
}

fn clear_typeahead(menu_ctx: MenuContentContext) {
    let mut typeahead = menu_ctx.typeahead;
    let timer_slot = menu_ctx.typeahead_timer;
    typeahead.set(String::new());
    if let Some(cell) = timer_slot.peek().as_ref() {
        *cell.borrow_mut() = None;
    }
}

fn push_typeahead_char(menu_ctx: MenuContentContext, content: &HtmlElement, ch: &str) {
    let mut typeahead = menu_ctx.typeahead;
    let timer_slot = menu_ctx.typeahead_timer;
    let mut next = typeahead.peek().clone();
    next.push_str(ch);
    typeahead.set(next.clone());

    if let Some(cell) = timer_slot.peek().as_ref() {
        let cell_ref = cell.clone();
        let mut typeahead_copy = typeahead;
        *cell.borrow_mut() = Some(timer::after(TYPEAHEAD_RESET_MS, move || {
            let _ = typeahead_copy.try_write().map(|mut s| s.clear());
            let _ = cell_ref.try_borrow_mut().map(|mut t| *t = None);
        }));
    }

    focus_menu_item_at(content, menu_ctx, MenuFocusTarget::Typeahead(&next));
}

fn handle_menu_keydown(
    event: KeyboardEvent,
    menu_ctx: MenuContentContext,
    content_el: Option<HtmlElement>,
    root_ctx: RootContext,
    sub_ctx: Option<SubContext>,
) {
    let Some(content) = content_el else { return };
    if *root_ctx.handled_pointer_down.peek() {
        let mut handled = root_ctx.handled_pointer_down;
        handled.set(false);
    }
    if BROWSER && let Some(target) = dom::document().and_then(|d| d.active_element()) {
        let owner = target.closest("[data-radix-menu-content]").ok().flatten();
        if !owner.is_some_and(|o| o.is_same_node(Some(content.as_ref()))) {
            return;
        }
    }

    let key = event.key();
    let mods = event.modifiers();
    let has_cmd_mod = mods.ctrl() || mods.alt() || mods.meta();

    match key {
        Key::Tab => {
            event.prevent_default();
            event.stop_propagation();
        }
        Key::ArrowDown => {
            event.prevent_default();
            event.stop_propagation();
            let mut kb = root_ctx.is_using_keyboard;
            kb.set(true);
            focus_menu_item_at(&content, menu_ctx, MenuFocusTarget::Next);
        }
        Key::ArrowUp => {
            event.prevent_default();
            event.stop_propagation();
            let mut kb = root_ctx.is_using_keyboard;
            kb.set(true);
            focus_menu_item_at(&content, menu_ctx, MenuFocusTarget::Prev);
        }
        Key::Home => {
            event.prevent_default();
            event.stop_propagation();
            let mut kb = root_ctx.is_using_keyboard;
            kb.set(true);
            focus_menu_item_at(&content, menu_ctx, MenuFocusTarget::First);
        }
        Key::End => {
            event.prevent_default();
            event.stop_propagation();
            let mut kb = root_ctx.is_using_keyboard;
            kb.set(true);
            focus_menu_item_at(&content, menu_ctx, MenuFocusTarget::Last);
        }
        Key::ArrowLeft | Key::ArrowRight => {
            let key_str = if key == Key::ArrowLeft {
                "ArrowLeft"
            } else {
                "ArrowRight"
            };
            if let Some(sub) = sub_ctx
                && is_sub_close_key(key_str, (root_ctx.dir)() == Direction::Rtl)
            {
                event.prevent_default();
                event.stop_propagation();
                let mut kb = root_ctx.is_using_keyboard;
                kb.set(true);
                let mut outside = sub.interacted_outside;
                outside.set(false);
                sub.set_open.call(false);
            }
        }
        Key::Character(ref ch) if !has_cmd_mod && ch.chars().count() == 1 => {
            let is_space = ch == " ";
            if is_space && menu_ctx.typeahead.peek().is_empty() {
                return;
            }
            if BROWSER {
                event.prevent_default();
                event.stop_propagation();
                let mut kb = root_ctx.is_using_keyboard;
                kb.set(true);
                push_typeahead_char(menu_ctx, &content, ch);
            }
        }
        _ => {}
    }
}

fn return_root_focus(mut root_ctx: RootContext) {
    let skip = if root_ctx.modal {
        root_ctx.right_click_outside.try_read().is_ok_and(|v| *v)
    } else {
        root_ctx.interacted_outside.try_read().is_ok_and(|v| *v)
    };
    let _ = root_ctx
        .interacted_outside
        .try_write()
        .map(|mut v| *v = false);
    let _ = root_ctx
        .right_click_outside
        .try_write()
        .map(|mut v| *v = false);
    if !skip
        && let Ok(trigger) = root_ctx.trigger.try_read()
        && let Some(trigger) = trigger.as_ref()
    {
        restore_focus(trigger);
    }
}

fn return_sub_focus(root_ctx: RootContext, sub_ctx: SubContext) {
    let mut outside = sub_ctx.interacted_outside;
    let skip = outside.try_read().is_ok_and(|v| *v) || !root_ctx.open.try_read().is_ok_and(|v| *v);
    let _ = outside.try_write().map(|mut v| *v = false);
    if !skip
        && let Ok(trigger) = sub_ctx.trigger.try_read()
        && let Some(trigger) = trigger.as_ref()
        && trigger.is_connected()
    {
        focus_menu_item_in_viewport(trigger);
    }
}

fn register_menu_content(mut root_ctx: RootContext, id: usize, el: HtmlElement) {
    let mut list = root_ctx.menu_contents.write();
    list.retain(|(existing_id, _)| *existing_id != id);
    list.push((id, el));
}

fn unregister_menu_content(mut root_ctx: RootContext, id: usize) {
    let _ = root_ctx
        .menu_contents
        .try_write()
        .map(|mut list| list.retain(|(existing_id, _)| *existing_id != id));
}

/// Pure context provider for a dropdown menu. Renders no wrapper element around its children.
#[component]
pub fn DropdownMenu(
    /// Controlled open state.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the menu opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Reading direction, inherited when omitted.
    #[props(default)]
    dir: Option<Direction>,
    /// When `true` (default), locks document scrolling while the menu is open.
    #[props(default = true)]
    modal: bool,
    children: Element,
) -> Element {
    let trigger_id = use_menu_prefixed_id("cojeev-dropdown-menu-trigger");
    let content_id = use_menu_prefixed_id("cojeev-dropdown-menu-content");
    let trigger_id = use_memo(move || trigger_id.clone());
    let content_id = use_memo(move || content_id.clone());
    let dir = super::menu_shared::use_menu_direction(dir);

    let (open, set_open) = use_controlled_state(open, default_open, on_open_change);
    let toggle = use_callback(move |()| {
        let next = !*open.peek();
        set_open.call(next);
    });
    let trigger = use_signal(|| None::<HtmlElement>);
    let is_using_keyboard = use_hook(|| CopyValue::new(false));
    let handled_pointer_down = use_signal(|| false);
    let interacted_outside = use_signal(|| false);
    let right_click_outside = use_signal(|| false);
    let last_pointerdown_target = use_hook(|| CopyValue::new(None::<Node>));
    let menu_contents = use_signal(Vec::<(usize, HtmlElement)>::new);
    let sub_portals = use_signal(Vec::<(usize, SubPortalEntry)>::new);

    let root_ctx = RootContext {
        trigger_id,
        content_id,
        open,
        set_open,
        toggle,
        trigger,
        modal,
        dir,
        is_using_keyboard,
        handled_pointer_down,
        interacted_outside,
        right_click_outside,
        last_pointerdown_target,
        menu_contents,
        sub_portals,
    };
    use_context_provider(|| root_ctx);

    // Track pointerdown targets on `window` in the capture phase while open so this always runs
    // before `overlay.rs`'s `document` capture-phase listener. Submenus use the recorded target to
    // distinguish clicks on an ancestor menu from clicks outside the entire menu tree.
    use_window_pointerdown_capture(open, move |target| {
        let mut last = last_pointerdown_target;
        let _ = last.try_write().map(|mut slot| *slot = target);
    });

    rsx! {
        {children}
        SubPortalHost {}
    }
}

#[component]
fn SubPortalHost() -> Element {
    let root_ctx = use_context::<RootContext>();
    let entries = (root_ctx.sub_portals)();
    rsx! {
        for (id, entry) in entries {
            SubPortalItem { key: "{id}", entry }
        }
    }
}

#[component]
fn SubPortalItem(entry: SubPortalEntry) -> Element {
    use_context_provider(|| entry.root_ctx);
    use_context_provider(|| entry.sub_ctx);
    rsx! {
        SubContentInner {
            surface: entry.surface,
            portal_id: entry.portal_id,
            side: entry.side,
            side_offset: entry.side_offset,
            align: entry.align,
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

/// Button that opens and closes the dropdown menu, acting as its positioning anchor.
#[component]
pub fn DropdownMenuTrigger(
    /// Append a [`StateChevron`] that rotates with the open state.
    #[props(default)]
    chevron: bool,
    /// Disables the trigger button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Runs before the pointer gesture opens or closes the menu.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Runs before click activation.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs before keyboard navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut root_ctx = use_context::<RootContext>();
    let is_open = (root_ctx.open)();
    let is_disabled = disabled();
    let controls = is_open.then(|| (root_ctx.content_id)());

    let mount = use_callback(move |event: MountedEvent| {
        root_ctx.trigger.set(mounted_html_element(&event));
    });
    let mut reset_guard = use_hook(|| CopyValue::new(None::<PointerGestureResetGuard>));
    use_drop(move || {
        reset_guard.set(None);
    });
    let on_pointer_down = use_callback(move |event: PointerEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(handler) = onpointerdown {
            handler.call(event.clone());
        }
        if super::event_helpers::is_pointer_default_prevented(&event) {
            super::menu_shared::suppress_trailing_click(
                &event,
                root_ctx.handled_pointer_down,
                reset_guard,
            );
            return;
        }
        let pointer_type = event.data().pointer_type();
        let mods = event.modifiers();
        let primary =
            event.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary);
        let mut state = TriggerGestureState {
            handled_pointer_down: *root_ctx.handled_pointer_down.peek(),
        };
        let next = state.on_pointer_down(
            &pointer_type,
            primary,
            mods.ctrl(),
            is_disabled,
            *root_ctx.open.peek(),
        );
        if state.handled_pointer_down != *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(state.handled_pointer_down);
        }
        let Some(_next_open) = next else {
            return;
        };
        let mut kb = root_ctx.is_using_keyboard;
        kb.set(false);
        let was_open = *root_ctx.open.peek();
        super::menu_shared::suppress_trailing_click(
            &event,
            root_ctx.handled_pointer_down,
            reset_guard,
        );
        root_ctx.toggle.call(());
        if !was_open {
            event.prevent_default();
        }
    });
    let on_click = use_callback(move |event: MouseEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(handler) = onclick {
            handler.call(event.clone());
        }
        if super::event_helpers::is_mouse_default_prevented(&event) {
            return;
        }
        let mut state = TriggerGestureState {
            handled_pointer_down: *root_ctx.handled_pointer_down.peek(),
        };
        let next = state.on_click(is_disabled, *root_ctx.open.peek());
        if state.handled_pointer_down != *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(state.handled_pointer_down);
            reset_guard.set(None);
        }
        if next.is_some() {
            let mut kb = root_ctx.is_using_keyboard;
            kb.set(false);
            root_ctx.toggle.call(());
        }
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if *disabled.peek() {
            return;
        }
        if let Some(handler) = onkeydown {
            handler.call(event.clone());
        }
        if super::event_helpers::is_key_default_prevented(&event) {
            return;
        }
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
            reset_guard.set(None);
        }
        let key = event.key();
        match key {
            Key::Enter => {
                let mut kb = root_ctx.is_using_keyboard;
                kb.set(true);
                event.prevent_default();
                root_ctx.toggle.call(());
            }
            Key::Character(ref ch) if ch == " " => {
                let mut kb = root_ctx.is_using_keyboard;
                kb.set(true);
                event.prevent_default();
                root_ctx.toggle.call(());
            }
            Key::ArrowDown => {
                let mut kb = root_ctx.is_using_keyboard;
                kb.set(true);
                event.prevent_default();
                root_ctx.set_open.call(true);
            }
            _ => {}
        }
    });

    let base = attributes!(button {
        id: (root_ctx.trigger_id)(),
        r#type: "button",
        aria_haspopup: "menu",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        "data-state": state_str(is_open),
        "data-disabled": is_disabled.then_some("true"),
        disabled: is_disabled,
        "data-slot": "dropdown-menu-trigger",
        "data-part": "trigger",
        "data-menu": "",
        onmounted: mount,
        onpointerdown: on_pointer_down,
        onclick: on_click,
        onkeydown: on_key_down,
    });
    let merged = merge(vec![base, attributes]);
    let content = rsx! {
        {children}
        if chevron {
            StateChevron { open: is_open }
        }
    };

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { button { ..merged, {content} } },
    }
}

/// Provides optional `force_mount` context for [`DropdownMenuContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// an external portal container.
#[component]
pub fn DropdownMenuPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext::new(force_mount));
    rsx! { {children} }
}

/// Floating root menu panel anchored to [`DropdownMenuTrigger`].
#[component]
pub fn DropdownMenuContent(
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Preferred side relative to the trigger.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Distance in pixels from the trigger along the main axis.
    #[props(default = 6.0)]
    side_offset: f64,
    /// Preferred alignment along the cross axis.
    #[props(default = Align::Center)]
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
    /// Whether collision shifting stops at the anchor edge (`Partial`) or always stays visible
    /// (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the overlay when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`DropdownMenuPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root_ctx = use_context::<RootContext>();
    let force_mount = resolve_force_mount::<DropdownMenuMarker>(force_mount);
    let presence = use_menu_presence(root_ctx.open, force_mount);

    if !presence.should_mount {
        return rsx! {};
    }

    rsx! {
        DropdownMenuContentInner {
            surface,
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
            on_exit_complete: presence.on_exit_complete,
            attributes,
            {children}
        }
    }
}

#[component]
fn DropdownMenuContentInner(
    surface: Option<SurfaceStyle>,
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
    let surface = use_resolved_surface(surface, None, SurfaceRole::Overlay);
    let has_cut_face = surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let mut root_ctx = use_context::<RootContext>();
    let is_open = (root_ctx.open)();
    let open_signal: ReadSignal<bool> = root_ctx.open.into();

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let highlighted_id = use_signal(|| None::<usize>);
    let text_values = use_signal(Vec::<(usize, HtmlElement, String)>::new);
    let typeahead = use_hook(|| CopyValue::new(String::new()));
    let typeahead_timer =
        use_hook(|| CopyValue::new(Some(Rc::new(RefCell::new(None::<timer::Timer>)))));
    let close_menu_root = use_callback(move |()| {
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }
        root_ctx.interacted_outside.set(false);
        root_ctx.right_click_outside.set(false);
        root_ctx.set_open.call(false);
    });

    let menu_ctx = MenuContentContext {
        content_el,
        highlighted_id,
        text_values,
        is_sub: false,
        typeahead,
        typeahead_timer,
        close_menu_root,
    };
    use_context_provider(|| menu_ctx);

    // Locking the body can move the trigger. Measure after the lock and motion setup.
    let scroll_lock_active = use_memo(move || root_ctx.modal && (root_ctx.open)());
    use_scroll_lock(scroll_lock_active.into());
    let surface_mount = use_menu_surface_motion(open_signal, force_mount, on_exit_complete);

    let options = crate::motion::use_position_options(PositionOptions {
        side,
        align,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        rtl: (root_ctx.dir)() == Direction::Rtl,
        ..PositionOptions::default()
    });

    use_overlay_position(
        root_ctx.trigger.into(),
        wrapper_el.into(),
        content_el.into(),
        options,
        "dropdown-menu",
        portal,
        hide_when_detached,
    );

    let defer_focus_return = use_signal(|| false);
    let mut outside_shield_guard = use_hook(|| CopyValue::new(None::<PointerGestureResetGuard>));
    // Keep body `pointer-events: none` until unmount when animated-closing after a primary outside
    // click so its subsequent `mousedown` does not blur the trigger before focus settles.
    let body_pe_active =
        use_memo(move || root_ctx.modal && ((root_ctx.open)() || defer_focus_return()));
    use_modal_pointer_shield(body_pe_active.into(), portal, content_el.into());
    use_closing_wrapper_passthrough(open_signal, wrapper_el.into());

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        wrapper_el.set(mounted_html_element(&event));
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        surface_mount.call(event.clone());
        let el = mounted_html_element(&event);
        if let Some(ref html_el) = el {
            register_menu_content(root_ctx, 0, html_el.clone());
        }
        content_el.set(el);
    });

    use_drop(move || {
        unregister_menu_content(root_ctx, 0);
        if let Ok(slot) = typeahead_timer.try_read()
            && let Some(cell) = slot.as_ref()
        {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    // Focus the first enabled item when opened via keyboard, or the menu container on mouse open.
    use_menu_open_focus(root_ctx.open, content_el, move |content| {
        if *root_ctx.is_using_keyboard.peek() {
            let items = direct_menu_items(&content);
            if let Some(first) = items.first() {
                focus_menu_item_in_viewport(first);
            } else {
                focus_first_or_self(&content);
            }
        } else {
            focus_no_scroll(&content);
        }
    });

    // Return focus to the trigger when closing unless dismissed by outside interaction.
    // On a primary outside click while modal, defer focus return until unmount (after the click's
    // `mousedown` on `<html>` has completed so Chromium does not immediately blur the trigger).
    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (root_ctx.open)();
        let prev = was_open.replace(open);
        if open {
            outside_shield_guard.set(None);
            if *defer_focus_return.peek() {
                let mut d = defer_focus_return;
                d.set(false);
            }
        } else if prev && BROWSER && !*defer_focus_return.peek() {
            return_root_focus(root_ctx);
        }
    });
    use_drop(move || {
        let _ = outside_shield_guard.try_write().map(|mut g| *g = None);
        let was = was_open.try_read().is_ok_and(|v| *v);
        let deferred = defer_focus_return.try_read().is_ok_and(|v| *v);
        if (was || deferred) && BROWSER {
            return_root_focus(root_ctx);
        }
    });

    let on_escape = use_callback(move |()| {
        outside_shield_guard.set(None);
        let mut d = defer_focus_return;
        d.set(false);
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }
        root_ctx.interacted_outside.set(false);
        root_ctx.right_click_outside.set(false);
        root_ctx.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |is_right_click: bool| {
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }
        if root_ctx.modal {
            root_ctx.right_click_outside.set(is_right_click);
            if !is_right_click && !force_mount {
                let mut d = defer_focus_return;
                d.set(true);
                let mut defer_for_reset = defer_focus_return;
                let guard = arm_pointer_gesture_reset(move || {
                    if defer_for_reset.try_read().is_ok_and(|v| *v) {
                        let _ = defer_for_reset.try_write().map(|mut v| *v = false);
                        if BROWSER {
                            return_root_focus(root_ctx);
                        }
                    }
                });
                outside_shield_guard.set(Some(guard));
            }
        } else {
            root_ctx.interacted_outside.set(true);
        }
        root_ctx.set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(root_ctx.trigger.into()),
        menu_overlay_layer_config(false),
        on_escape,
        on_outside_pointer,
    );

    let on_key_down = use_callback(move |event: KeyboardEvent| {
        handle_menu_keydown(event, menu_ctx, content_el.peek().clone(), root_ctx, None);
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if !BROWSER {
            return;
        }
        if let Some(content) = content_el.peek().as_ref() {
            let active = dom::document().and_then(|d| d.active_element());
            if !active.is_some_and(|el| content.contains(Some(&el))) {
                clear_typeahead(menu_ctx);
            }
        }
    });

    let mut base = attributes!(div {
        class: "v-menu",
        id: (root_ctx.content_id)(),
        role: "menu",
        aria_orientation: "vertical",
        aria_labelledby: (root_ctx.trigger_id)(),
        dir: (root_ctx.dir)().as_str(),
        tabindex: "-1",
        "data-slot": "dropdown-menu-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-orientation": "vertical",
        "data-radix-menu-content": "",
        onmounted: on_content_mount,
        onkeydown: on_key_down,
        onblur: on_blur,
    });
    if !has_cut_face {
        base.push(style("outline", "none"));
    }
    base.push(style(
        "pointer-events",
        if is_open { "auto" } else { "none" },
    ));
    let merged = merge(vec![
        base,
        surface_attributes(surface, SurfaceRole::Overlay),
        attributes,
    ]);

    render_menu_popper_shell_with_surface(
        (root_ctx.dir)().as_str(),
        portal,
        on_wrapper_mount,
        merged,
        has_cut_face,
        children,
    )
}

/// Pure context provider for a nested submenu.
#[component]
pub fn DropdownMenuSub(
    /// Controlled open state for this submenu.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever this submenu opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    children: Element,
) -> Element {
    let root_ctx = use_context::<RootContext>();
    let parent_menu = use_context::<MenuContentContext>();
    let trigger_id = use_menu_prefixed_id("cojeev-dropdown-menu-sub-trigger");
    let content_id = use_menu_prefixed_id("cojeev-dropdown-menu-sub-content");
    let trigger_id = use_memo(move || trigger_id.clone());
    let content_id = use_memo(move || content_id.clone());

    let (open, set_open) = use_controlled_state(open, default_open, on_open_change);
    let trigger = use_signal(|| None::<HtmlElement>);
    let content = use_signal(|| None::<HtmlElement>);
    let opened_by_keyboard = use_hook(|| CopyValue::new(false));
    let interacted_outside = use_hook(|| CopyValue::new(false));

    // Close submenu automatically when the root menu closes.
    use_effect(move || {
        if !(root_ctx.open)() && *open.peek() {
            let mut outside = interacted_outside;
            outside.set(true);
            set_open.call(false);
        }
    });

    use_context_provider(|| SubContext {
        open,
        set_open,
        trigger_id,
        content_id,
        trigger,
        content,
        opened_by_keyboard,
        interacted_outside,
        parent_menu,
    });

    rsx! { {children} }
}

/// Menu item that opens a nested [`DropdownMenuSubContent`].
#[component]
pub fn DropdownMenuSubTrigger(
    /// Indents the trigger label to align with adorned or checked items.
    #[props(default)]
    inset: bool,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity seed for deterministic adornment resolution.
    #[props(default)]
    adornment_id: Option<String>,
    /// Explicit label text used for typeahead and adornment identity fallback.
    #[props(default)]
    text_value: Option<String>,
    /// Set to `true` when `children` already contains an icon or custom visual.
    #[props(default)]
    has_visual: bool,
    /// Disables this submenu trigger.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root_ctx = use_context::<RootContext>();
    let mut sub_ctx = use_context::<SubContext>();
    let mut parent_menu = sub_ctx.parent_menu;
    let item_id = use_menu_uid();
    let is_disabled = disabled();
    let is_open = (sub_ctx.open)();
    let is_highlighted = (parent_menu.highlighted_id)() == Some(item_id);
    let controls = is_open.then(|| (sub_ctx.content_id)());
    let identity = resolve_item_identity(adornment_id, text_value.clone(), &attributes);
    let tv_for_mount = text_value;
    let open_timer = use_hook(|| CopyValue::new(None::<Rc<RefCell<Option<timer::Timer>>>>));
    if open_timer.peek().is_none() {
        let mut slot = open_timer;
        slot.set(Some(Rc::new(RefCell::new(None))));
    }

    let clear_timer = use_callback(move |()| {
        if let Ok(slot) = open_timer.try_read()
            && let Some(cell) = slot.as_ref()
        {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    use_drop(move || {
        unregister_text_value(parent_menu, item_id);
        if let Ok(slot) = open_timer.try_read()
            && let Some(cell) = slot.as_ref()
        {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    let morph_mount = use_morph(MorphCategory::Nav);
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = mounted_html_element(&event);
        if let Some(ref html_el) = el {
            register_text_value(parent_menu, item_id, html_el.clone(), tv_for_mount.clone());
        }
        sub_ctx.trigger.set(el);
    });

    let on_focus = use_callback(move |_: FocusEvent| {
        if !*disabled.peek() {
            parent_menu.highlighted_id.set(Some(item_id));
        }
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if *parent_menu.highlighted_id.peek() == Some(item_id) {
            parent_menu.highlighted_id.set(None);
        }
    });
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if !BROWSER || is_disabled {
            return;
        }
        if event.data().pointer_type() != "mouse" {
            return;
        }
        if *parent_menu.highlighted_id.peek() != Some(item_id)
            && let Some(el) = sub_ctx.trigger.peek().as_ref()
        {
            focus_no_scroll(el);
        }
        if !*sub_ctx.open.peek()
            && let Some(cell) = open_timer.peek().as_ref()
            && cell.borrow().is_none()
        {
            let cell_ref = cell.clone();
            let mut by_kb = sub_ctx.opened_by_keyboard;
            let mut root_kb = root_ctx.is_using_keyboard;
            let set_open = sub_ctx.set_open;
            *cell.borrow_mut() = Some(timer::after(SUB_OPEN_DELAY_MS, move || {
                let _ = cell_ref.try_borrow_mut().map(|mut t| *t = None);
                let _ = by_kb.try_write().map(|mut v| *v = false);
                let _ = root_kb.try_write().map(|mut v| *v = false);
                set_open.call(true);
            }));
        }
    });
    let on_pointer_leave = use_callback(move |_: PointerEvent| {
        clear_timer.call(());
    });
    let on_click = use_callback(move |event: MouseEvent| {
        if is_disabled {
            return;
        }
        event.stop_propagation();
        clear_timer.call(());
        let mut by_kb = sub_ctx.opened_by_keyboard;
        by_kb.set(false);
        let mut root_kb = root_ctx.is_using_keyboard;
        root_kb.set(false);
        if *parent_menu.highlighted_id.peek() != Some(item_id)
            && let Some(el) = sub_ctx.trigger.peek().as_ref()
        {
            focus_no_scroll(el);
        }
        if !*sub_ctx.open.peek() {
            sub_ctx.set_open.call(true);
        }
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }
        if is_disabled {
            return;
        }
        let open_key = match event.key() {
            Key::ArrowRight => (root_ctx.dir)() != Direction::Rtl,
            Key::ArrowLeft => (root_ctx.dir)() == Direction::Rtl,
            Key::Enter => true,
            Key::Character(ref ch) if ch == " " && parent_menu.typeahead.peek().is_empty() => true,
            _ => false,
        };
        if open_key {
            event.prevent_default();
            event.stop_propagation();
            clear_timer.call(());
            let mut by_kb = sub_ctx.opened_by_keyboard;
            by_kb.set(true);
            let mut root_kb = root_ctx.is_using_keyboard;
            root_kb.set(true);
            if *sub_ctx.open.peek() {
                if BROWSER && let Some(content) = sub_ctx.content.peek().as_ref() {
                    let items = direct_menu_items(content);
                    if let Some(first) = items.first() {
                        focus_menu_item_in_viewport(first);
                    }
                }
            } else {
                sub_ctx.set_open.call(true);
            }
        }
    });

    let base = attributes!(div {
        class: "v-menu__item",
        id: (sub_ctx.trigger_id)(),
        role: "menuitem",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_haspopup: "menu",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "dropdown-menu-sub-trigger",
        "data-part": "item",
        "data-state": state_str(is_open),
        "data-inset": inset.then_some("true"),
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        onmounted: on_mount,
        onfocus: on_focus,
        onblur: on_blur,
        onpointermove: on_pointer_move,
        onpointerleave: on_pointer_leave,
        onclick: on_click,
        onkeydown: on_key_down,
    });
    let merged = merge(vec![base, attributes]);
    let inner = adorn_menu_item(
        children,
        adornment,
        &identity,
        has_visual,
        Some(rsx! {
            StateChevron { open: is_open, direction: StateChevronDirection::Right }
        }),
    );

    render_slot_div(r#as, merged, inner)
}

/// Floating submenu panel anchored to [`DropdownMenuSubTrigger`].
///
/// On wasm with `portal = true`, the wrapper is hoisted to [`DropdownMenu`]'s portal host so
/// open submenus render as sibling top-layer overlays (matching Radix's `document.body` portals).
/// On non-wasm targets (SSR) or when `portal = false`, it renders inline.
#[component]
pub fn DropdownMenuSubContent(
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Preferred side relative to the submenu trigger. Defaults to `Right` (`Left` in RTL).
    side: Option<Side>,
    /// Distance in pixels from the submenu trigger along the main axis.
    #[props(default = 0.0)]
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
    /// Whether collision shifting stops at the anchor edge (`Partial`) or always stays visible
    /// (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the overlay when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override [`DropdownMenuPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut root_ctx = use_context::<RootContext>();
    let sub_ctx = use_context::<SubContext>();
    let force_mount = resolve_force_mount::<DropdownMenuMarker>(force_mount);
    let portal_id = use_menu_uid();
    let resolved_side =
        side.unwrap_or_else(|| sub_preferred_side((root_ctx.dir)() == Direction::Rtl));

    let presence = use_menu_presence(sub_ctx.open, force_mount);
    let should_mount = presence.should_mount;
    let on_exit_complete = presence.on_exit_complete;

    // The browser portal host can sit outside a submenu's own ThemeScope.
    let portal_surface = use_resolved_surface(surface, None, SurfaceRole::Overlay);
    let entry = should_mount.then(|| SubPortalEntry {
        surface: portal_surface,
        portal_id,
        root_ctx,
        sub_ctx,
        side: resolved_side,
        side_offset,
        align,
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

    use_effect(use_reactive(&entry, move |entry| {
        if !BROWSER || !portal {
            return;
        }
        let Some(latest) = entry else {
            if root_ctx
                .sub_portals
                .peek()
                .iter()
                .any(|(id, _)| *id == portal_id)
            {
                root_ctx
                    .sub_portals
                    .write()
                    .retain(|(id, _)| *id != portal_id);
            }
            return;
        };
        let unchanged = root_ctx
            .sub_portals
            .peek()
            .iter()
            .find(|(id, _)| *id == portal_id)
            .is_some_and(|(_, existing)| existing == &latest);
        if !unchanged {
            let mut portals = root_ctx.sub_portals.write();
            if let Some(existing) = portals.iter_mut().find(|(id, _)| *id == portal_id) {
                existing.1 = latest;
            } else {
                portals.push((portal_id, latest));
            }
        }
    }));

    use_drop(move || {
        if BROWSER && portal {
            let _ = root_ctx
                .sub_portals
                .try_write()
                .map(|mut portals| portals.retain(|(id, _)| *id != portal_id));
        }
    });

    if !should_mount || (BROWSER && portal) {
        return rsx! {};
    }

    rsx! {
        SubContentInner {
            surface,
            portal_id,
            side: resolved_side,
            side_offset,
            align,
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
fn SubContentInner(
    surface: Option<SurfaceStyle>,
    portal_id: usize,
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
    let surface = use_resolved_surface(surface, None, SurfaceRole::Overlay);
    let has_cut_face = surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let mut root_ctx = use_context::<RootContext>();
    let mut sub_ctx = use_context::<SubContext>();
    let is_open = (sub_ctx.open)();
    let open_signal: ReadSignal<bool> = sub_ctx.open.into();

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let highlighted_id = use_signal(|| None::<usize>);
    let text_values = use_signal(Vec::<(usize, HtmlElement, String)>::new);
    let typeahead = use_hook(|| CopyValue::new(String::new()));
    let typeahead_timer =
        use_hook(|| CopyValue::new(Some(Rc::new(RefCell::new(None::<timer::Timer>)))));
    let close_menu_root = use_callback(move |()| {
        let mut outside = sub_ctx.interacted_outside;
        outside.set(true);
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }
        root_ctx.interacted_outside.set(false);
        root_ctx.right_click_outside.set(false);
        sub_ctx.set_open.call(false);
        root_ctx.set_open.call(false);
    });

    let menu_ctx = MenuContentContext {
        content_el,
        highlighted_id,
        text_values,
        is_sub: true,
        typeahead,
        typeahead_timer,
        close_menu_root,
    };
    use_context_provider(|| menu_ctx);

    let options = crate::motion::use_position_options(PositionOptions {
        side,
        align,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        rtl: (root_ctx.dir)() == Direction::Rtl,
        ..PositionOptions::default()
    });

    let surface_mount = use_menu_surface_motion(open_signal, force_mount, on_exit_complete);

    use_overlay_position(
        sub_ctx.trigger.into(),
        wrapper_el.into(),
        content_el.into(),
        options,
        "dropdown-menu",
        portal,
        hide_when_detached,
    );

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        wrapper_el.set(mounted_html_element(&event));
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        surface_mount.call(event.clone());
        let el = mounted_html_element(&event);
        if let Some(ref html_el) = el {
            register_menu_content(root_ctx, portal_id, html_el.clone());
        }
        sub_ctx.content.set(el.clone());
        content_el.set(el);
    });

    use_drop(move || {
        unregister_menu_content(root_ctx, portal_id);
        let _ = sub_ctx.content.try_write().map(|mut c| *c = None);
        if let Ok(slot) = typeahead_timer.try_read()
            && let Some(cell) = slot.as_ref()
        {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    // Focus the first enabled item when opened via keyboard.
    use_menu_open_focus(sub_ctx.open, content_el, move |content| {
        if *sub_ctx.opened_by_keyboard.peek() {
            let items = direct_menu_items(&content);
            if let Some(first) = items.first() {
                focus_menu_item_in_viewport(first);
            } else {
                focus_first_or_self(&content);
            }
        }
    });

    // Return focus to the submenu trigger when closing via Escape / ArrowLeft while parent stays open.
    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (sub_ctx.open)();
        let prev = was_open.replace(open);
        if prev && !open && BROWSER {
            return_sub_focus(root_ctx, sub_ctx);
        }
    });
    use_drop(move || {
        if was_open.try_read().is_ok_and(|v| *v) && BROWSER {
            return_sub_focus(root_ctx, sub_ctx);
        }
    });

    // 1st Escape closes ONLY this submenu (returning focus to SubTrigger);
    // 2nd Escape hits the parent menu layer and closes the root menu.
    let on_escape = use_callback(move |()| {
        let mut outside = sub_ctx.interacted_outside;
        outside.set(false);
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }
        sub_ctx.set_open.call(false);
    });
    // Distinguish clicks inside an ancestor menu content (close only submenu) from clicks outside
    // the entire menu tree (close root menu too).
    let on_outside_pointer = use_callback(move |is_right_click: bool| {
        let mut outside = sub_ctx.interacted_outside;
        outside.set(true);
        if *root_ctx.handled_pointer_down.peek() {
            let mut handled = root_ctx.handled_pointer_down;
            handled.set(false);
        }

        let target = root_ctx.last_pointerdown_target.peek().clone();
        let in_root_trigger = target.as_ref().is_some_and(|node| {
            root_ctx
                .trigger
                .peek()
                .as_ref()
                .is_some_and(|el| el.contains(Some(node)))
        });
        let in_ancestor_menu = target.as_ref().is_some_and(|node| {
            root_ctx
                .menu_contents
                .peek()
                .iter()
                .any(|(id, el)| *id != portal_id && el.contains(Some(node)))
        });

        sub_ctx.set_open.call(false);
        if !in_root_trigger && !in_ancestor_menu {
            if root_ctx.modal {
                root_ctx.right_click_outside.set(is_right_click);
            } else {
                root_ctx.interacted_outside.set(true);
            }
            root_ctx.set_open.call(false);
        }
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(sub_ctx.trigger.into()),
        menu_overlay_layer_config(false),
        on_escape,
        on_outside_pointer,
    );

    let on_key_down = use_callback(move |event: KeyboardEvent| {
        handle_menu_keydown(
            event,
            menu_ctx,
            content_el.peek().clone(),
            root_ctx,
            Some(sub_ctx),
        );
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if !BROWSER {
            return;
        }
        if let Some(content) = content_el.peek().as_ref() {
            let active = dom::document().and_then(|d| d.active_element());
            if !active.is_some_and(|el| content.contains(Some(&el))) {
                clear_typeahead(menu_ctx);
            }
        }
    });

    let mut base = attributes!(div {
        class: "v-menu",
        id: (sub_ctx.content_id)(),
        role: "menu",
        aria_orientation: "vertical",
        aria_labelledby: (sub_ctx.trigger_id)(),
        dir: (root_ctx.dir)().as_str(),
        tabindex: "-1",
        "data-slot": "dropdown-menu-sub-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-orientation": "vertical",
        "data-radix-menu-content": "",
        onmounted: on_content_mount,
        onkeydown: on_key_down,
        onblur: on_blur,
    });
    if !has_cut_face {
        base.push(style("outline", "none"));
    }
    base.push(style(
        "pointer-events",
        if is_open { "auto" } else { "none" },
    ));
    let merged = merge(vec![
        base,
        surface_attributes(surface, SurfaceRole::Overlay),
        attributes,
    ]);

    render_menu_popper_shell_with_surface(
        (root_ctx.dir)().as_str(),
        portal,
        on_wrapper_mount,
        merged,
        has_cut_face,
        children,
    )
}

#[component]
fn DropdownMenuItemShell(
    slot: &'static str,
    role: &'static str,
    class: &'static str,
    inset: bool,
    aria_checked: Option<&'static str>,
    data_state: Option<&'static str>,
    adornment: Option<ItemAdornmentValue>,
    adornment_id: Option<String>,
    text_value: Option<String>,
    has_visual: bool,
    disabled: ReadSignal<bool>,
    close_on_select: bool,
    trailing: Option<Element>,
    on_activate: Callback<()>,
    r#as: Option<AsChild>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut menu_ctx = use_context::<MenuContentContext>();
    let item_id = use_menu_uid();
    let is_disabled = disabled();
    let is_highlighted = (menu_ctx.highlighted_id)() == Some(item_id);
    let mut self_el = use_signal(|| None::<HtmlElement>);
    let identity = resolve_item_identity(adornment_id, text_value.clone(), &attributes);
    let tv_for_mount = text_value;

    let morph_mount = use_morph(MorphCategory::Nav);
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = mounted_html_element(&event);
        if let Some(ref html_el) = el {
            register_text_value(menu_ctx, item_id, html_el.clone(), tv_for_mount.clone());
        }
        self_el.set(el);
    });
    use_drop(move || {
        unregister_text_value(menu_ctx, item_id);
    });
    let on_focus = use_callback(move |_: FocusEvent| {
        if !*disabled.peek() {
            menu_ctx.highlighted_id.set(Some(item_id));
        }
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
        }
    });
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if !BROWSER || *disabled.peek() {
            return;
        }
        if event.data().pointer_type() == "mouse"
            && *menu_ctx.highlighted_id.peek() != Some(item_id)
            && let Some(el) = self_el.peek().as_ref()
        {
            focus_no_scroll(el);
        }
    });
    let on_pointer_leave = use_callback(move |event: PointerEvent| {
        if !BROWSER || event.data().pointer_type() != "mouse" {
            return;
        }
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
            if let Some(content) = menu_ctx.content_el.peek().as_ref() {
                focus_no_scroll(content);
            }
        }
    });
    let activate = use_callback(move |()| {
        if *disabled.peek() {
            return;
        }
        on_activate.call(());
        if close_on_select {
            menu_ctx.close_menu_root.call(());
        }
    });
    let on_click = use_callback(move |event: MouseEvent| {
        event.stop_propagation();
        activate.call(());
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if *disabled.peek() {
            return;
        }
        let is_activate = match event.key() {
            Key::Enter => true,
            Key::Character(ref ch) if ch == " " && menu_ctx.typeahead.peek().is_empty() => true,
            _ => false,
        };
        if is_activate {
            event.prevent_default();
            event.stop_propagation();
            activate.call(());
        }
    });

    let base = attributes!(div {
        class,
        role,
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_checked,
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": slot,
        "data-part": "item",
        "data-state": data_state,
        "data-inset": inset.then_some("true"),
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        onmounted: on_mount,
        onfocus: on_focus,
        onblur: on_blur,
        onpointermove: on_pointer_move,
        onpointerleave: on_pointer_leave,
        onclick: on_click,
        onkeydown: on_key_down,
    });
    let merged = merge(vec![base, attributes]);
    let inner = adorn_menu_item(children, adornment, &identity, has_visual, trailing);
    render_slot_div(r#as, merged, inner)
}

/// Actionable item inside a dropdown menu or submenu.
#[component]
pub fn DropdownMenuItem(
    /// Visual tone (`Default` or `Danger`).
    #[props(default)]
    variant: DropdownMenuItemVariant,
    /// Indents the item label to align with adorned or checked items.
    #[props(default)]
    inset: bool,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity seed for deterministic adornment resolution.
    #[props(default)]
    adornment_id: Option<String>,
    /// Explicit label text used for typeahead and adornment identity fallback.
    #[props(default)]
    text_value: Option<String>,
    /// Set to `true` when `children` already contains an icon or custom visual.
    #[props(default)]
    has_visual: bool,
    /// Disables the item.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Close the menu after activating this item.
    #[props(default = true)]
    close_on_select: bool,
    /// Called when the item is activated via pointer click, `Enter`, or `Space`.
    #[props(default)]
    on_select: Callback<()>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        DropdownMenuItemShell {
            slot: "dropdown-menu-item",
            role: "menuitem",
            class: item_variant_class(variant == DropdownMenuItemVariant::Danger),
            inset,
            aria_checked: None,
            data_state: None,
            adornment,
            adornment_id,
            text_value,
            has_visual,
            disabled,
            close_on_select,
            trailing: None,
            on_activate: on_select,
            r#as,
            attributes,
            {children}
        }
    }
}

/// Toggleable checkbox item inside a dropdown menu or submenu.
#[component]
pub fn DropdownMenuCheckboxItem(
    /// Controlled checked state.
    #[props(default, into)]
    checked: Controlled<CheckboxState>,
    /// Initial checked state when uncontrolled.
    #[props(default = CheckboxState::Unchecked)]
    default_checked: CheckboxState,
    /// Called with the next checked state when toggled.
    #[props(default)]
    on_checked_change: Callback<CheckboxState>,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity seed for deterministic adornment resolution.
    #[props(default)]
    adornment_id: Option<String>,
    /// Explicit label text used for typeahead and adornment identity fallback.
    #[props(default)]
    text_value: Option<String>,
    /// Set to `true` when `children` already contains an icon or custom visual.
    #[props(default)]
    has_visual: bool,
    /// Disables the checkbox item.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Close the menu after toggling this item.
    #[props(default = true)]
    close_on_select: bool,
    /// Called when the item is activated.
    #[props(default)]
    on_select: Callback<()>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (checked, set_checked) = use_controlled_state(checked, default_checked, on_checked_change);
    let state = checked();
    let data_state = checked_state_str(state);

    let on_activate = use_callback(move |()| {
        on_select.call(());
        let next = super::menu_shared::toggle_checkbox_state(*checked.peek());
        set_checked.call(next);
    });

    rsx! {
        DropdownMenuItemShell {
            slot: "dropdown-menu-checkbox-item",
            role: "menuitemcheckbox",
            class: "v-menu__item",
            inset: false,
            aria_checked: Some(aria_checked_str(state)),
            data_state: Some(data_state),
            adornment,
            adornment_id,
            text_value,
            has_visual,
            disabled,
            close_on_select,
            trailing: Some(render_menu_item_indicator(
                "dropdown-menu-item-indicator",
                state != CheckboxState::Unchecked,
                data_state,
                icons::CHECK,
            )),
            on_activate,
            r#as,
            attributes,
            {children}
        }
    }
}

/// Group of mutually exclusive [`DropdownMenuRadioItem`]s.
#[component]
pub fn DropdownMenuRadioGroup(
    /// Controlled selected value.
    #[props(default, into)]
    value: Controlled<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called when a radio item is chosen.
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (value, set_value) = use_controlled_state(value, default_value, on_value_change);
    use_context_provider(|| RadioGroupContext::new(value, set_value));
    render_menu_group("dropdown-menu-radiogroup", attributes, children)
}

/// Single choice item inside a [`DropdownMenuRadioGroup`].
#[component]
pub fn DropdownMenuRadioItem(
    /// Value identifying this option within its [`DropdownMenuRadioGroup`].
    #[props(into)]
    value: String,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity seed for deterministic adornment resolution.
    #[props(default)]
    adornment_id: Option<String>,
    /// Explicit label text used for typeahead and adornment identity fallback.
    #[props(default)]
    text_value: Option<String>,
    /// Set to `true` when `children` already contains an icon or custom visual.
    #[props(default)]
    has_visual: bool,
    /// Disables the radio item.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Close the menu after selecting this item.
    #[props(default = true)]
    close_on_select: bool,
    /// Called when the item is activated.
    #[props(default)]
    on_select: Callback<()>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let radio_ctx = use_context::<RadioGroupContext>();
    let is_checked = (radio_ctx.value)().as_ref() == Some(&value);
    let state = if is_checked {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    };
    let value_for_select = value.clone();

    let on_activate = use_callback(move |()| {
        on_select.call(());
        radio_ctx.set_value.call(Some(value_for_select.clone()));
    });

    rsx! {
        DropdownMenuItemShell {
            slot: "dropdown-menu-radio-item",
            role: "menuitemradio",
            class: "v-menu__item",
            inset: false,
            aria_checked: Some(aria_checked_str(state)),
            data_state: Some(checked_state_str(state)),
            adornment,
            adornment_id,
            text_value,
            has_visual,
            disabled,
            close_on_select,
            trailing: Some(render_menu_item_indicator(
                "dropdown-menu-item-indicator",
                is_checked,
                "checked",
                icons::DOT,
            )),
            on_activate,
            r#as,
            attributes,
            {children}
        }
    }
}

/// Logical grouping container for related dropdown menu items.
#[component]
pub fn DropdownMenuGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    render_menu_group("dropdown-menu-group", attributes, children)
}

/// Non-interactive heading labeling a section of menu items.
#[component]
pub fn DropdownMenuLabel(
    /// Indents the label to align with inset items.
    #[props(default)]
    inset: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    render_menu_label("dropdown-menu-label", inset, attributes, children)
}

/// Horizontal divider separating groups of menu items.
#[component]
pub fn DropdownMenuSeparator(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    render_menu_separator("dropdown-menu-separator", attributes)
}

/// Trailing keyboard shortcut hint inside a menu item.
#[component]
pub fn DropdownMenuShortcut(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    render_menu_shortcut("dropdown-menu-shortcut", attributes, children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_item_index_wraps_and_clamps() {
        assert_eq!(next_item_index(None, 0, 1, true), None);
        assert_eq!(next_item_index(None, 4, 1, true), Some(0));
        assert_eq!(next_item_index(None, 4, -1, true), Some(3));
        assert_eq!(next_item_index(Some(0), 4, 1, true), Some(1));
        assert_eq!(next_item_index(Some(3), 4, 1, true), Some(0));
        assert_eq!(next_item_index(Some(3), 4, 1, false), Some(3));
        assert_eq!(next_item_index(Some(0), 4, -1, true), Some(3));
        assert_eq!(next_item_index(Some(0), 4, -1, false), Some(0));
    }

    #[test]
    fn typeahead_matches_prefix_and_cycles_repeated_char() {
        let items = ["Duplicate", "Delete", "Share", "Save"];
        assert_eq!(typeahead_match(&items, "d", None), Some(0));
        assert_eq!(typeahead_match(&items, "d", Some(0)), Some(1));
        assert_eq!(typeahead_match(&items, "dd", Some(0)), Some(1));
        assert_eq!(typeahead_match(&items, "sa", Some(0)), Some(3));
        assert_eq!(typeahead_match(&items, "sh", Some(3)), Some(2));
        assert_eq!(typeahead_match(&items, "z", None), None);
        assert_eq!(typeahead_match(&items, "   ", None), None);
    }

    #[test]
    fn menu_adornment_simplifies_to_single_layer() {
        assert!(matches!(
            menu_adornment(None),
            ItemAdornmentValue::Config(cfg) if cfg.show_background == Some(false) && cfg.show_icon.is_none()
        ));
        assert!(matches!(
            menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_background: Some(true),
                ..ItemAdornmentConfig::default()
            }))),
            ItemAdornmentValue::Config(cfg) if cfg.show_icon == Some(false)
        ));
        assert!(matches!(
            menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_icon: Some(false),
                ..ItemAdornmentConfig::default()
            }))),
            ItemAdornmentValue::Config(cfg) if cfg.show_icon == Some(false)
        ));
        assert!(matches!(
            menu_adornment(Some(ItemAdornmentValue::None)),
            ItemAdornmentValue::None
        ));
    }

    #[test]
    fn trigger_gesture_mouse_open_swallowed_click_escape_then_touch_opens_once() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(true)
        );
        open = true;
        assert!(open);
        assert!(state.handled_pointer_down);

        state.handled_pointer_down = false;
        open = false;
        assert!(!state.handled_pointer_down);

        assert_eq!(
            state.on_pointer_down("touch", true, false, false, open),
            None
        );
        assert!(!state.handled_pointer_down);
        assert_eq!(state.on_click(false, open), Some(true));
        open = true;
        assert!(open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn trigger_gesture_mouse_open_swallowed_click_escape_then_programmatic_click_opens() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(true)
        );
        open = true;
        assert!(open);
        state.handled_pointer_down = false;
        open = false;

        assert_eq!(state.on_click(false, open), Some(true));
        open = true;
        assert!(open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn trigger_gesture_mouse_close_trailing_click_does_not_reopen() {
        let mut state = TriggerGestureState::default();
        let mut open = true;

        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(false)
        );
        open = false;
        assert!(state.handled_pointer_down);

        assert_eq!(state.on_click(false, open), None);
        assert!(!open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn trigger_gesture_touch_pointerdown_then_click_opens_once() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        assert_eq!(
            state.on_pointer_down("touch", true, false, false, open),
            None
        );
        assert!(!state.handled_pointer_down);
        assert_eq!(state.on_click(false, open), Some(true));
        open = true;
        assert_eq!(state.on_click(false, open), Some(false));
        open = false;
        assert!(!open);
        assert!(!state.handled_pointer_down);
    }
}
