//! Action menu anchored to a trigger, with checkbox items, radio groups, and nested submenus.
//!
//! Exports [`DropdownMenu`], [`DropdownMenuCheckboxItem`], [`DropdownMenuContent`],
//! [`DropdownMenuGroup`], [`DropdownMenuItem`], [`DropdownMenuLabel`], [`DropdownMenuPortal`],
//! [`DropdownMenuRadioGroup`], [`DropdownMenuRadioItem`], [`DropdownMenuSeparator`],
//! [`DropdownMenuShortcut`], [`DropdownMenuSub`], [`DropdownMenuSubContent`],
//! [`DropdownMenuSubTrigger`], and [`DropdownMenuTrigger`], plus [`DropdownMenuItemVariant`] and
//! [`Side`], [`Align`], [`Sticky`], and [`Padding`] re-exported from [`crate::position`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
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

use super::{
    animated_icon::{AnimatedIcon, IconMotion, StateChevron, StateChevronDirection},
    icon::icons,
    item_adornment::{ItemAdornmentConfig, ItemAdornmentValue, adorn_item},
    scroll_area::ScrollAreaList,
};
use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER, FlowAppearanceKind, FlowOptions, MorphCategory, OverlayLayerConfig,
        browser::{dom, timer},
        focus_first_or_self, restore_focus, use_flow_appearance, use_flow_group, use_morph,
        use_overlay_layer, use_overlay_position, use_scroll_lock,
    },
    position::PositionOptions,
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, Node};

pub use crate::position::{Align, Padding, Side, Sticky};

static NEXT_MENU_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_ITEM_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_SUB_PORTAL_ID: AtomicUsize = AtomicUsize::new(1);

const TYPEAHEAD_RESET_MS: f64 = 1000.0;
const SUB_OPEN_DELAY_MS: f64 = 100.0;

/// Visual tone for [`DropdownMenuItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
    dir: Memo<String>,
    is_using_keyboard: CopyValue<bool>,
    interacted_outside: Signal<bool>,
    right_click_outside: Signal<bool>,
    last_pointerdown_target: CopyValue<Option<Node>>,
    menu_contents: Signal<Vec<(usize, HtmlElement)>>,
    sub_portals: Signal<Vec<(usize, SubPortalEntry)>>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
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
    mounted: Signal<bool>,
    opened_by_keyboard: CopyValue<bool>,
    interacted_outside: CopyValue<bool>,
    parent_menu: MenuContentContext,
}

#[derive(Clone, Copy)]
struct RadioGroupContext {
    value: Memo<String>,
    set_value: Callback<String>,
}

#[derive(Clone, PartialEq)]
struct SubPortalEntry {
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

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn checked_state_str(checked: bool, indeterminate: bool) -> &'static str {
    if indeterminate {
        "indeterminate"
    } else if checked {
        "checked"
    } else {
        "unchecked"
    }
}

fn next_menu_id(prefix: &str) -> String {
    let id = NEXT_MENU_ID.fetch_add(1, Ordering::Relaxed);
    format!("cojeev-dropdown-menu-{prefix}-{id}")
}

fn next_item_id() -> usize {
    NEXT_ITEM_ID.fetch_add(1, Ordering::Relaxed)
}

struct BodyPointerEventsGuard(());

struct BodyPointerEventsState {
    count: usize,
    previous: String,
}

thread_local! {
    static BODY_POINTER_EVENTS: RefCell<BodyPointerEventsState> = const {
        RefCell::new(BodyPointerEventsState {
            count: 0,
            previous: String::new(),
        })
    };
}

fn acquire_body_pointer_events_none() -> BodyPointerEventsGuard {
    BODY_POINTER_EVENTS.with(|state| {
        let mut state = state.borrow_mut();
        if state.count == 0
            && let Some(body) = dom::document().and_then(|d| d.body())
        {
            state.previous = body
                .style()
                .get_property_value("pointer-events")
                .unwrap_or_default();
            let _ = body.style().set_property("pointer-events", "none");
        }
        state.count += 1;
    });
    BodyPointerEventsGuard(())
}

impl Drop for BodyPointerEventsGuard {
    fn drop(&mut self) {
        let _ = BODY_POINTER_EVENTS.try_with(|state| {
            let mut state = state.borrow_mut();
            state.count = state.count.saturating_sub(1);
            if state.count == 0
                && let Some(body) = dom::document().and_then(|d| d.body())
            {
                let prev = std::mem::take(&mut state.previous);
                if prev.is_empty() {
                    let _ = body.style().remove_property("pointer-events");
                } else {
                    let _ = body.style().set_property("pointer-events", &prev);
                }
            }
        });
    }
}

fn use_body_pointer_events_none(active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<BodyPointerEventsGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER && active() {
            guard.set(Some(acquire_body_pointer_events_none()));
        }
    });
}

/// Simplifies menu adornments to a single layer: a glyph by default, or an explicit silhouette.
fn menu_adornment(value: Option<ItemAdornmentValue>) -> ItemAdornmentValue {
    match value {
        Some(ItemAdornmentValue::None) => ItemAdornmentValue::None,
        Some(ItemAdornmentValue::Custom(el)) => ItemAdornmentValue::Custom(el),
        Some(ItemAdornmentValue::Config(mut cfg)) => {
            let silhouette = cfg.show_background == Some(true) || cfg.show_icon == Some(false);
            if silhouette {
                cfg.show_icon = Some(false);
            } else {
                cfg.show_background = Some(false);
            }
            ItemAdornmentValue::Config(cfg)
        }
        Some(ItemAdornmentValue::Auto) | None => ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_background: Some(false),
            ..ItemAdornmentConfig::default()
        }),
    }
}

fn adorn_menu_item(
    children: Element,
    adornment: Option<ItemAdornmentValue>,
    identity: &str,
    has_visual: bool,
    trailing: Option<Element>,
) -> Element {
    let resolved = if adornment.is_none() && has_visual {
        None
    } else {
        Some(menu_adornment(adornment))
    };
    adorn_item(children, resolved, identity, has_visual, trailing)
}

fn attr_id(attrs: &[Attribute]) -> Option<String> {
    attrs
        .iter()
        .find(|a| a.name == "id")
        .and_then(|a| match &a.value {
            AttributeValue::Text(s) => Some(s.clone()),
            _ => None,
        })
}

fn resolve_item_identity(
    adornment_id: Option<String>,
    text_value: Option<String>,
    attrs: &[Attribute],
) -> String {
    adornment_id
        .or(text_value)
        .or_else(|| attr_id(attrs))
        .unwrap_or_default()
}

/// Computes the next enabled item index for vertical menu navigation.
pub(crate) fn next_item_index(
    current: Option<usize>,
    len: usize,
    step: isize,
    loop_focus: bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    let Some(curr) = current else {
        return Some(if step >= 0 { 0 } else { last });
    };
    let raw = curr as isize + step;
    if raw < 0 {
        Some(if loop_focus { last } else { 0 })
    } else if raw >= len as isize {
        Some(if loop_focus { 0 } else { last })
    } else {
        Some(raw as usize)
    }
}

/// Matches Radix menu typeahead semantics across enabled item labels.
///
/// Repeated single characters cycle through matches starting after `current`; multi-character
/// queries match prefixes starting from `current + 1` (wrapping around).
pub(crate) fn typeahead_match(
    labels: &[&str],
    query: &str,
    current: Option<usize>,
) -> Option<usize> {
    if labels.is_empty() || query.is_empty() {
        return None;
    }
    let normalized = query.trim().to_ascii_lowercase();
    if normalized.is_empty() {
        return None;
    }
    let chars: Vec<char> = normalized.chars().collect();
    let is_repeated = chars.len() > 1 && chars.iter().all(|c| *c == chars[0]);
    let search = if is_repeated {
        chars[0].to_string()
    } else {
        normalized
    };
    let len = labels.len();
    let start = match current {
        Some(idx) if search.chars().count() == 1 || is_repeated => (idx + 1) % len,
        Some(idx) => idx % len,
        None => 0,
    };
    for offset in 0..len {
        let idx = (start + offset) % len;
        let label = labels[idx].trim().to_ascii_lowercase();
        if label.starts_with(&search) {
            return Some(idx);
        }
    }
    None
}

fn direct_menu_items(content: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = content.query_selector_all(
        "[data-part=\"item\"]:not([data-disabled=\"true\"]):not([aria-disabled=\"true\"])",
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..list.length() {
        let Some(node) = list.item(i) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        if el.hidden() {
            continue;
        }
        let owner = el.closest("[data-radix-menu-content]").ok().flatten();
        if owner.is_some_and(|o| o.is_same_node(Some(content.as_ref()))) {
            out.push(el);
        }
    }
    out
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
    let active = dom::document().and_then(|d| d.active_element());
    let current = active.as_ref().and_then(|a| {
        items
            .iter()
            .position(|item| a.is_same_node(Some(item.as_ref())))
    });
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
        let _ = el.focus();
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
        Key::ArrowLeft => {
            if let Some(sub) = sub_ctx {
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
        *root_ctx.right_click_outside.peek()
    } else {
        *root_ctx.interacted_outside.peek()
    };
    let _ = root_ctx
        .interacted_outside
        .try_write()
        .map(|mut v| *v = false);
    let _ = root_ctx
        .right_click_outside
        .try_write()
        .map(|mut v| *v = false);
    if !skip && let Some(trigger) = root_ctx.trigger.peek().as_ref() {
        restore_focus(trigger);
    }
}

fn return_sub_focus(root_ctx: RootContext, sub_ctx: SubContext) {
    let mut outside = sub_ctx.interacted_outside;
    let skip = *outside.peek() || !*root_ctx.open.peek();
    outside.set(false);
    if !skip && let Some(trigger) = sub_ctx.trigger.peek().as_ref() {
        restore_focus(trigger);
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
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the menu opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Text direction (`"ltr"` or `"rtl"`). Defaults to `"ltr"`.
    #[props(default = "ltr".to_string())]
    dir: String,
    /// When `true` (default), locks document scrolling while the menu is open.
    #[props(default = true)]
    modal: bool,
    children: Element,
) -> Element {
    let trigger_id = use_hook(|| next_menu_id("trigger"));
    let content_id = use_hook(|| next_menu_id("content"));
    let trigger_id = use_memo(move || trigger_id.clone());
    let content_id = use_memo(move || content_id.clone());
    let dir_sig = use_signal(move || dir.clone());
    let dir_memo = use_memo(move || dir_sig.read().clone());

    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let toggle = use_callback(move |()| {
        let next = !*open.peek();
        set_open.call(next);
    });
    let trigger = use_signal(|| None::<HtmlElement>);
    let is_using_keyboard = use_hook(|| CopyValue::new(false));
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
        dir: dir_memo,
        is_using_keyboard,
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
    let mut ptr_listener = use_hook(|| CopyValue::new(None::<dom::Listener>));
    use_effect(move || {
        ptr_listener.set(None);
        if !BROWSER || !open() {
            return;
        }
        let Some(window) = dom::window() else {
            return;
        };
        let mut last = last_pointerdown_target;
        ptr_listener.set(Some(dom::capture(
            &window,
            "pointerdown",
            move |e: web_sys::PointerEvent| {
                let target = e.target().and_then(|t| t.dyn_into::<Node>().ok());
                last.set(target);
            },
        )));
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
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        root_ctx.trigger.set(el);
    });
    let on_pointer_down = use_callback(move |event: PointerEvent| {
        if is_disabled {
            return;
        }
        let mods = event.modifiers();
        let primary =
            event.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary);
        if primary && !mods.ctrl() {
            let mut kb = root_ctx.is_using_keyboard;
            kb.set(false);
            let was_open = *root_ctx.open.peek();
            root_ctx.toggle.call(());
            if !was_open {
                event.prevent_default();
            }
        }
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if is_disabled {
            return;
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
        onkeydown: on_key_down,
    });
    let merged = merge(vec![base, attributes]);
    let content = rsx! {
        {children}
        if chevron {
            StateChevron {}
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
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Floating root menu panel anchored to [`DropdownMenuTrigger`].
#[component]
pub fn DropdownMenuContent(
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
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *root_ctx.open.peek());

    use_effect(move || {
        if (force_mount || (root_ctx.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if !force_mount && !(root_ctx.open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        DropdownMenuContentInner {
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
                if !force_mount && !*root_ctx.open.peek() {
                    mounted.set(false);
                }
            },
            attributes,
            {children}
        }
    }
}

#[component]
fn DropdownMenuContentInner(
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
        rtl: (root_ctx.dir)() == "rtl",
    });

    use_overlay_position(
        root_ctx.trigger.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "dropdown-menu",
        portal,
        hide_when_detached,
    );

    let scroll_lock_active = use_memo(move || root_ctx.modal && (root_ctx.open)());
    use_scroll_lock(scroll_lock_active.into());
    // Keep body `pointer-events: none` until unmount when animated-closing so a primary outside
    // click's subsequent `mousedown` does not blur the trigger before focus settles.
    let body_pe_active = use_memo(move || root_ctx.modal && (!force_mount || (root_ctx.open)()));
    use_body_pointer_events_none(body_pe_active.into());

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let group_mount = use_flow_group(FlowOptions {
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
        group_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref html_el) = el {
            register_menu_content(root_ctx, 0, html_el.clone());
        }
        content_el.set(el);
    });

    use_drop(move || {
        unregister_menu_content(root_ctx, 0);
        if let Some(cell) = typeahead_timer.peek().as_ref() {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    // Focus the first enabled item when opened via keyboard, or the menu container on mouse open.
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (root_ctx.open)();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            if *root_ctx.is_using_keyboard.peek() {
                let items = direct_menu_items(&content);
                if let Some(first) = items.first() {
                    let _ = first.focus();
                } else {
                    focus_first_or_self(&content);
                }
            } else {
                let _ = content.focus();
            }
        } else if !open {
            auto_focused.set(false);
        }
    });

    // Return focus to the trigger when closing unless dismissed by outside interaction.
    // On a primary outside click while modal, defer focus return until unmount (after the click's
    // `mousedown` on `<html>` has completed so Chromium does not immediately blur the trigger).
    let mut was_open = use_hook(|| CopyValue::new(false));
    let defer_focus_return = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (root_ctx.open)();
        let prev = was_open.replace(open);
        if prev && !open && BROWSER && !*defer_focus_return.peek() {
            return_root_focus(root_ctx);
        }
    });
    use_drop(move || {
        let was = was_open.try_read().is_ok_and(|v| *v);
        let deferred = defer_focus_return.try_read().is_ok_and(|v| *v);
        if (was || deferred) && BROWSER {
            return_root_focus(root_ctx);
        }
    });

    let on_escape = use_callback(move |()| {
        let mut d = defer_focus_return;
        d.set(false);
        root_ctx.interacted_outside.set(false);
        root_ctx.right_click_outside.set(false);
        root_ctx.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |is_right_click: bool| {
        if root_ctx.modal {
            root_ctx.right_click_outside.set(is_right_click);
            if !is_right_click && !force_mount {
                let mut d = defer_focus_return;
                d.set(true);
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
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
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
        dir: (root_ctx.dir)(),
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
    base.push(style("outline", "none"));
    base.push(style("pointer-events", "auto"));
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: (root_ctx.dir)(),
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div {
                ..merged,
                ScrollAreaList { {children} }
            }
        }
    }
}

/// Pure context provider for a nested submenu.
#[component]
pub fn DropdownMenuSub(
    /// Controlled open state for this submenu.
    open: ReadSignal<Option<bool>>,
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
    let trigger_id = use_hook(|| next_menu_id("sub-trigger"));
    let content_id = use_hook(|| next_menu_id("sub-content"));
    let trigger_id = use_memo(move || trigger_id.clone());
    let content_id = use_memo(move || content_id.clone());

    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let trigger = use_signal(|| None::<HtmlElement>);
    let content = use_signal(|| None::<HtmlElement>);
    let mounted = use_signal(move || *open.peek());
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
        mounted,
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
    let item_id = use_hook(next_item_id);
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
        if let Some(cell) = open_timer.peek().as_ref() {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    use_drop(move || {
        unregister_text_value(parent_menu, item_id);
        if let Some(cell) = open_timer.peek().as_ref() {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    let morph_mount = use_morph(MorphCategory::Nav);
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref html_el) = el {
            register_text_value(parent_menu, item_id, html_el.clone(), tv_for_mount.clone());
        }
        sub_ctx.trigger.set(el);
    });

    let on_focus = use_callback(move |_: FocusEvent| {
        parent_menu.highlighted_id.set(Some(item_id));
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
        if let Some(el) = sub_ctx.trigger.peek().as_ref() {
            let _ = el.focus();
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
                by_kb.set(false);
                root_kb.set(false);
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
        if let Some(el) = sub_ctx.trigger.peek().as_ref() {
            let _ = el.focus();
        }
        if !*sub_ctx.open.peek() {
            sub_ctx.set_open.call(true);
        }
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if is_disabled {
            return;
        }
        let open_key = match event.key() {
            Key::ArrowRight => (root_ctx.dir)() != "rtl",
            Key::ArrowLeft => (root_ctx.dir)() == "rtl",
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
                        let _ = first.focus();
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
            StateChevron { direction: StateChevronDirection::Right }
        }),
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: inner,
        }),
        None => rsx! { div { ..merged, {inner} } },
    }
}

/// Floating submenu panel anchored to [`DropdownMenuSubTrigger`].
///
/// On wasm with `portal = true`, the wrapper is hoisted to [`DropdownMenu`]'s portal host so
/// open submenus render as sibling top-layer overlays (matching Radix's `document.body` portals).
/// On non-wasm targets (SSR) or when `portal = false`, it renders inline.
#[component]
pub fn DropdownMenuSubContent(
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
    let mut sub_ctx = use_context::<SubContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let portal_id = use_hook(|| NEXT_SUB_PORTAL_ID.fetch_add(1, Ordering::Relaxed));
    let resolved_side = side.unwrap_or_else(|| {
        if *root_ctx.dir.peek() == "rtl" {
            Side::Left
        } else {
            Side::Right
        }
    });

    let should_mount = force_mount || (sub_ctx.open)() || (sub_ctx.mounted)();
    use_effect(move || {
        if (force_mount || (sub_ctx.open)()) && !*sub_ctx.mounted.peek() {
            sub_ctx.mounted.set(true);
        }
    });

    let on_exit_complete = use_callback(move |()| {
        if !force_mount && !*sub_ctx.open.peek() {
            sub_ctx.mounted.set(false);
        }
    });

    // Track render revisions so updates to `children` / props propagate to the hoisted host.
    let mut rev = use_hook(|| CopyValue::new(0u64));
    let next_rev = rev.peek().wrapping_add(1);
    rev.set(next_rev);

    let entry = SubPortalEntry {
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
    };

    let entry_cell = use_hook(|| CopyValue::new(None::<SubPortalEntry>));
    let mut entry_slot = entry_cell;
    entry_slot.set(Some(entry));

    use_effect(use_reactive(
        (&next_rev, &should_mount),
        move |(_, mount)| {
            if !BROWSER || !portal {
                return;
            }
            let mut portals = root_ctx.sub_portals.write();
            if mount {
                if let Some(latest) = entry_cell.peek().clone() {
                    if let Some(existing) = portals.iter_mut().find(|(id, _)| *id == portal_id) {
                        existing.1 = latest;
                    } else {
                        portals.push((portal_id, latest));
                    }
                }
            } else {
                portals.retain(|(id, _)| *id != portal_id);
            }
        },
    ));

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
        rtl: (root_ctx.dir)() == "rtl",
    });

    use_overlay_position(
        sub_ctx.trigger.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "dropdown-menu",
        portal,
        hide_when_detached,
    );

    let morph_mount = use_morph(MorphCategory::Surfaces);
    let group_mount = use_flow_group(FlowOptions {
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
        group_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref html_el) = el {
            register_menu_content(root_ctx, portal_id, html_el.clone());
        }
        sub_ctx.content.set(el.clone());
        content_el.set(el);
    });

    use_drop(move || {
        unregister_menu_content(root_ctx, portal_id);
        let _ = sub_ctx.content.try_write().map(|mut c| *c = None);
        if let Some(cell) = typeahead_timer.peek().as_ref() {
            let _ = cell.try_borrow_mut().map(|mut t| *t = None);
        }
    });

    // Focus the first enabled item when opened via keyboard.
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
            if *sub_ctx.opened_by_keyboard.peek() {
                let items = direct_menu_items(&content);
                if let Some(first) = items.first() {
                    let _ = first.focus();
                } else {
                    focus_first_or_self(&content);
                }
            }
        } else if !open {
            auto_focused.set(false);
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
        if *was_open.peek() && BROWSER {
            return_sub_focus(root_ctx, sub_ctx);
        }
    });

    // 1st Escape closes ONLY this submenu (returning focus to SubTrigger);
    // 2nd Escape hits the parent menu layer and closes the root menu.
    let on_escape = use_callback(move |()| {
        let mut outside = sub_ctx.interacted_outside;
        outside.set(false);
        sub_ctx.set_open.call(false);
    });
    // Distinguish clicks inside an ancestor menu content (close only submenu) from clicks outside
    // the entire menu tree (close root menu too).
    let on_outside_pointer = use_callback(move |is_right_click: bool| {
        let mut outside = sub_ctx.interacted_outside;
        outside.set(true);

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
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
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
        dir: (root_ctx.dir)(),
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
    base.push(style("outline", "none"));
    base.push(style("pointer-events", "auto"));
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: (root_ctx.dir)(),
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div {
                ..merged,
                ScrollAreaList { {children} }
            }
        }
    }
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
    let mut menu_ctx = use_context::<MenuContentContext>();
    let item_id = use_hook(next_item_id);
    let is_disabled = disabled();
    let is_highlighted = (menu_ctx.highlighted_id)() == Some(item_id);
    let mut self_el = use_signal(|| None::<HtmlElement>);
    let identity = resolve_item_identity(adornment_id, text_value.clone(), &attributes);
    let tv_for_mount = text_value;

    let morph_mount = use_morph(MorphCategory::Nav);
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref html_el) = el {
            register_text_value(menu_ctx, item_id, html_el.clone(), tv_for_mount.clone());
        }
        self_el.set(el);
    });
    use_drop(move || {
        unregister_text_value(menu_ctx, item_id);
    });
    let on_focus = use_callback(move |_: FocusEvent| {
        menu_ctx.highlighted_id.set(Some(item_id));
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
        }
    });
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if !BROWSER || is_disabled {
            return;
        }
        if event.data().pointer_type() == "mouse"
            && let Some(el) = self_el.peek().as_ref()
        {
            let _ = el.focus();
        }
    });
    let on_pointer_leave = use_callback(move |event: PointerEvent| {
        if !BROWSER || event.data().pointer_type() != "mouse" {
            return;
        }
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
            if let Some(content) = menu_ctx.content_el.peek().as_ref() {
                let _ = content.focus();
            }
        }
    });
    let activate = use_callback(move |()| {
        if is_disabled {
            return;
        }
        on_select.call(());
        if close_on_select {
            menu_ctx.close_menu_root.call(());
        }
    });
    let on_click = use_callback(move |event: MouseEvent| {
        event.stop_propagation();
        activate.call(());
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if is_disabled {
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

    let class = match variant {
        DropdownMenuItemVariant::Default => "v-menu__item",
        DropdownMenuItemVariant::Danger => "v-menu__item -danger",
    };

    let base = attributes!(div {
        class,
        role: "menuitem",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "dropdown-menu-item",
        "data-part": "item",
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
    let inner = adorn_menu_item(children, adornment, &identity, has_visual, None);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: inner,
        }),
        None => rsx! { div { ..merged, {inner} } },
    }
}

/// Toggleable checkbox item inside a dropdown menu or submenu.
#[component]
pub fn DropdownMenuCheckboxItem(
    /// Controlled checked state.
    checked: ReadSignal<Option<bool>>,
    /// Initial checked state when uncontrolled.
    #[props(default)]
    default_checked: bool,
    /// Render the mixed (`indeterminate`) state.
    #[props(default)]
    indeterminate: bool,
    /// Called with the next checked boolean when toggled.
    #[props(default)]
    on_checked_change: Callback<bool>,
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
    let mut menu_ctx = use_context::<MenuContentContext>();
    let (checked, set_checked) = use_controlled(checked, default_checked, on_checked_change);
    let item_id = use_hook(next_item_id);
    let is_disabled = disabled();
    let is_checked = checked();
    let is_highlighted = (menu_ctx.highlighted_id)() == Some(item_id);
    let mut self_el = use_signal(|| None::<HtmlElement>);
    let identity = resolve_item_identity(adornment_id, text_value.clone(), &attributes);
    let tv_for_mount = text_value;
    let aria_checked = if indeterminate {
        "mixed"
    } else if is_checked {
        "true"
    } else {
        "false"
    };
    let data_state = checked_state_str(is_checked, indeterminate);

    let morph_mount = use_morph(MorphCategory::Nav);
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref html_el) = el {
            register_text_value(menu_ctx, item_id, html_el.clone(), tv_for_mount.clone());
        }
        self_el.set(el);
    });
    use_drop(move || {
        unregister_text_value(menu_ctx, item_id);
    });
    let on_focus = use_callback(move |_: FocusEvent| {
        menu_ctx.highlighted_id.set(Some(item_id));
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
        }
    });
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if !BROWSER || is_disabled {
            return;
        }
        if event.data().pointer_type() == "mouse"
            && let Some(el) = self_el.peek().as_ref()
        {
            let _ = el.focus();
        }
    });
    let on_pointer_leave = use_callback(move |event: PointerEvent| {
        if !BROWSER || event.data().pointer_type() != "mouse" {
            return;
        }
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
            if let Some(content) = menu_ctx.content_el.peek().as_ref() {
                let _ = content.focus();
            }
        }
    });
    let activate = use_callback(move |()| {
        if is_disabled {
            return;
        }
        on_select.call(());
        let next = if indeterminate {
            true
        } else {
            !*checked.peek()
        };
        set_checked.call(next);
        if close_on_select {
            menu_ctx.close_menu_root.call(());
        }
    });
    let on_click = use_callback(move |event: MouseEvent| {
        event.stop_propagation();
        activate.call(());
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if is_disabled {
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
        class: "v-menu__item",
        role: "menuitemcheckbox",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_checked,
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "dropdown-menu-checkbox-item",
        "data-part": "item",
        "data-state": data_state,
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
            span { class: "v-menu__check", "aria-hidden": "true",
                if is_checked || indeterminate {
                    span {
                        "data-slot": "dropdown-menu-item-indicator",
                        "data-part": "indicator",
                        "data-state": data_state,
                        AnimatedIcon { icon: icons::CHECK, preset: IconMotion::Validation }
                    }
                }
            }
        }),
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: inner,
        }),
        None => rsx! { div { ..merged, {inner} } },
    }
}

/// Group of mutually exclusive [`DropdownMenuRadioItem`]s.
#[component]
pub fn DropdownMenuRadioGroup(
    /// Controlled selected value.
    value: ReadSignal<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(default)]
    default_value: String,
    /// Called when a radio item is chosen.
    #[props(default)]
    on_value_change: Callback<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (value, set_value) = use_controlled(value, default_value, on_value_change);
    use_context_provider(|| RadioGroupContext { value, set_value });
    let base = attributes!(div {
        role: "group",
        "data-slot": "dropdown-menu-radiogroup",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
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
    let mut menu_ctx = use_context::<MenuContentContext>();
    let radio_ctx = use_context::<RadioGroupContext>();
    let item_id = use_hook(next_item_id);
    let is_disabled = disabled();
    let is_checked = (radio_ctx.value)() == value;
    let is_highlighted = (menu_ctx.highlighted_id)() == Some(item_id);
    let mut self_el = use_signal(|| None::<HtmlElement>);
    let identity = resolve_item_identity(adornment_id, text_value.clone(), &attributes);
    let tv_for_mount = text_value;
    let data_state = checked_state_str(is_checked, false);
    let value_for_select = value.clone();

    let morph_mount = use_morph(MorphCategory::Nav);
    let on_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref html_el) = el {
            register_text_value(menu_ctx, item_id, html_el.clone(), tv_for_mount.clone());
        }
        self_el.set(el);
    });
    use_drop(move || {
        unregister_text_value(menu_ctx, item_id);
    });
    let on_focus = use_callback(move |_: FocusEvent| {
        menu_ctx.highlighted_id.set(Some(item_id));
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
        }
    });
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if !BROWSER || is_disabled {
            return;
        }
        if event.data().pointer_type() == "mouse"
            && let Some(el) = self_el.peek().as_ref()
        {
            let _ = el.focus();
        }
    });
    let on_pointer_leave = use_callback(move |event: PointerEvent| {
        if !BROWSER || event.data().pointer_type() != "mouse" {
            return;
        }
        if *menu_ctx.highlighted_id.peek() == Some(item_id) {
            menu_ctx.highlighted_id.set(None);
            if let Some(content) = menu_ctx.content_el.peek().as_ref() {
                let _ = content.focus();
            }
        }
    });
    let activate = use_callback(move |()| {
        if is_disabled {
            return;
        }
        on_select.call(());
        radio_ctx.set_value.call(value_for_select.clone());
        if close_on_select {
            menu_ctx.close_menu_root.call(());
        }
    });
    let on_click = use_callback(move |event: MouseEvent| {
        event.stop_propagation();
        activate.call(());
    });
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if is_disabled {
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
        class: "v-menu__item",
        role: "menuitemradio",
        tabindex: if is_highlighted { "0" } else { "-1" },
        aria_checked: if is_checked { "true" } else { "false" },
        aria_disabled: is_disabled.then_some("true"),
        "data-slot": "dropdown-menu-radio-item",
        "data-part": "item",
        "data-state": data_state,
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
            span { class: "v-menu__check", "aria-hidden": "true",
                if is_checked {
                    span {
                        "data-slot": "dropdown-menu-item-indicator",
                        "data-part": "indicator",
                        "data-state": "checked",
                        AnimatedIcon { icon: icons::DOT, preset: IconMotion::Validation }
                    }
                }
            }
        }),
    );

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: inner,
        }),
        None => rsx! { div { ..merged, {inner} } },
    }
}

/// Logical grouping container for related dropdown menu items.
#[component]
pub fn DropdownMenuGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        role: "group",
        "data-slot": "dropdown-menu-group",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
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
    let base = attributes!(div {
        class: "v-menu__group",
        "data-slot": "dropdown-menu-label",
        "data-part": "group",
        "data-inset": inset.then_some("true"),
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        div { ..merged, {children} }
    }
}

/// Horizontal divider separating groups of menu items.
#[component]
pub fn DropdownMenuSeparator(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: "v-menu__sep",
        role: "separator",
        aria_orientation: "horizontal",
        "data-slot": "dropdown-menu-separator",
        "data-part": "separator",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        div { ..merged }
    }
}

/// Trailing keyboard shortcut hint inside a menu item.
#[component]
pub fn DropdownMenuShortcut(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": "dropdown-menu-shortcut",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        span { ..merged, {children} }
    }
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
}
