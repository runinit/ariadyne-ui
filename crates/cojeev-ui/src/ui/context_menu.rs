//! Contextual menu revealed at the pointer position on right-click, touch long-press, or
//! `Shift+F10` / `ContextMenu` key.
//!
//! Exports all 15 upstream components: [`ContextMenu`], [`ContextMenuCheckboxItem`],
//! [`ContextMenuContent`], [`ContextMenuGroup`], [`ContextMenuItem`], [`ContextMenuLabel`],
//! [`ContextMenuPortal`], [`ContextMenuRadioGroup`], [`ContextMenuRadioItem`],
//! [`ContextMenuSeparator`], [`ContextMenuShortcut`], [`ContextMenuSub`],
//! [`ContextMenuSubContent`], [`ContextMenuSubTrigger`], and [`ContextMenuTrigger`], plus
//! [`ContextMenuItemVariant`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly rather than
//! wrapping `dioxus_primitives::context_menu::ContextMenu`. The primitive renders an extra root
//! `<div>` wrapper, omits portals/top-layer positioning, collision flipping, submenus, checkbox and
//! radio items, typeahead search, and flow/morph motion hooks.
//!
//! Intentional adaptations:
//! - Because Dioxus [`Element`] values are opaque, `itemText` cannot inspect children; pass
//!   `adornment_id` or `text_value` to derive a deterministic icon identity (or `adornment:
//!   ItemAdornmentValue::None` to hide the automatic glyph when supplying a custom icon child).
//! - Boolean `data-disabled`, `data-highlighted`, and `data-inset` attributes are emitted via
//!   `cond.then_some("true")` (`Option<&str>`) so `false` omits the attribute rather than
//!   emitting `"false"`, which would otherwise match CSS `[data-*]` and `flow_group` selectors.
//! - Pressing `Escape` inside an open submenu closes only that submenu and returns focus to its
//!   [`ContextMenuSubTrigger`]; a second `Escape` closes the root menu and restores focus to the
//!   opener.

use super::{
    animated_icon::{AnimatedIcon, IconMotion, StateChevron, StateChevronDirection},
    checkbox::CheckboxState,
    icon::icons,
    item_adornment::{ItemAdornment, ItemAdornmentConfig, ItemAdornmentValue},
    scroll_area::ScrollAreaList,
};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        BROWSER, FlowAppearanceKind, FlowOptions, MorphCategory, OverlayAnchor, OverlayLayerConfig,
        browser::{
            dom::{self, ElementExt, Listener},
            timer::{self, Timer},
        },
        capture_active_element, restore_focus, use_flow_appearance, use_flow_group, use_morph,
        use_overlay_layer, use_overlay_position_anchor,
    },
    position::{Align, Padding, PositionOptions, Side, Sticky},
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, HtmlElement, Node};

static NEXT_MENU_ID: AtomicUsize = AtomicUsize::new(1);
const LONG_PRESS_MS: f64 = 700.0;
const SUB_OPEN_DELAY_MS: f64 = 100.0;
const SUB_GRACE_MS: f64 = 300.0;
const TYPEAHEAD_RESET_MS: f64 = 1000.0;
const MENU_ITEM_SELECTOR: &str =
    "[data-slot^=\"context-menu-\"][data-part=\"item\"]:not([data-disabled=\"true\"])";

#[derive(Default)]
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

struct BodyPointerEventsGuard(());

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

/// Visual emphasis variant for [`ContextMenuItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextMenuItemVariant {
    /// Standard menu row foreground.
    #[default]
    Default,
    /// Destructive action styled with `--v-danger-ink`.
    Danger,
}

/// Reading direction for menu keyboard navigation and submenu placement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextMenuDir {
    /// Left-to-right layout (`ArrowRight` opens submenus).
    #[default]
    Ltr,
    /// Right-to-left layout (`ArrowLeft` opens submenus).
    Rtl,
}

impl ContextMenuDir {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }

    const fn is_rtl(self) -> bool {
        matches!(self, Self::Rtl)
    }
}

/// Navigation keys handled by menu roving focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuNavKey {
    Up,
    Down,
    Home,
    End,
}

/// Computes the next focused index for menu keyboard navigation.
pub(crate) fn roving_index(
    current: Option<usize>,
    len: usize,
    key: MenuNavKey,
    r#loop: bool,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    Some(match key {
        MenuNavKey::Home => 0,
        MenuNavKey::End => last,
        MenuNavKey::Down => match current {
            None => 0,
            Some(i) if i < last => i + 1,
            Some(_) if r#loop => 0,
            Some(i) => i,
        },
        MenuNavKey::Up => match current {
            None => last,
            Some(i) if i > 0 => i - 1,
            Some(_) if r#loop => last,
            Some(i) => i,
        },
    })
}

/// Radix-compatible case-insensitive prefix typeahead matching.
///
/// Repeated single characters (e.g. `"ddd"`) normalize to `"d"` and cycle through matching items
/// after `current`.
pub(crate) fn next_match(values: &[&str], search: &str, current: Option<&str>) -> Option<usize> {
    if values.is_empty() || search.is_empty() {
        return None;
    }
    let mut chars = search.chars();
    let first = chars.next()?;
    let is_repeated = search.chars().count() > 1 && chars.all(|c| c == first);
    let normalized = if is_repeated {
        first.to_lowercase().collect::<String>()
    } else {
        search.to_lowercase()
    };
    let single_char = normalized.chars().count() == 1;
    let current_idx = current.and_then(|cur| values.iter().position(|v| *v == cur));
    let start = current_idx.unwrap_or(0);
    for offset in 0..values.len() {
        let idx = (start + offset) % values.len();
        let candidate = values[idx];
        if single_char && current == Some(candidate) {
            continue;
        }
        if candidate.to_lowercase().starts_with(&normalized) {
            return Some(idx);
        }
    }
    None
}

/// Returns `true` when `(x, y)` falls inside the given polygon using ray casting.
pub(crate) fn is_point_in_polygon(x: f64, y: f64, polygon: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let len = polygon.len();
    if len < 3 {
        return false;
    }
    let mut j = len - 1;
    for i in 0..len {
        let (xi, yi) = polygon[i];
        let (xj, yj) = polygon[j];
        let intersect = (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi;
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// Returns `true` when `key` opens a submenu from a [`ContextMenuSubTrigger`].
pub(crate) fn is_sub_open_key(key: &str, rtl: bool) -> bool {
    matches!(key, "Enter" | " ")
        || (if rtl {
            key == "ArrowLeft"
        } else {
            key == "ArrowRight"
        })
}

/// Returns `true` when `key` closes a submenu from inside [`ContextMenuSubContent`].
pub(crate) fn is_sub_close_key(key: &str, rtl: bool) -> bool {
    if rtl {
        key == "ArrowRight"
    } else {
        key == "ArrowLeft"
    }
}

/// Computes the viewport center point of a trigger rect for keyboard-initiated opens.
pub(crate) fn trigger_center(left: f64, top: f64, width: f64, height: f64) -> (f64, f64) {
    (left + width / 2.0, top + height / 2.0)
}

/// Simplifies menu row adornments to a single layer: a glyph by default, or an explicit silhouette
/// when `show_background: Some(true)` or `show_icon: Some(false)` is requested.
pub(crate) fn menu_adornment(value: Option<ItemAdornmentValue>) -> ItemAdornmentValue {
    match value {
        Some(ItemAdornmentValue::None) => ItemAdornmentValue::None,
        Some(ItemAdornmentValue::Custom(node)) => ItemAdornmentValue::Custom(node),
        Some(ItemAdornmentValue::Config(mut opts)) => {
            let silhouette = opts.show_background == Some(true) || opts.show_icon == Some(false);
            if silhouette {
                opts.show_icon = Some(false);
            } else {
                opts.show_background = Some(false);
            }
            ItemAdornmentValue::Config(opts)
        }
        None | Some(ItemAdornmentValue::Auto) => ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_background: Some(false),
            ..ItemAdornmentConfig::default()
        }),
    }
}

/// Tracks whether the most recent window-capture pointerdown hit inside a context-menu content.
#[derive(Clone, Debug)]
struct GraceIntent {
    polygon: Vec<(f64, f64)>,
    side: Side,
}

#[derive(Clone, PartialEq)]
struct SubPortalEntry {
    id: usize,
    sub: SubMenuContext,
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    r#loop: bool,
    force_mount: bool,
    attributes: Vec<Attribute>,
    children: Element,
}

impl PartialEq for SubMenuContext {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Clone, Copy)]
struct RootMenuContext {
    content_id: Memo<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    dir: ContextMenuDir,
    modal: bool,
    anchor_point: Signal<(f64, f64)>,
    trigger: Signal<Option<HtmlElement>>,
    opener_focus: Signal<Option<HtmlElement>>,
    interacted_outside: Signal<bool>,
    right_click_outside: Signal<bool>,
    last_pointer_in_tree: Signal<bool>,
    menu_contents: Signal<Vec<HtmlElement>>,
    sub_portals: Signal<Vec<SubPortalEntry>>,
    focus_return_timer: CopyValue<Option<Timer>>,
    close_all: Callback<()>,
}

#[derive(Clone, Copy)]
struct PortalContext {
    force_mount: bool,
}

/// Shared state for a single menu content level (root content or one submenu content).
#[derive(Clone, Copy)]
struct MenuLevelContext {
    content_el: Signal<Option<HtmlElement>>,
    r#loop: bool,
    open_sub_id: Signal<Option<usize>>,
    search: Signal<String>,
    search_timer: CopyValue<Option<Timer>>,
    grace_intent: Signal<Option<GraceIntent>>,
    grace_timer: CopyValue<Option<Timer>>,
    last_pointer_x: CopyValue<f64>,
    pointer_dir_right: CopyValue<bool>,
}

#[derive(Clone, Copy)]
struct SubMenuContext {
    id: usize,
    parent_level: MenuLevelContext,
    content_id: Memo<String>,
    trigger_id: Memo<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    trigger: Signal<Option<HtmlElement>>,
    content: Signal<Option<HtmlElement>>,
    opened_by_keyboard: Signal<bool>,
}

#[derive(Clone, Copy)]
struct RadioGroupContext {
    value: Memo<String>,
    set_value: Callback<String>,
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn checked_state_str(state: CheckboxState) -> &'static str {
    match state {
        CheckboxState::Checked => "checked",
        CheckboxState::Indeterminate => "indeterminate",
        CheckboxState::Unchecked => "unchecked",
    }
}

fn aria_checked_str(state: CheckboxState) -> &'static str {
    match state {
        CheckboxState::Checked => "true",
        CheckboxState::Indeterminate => "mixed",
        CheckboxState::Unchecked => "false",
    }
}

fn focus_element(el: &HtmlElement) {
    let _ = el.focus();
}

fn enabled_items_in(content: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = content.query_selector_all(MENU_ITEM_SELECTOR) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..list.length() {
        let Some(node) = list.item(i) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        // Only include items owned directly by THIS menu content, not nested portals.
        if let Some(owner) = el.within("[data-radix-menu-content]")
            && !owner.is_same_node(Some(content.as_ref()))
        {
            continue;
        }
        out.push(el);
    }
    out
}

fn item_text_value(el: &HtmlElement) -> String {
    el.text_content().unwrap_or_default().trim().to_string()
}

fn is_pointer_moving_to_submenu(level: &MenuLevelContext, x: f64, y: f64) -> bool {
    let Some(intent) = level.grace_intent.peek().clone() else {
        return false;
    };
    let moving_right = *level.pointer_dir_right.peek();
    let toward = match intent.side {
        Side::Left => !moving_right,
        _ => moving_right,
    };
    toward && is_point_in_polygon(x, y, &intent.polygon)
}

fn update_pointer_dir(level: &mut MenuLevelContext, x: f64) {
    let last_x = *level.last_pointer_x.peek();
    if (x - last_x).abs() > f64::EPSILON {
        level.pointer_dir_right.set(x > last_x);
        level.last_pointer_x.set(x);
    }
}

fn clear_search(mut level: MenuLevelContext) {
    let _ = level.search_timer.try_write().map(|mut t| *t = None);
    let _ = level.search.try_write().map(|mut s| s.clear());
}

fn handle_typeahead(mut level: MenuLevelContext, content: &HtmlElement, key: &str) {
    let next_search = {
        let mut s = level.search.peek().clone();
        s.push_str(key);
        s
    };
    let items = enabled_items_in(content);
    let values: Vec<String> = items.iter().map(item_text_value).collect();
    let refs: Vec<&str> = values.iter().map(String::as_str).collect();
    let active = dom::document().and_then(|d| d.active_element());
    let current = active
        .as_ref()
        .and_then(|el| items.iter().position(|item| item.is_same_node(Some(el))))
        .map(|idx| refs[idx]);

    level.search.set(next_search.clone());
    level
        .search_timer
        .set(Some(timer::after(TYPEAHEAD_RESET_MS, move || {
            let _ = level.search.try_write().map(|mut s| s.clear());
        })));

    if let Some(idx) = next_match(&refs, &next_search, current)
        && let Some(target) = items.get(idx)
    {
        focus_element(target);
    }
}

fn handle_menu_keydown(
    event: &KeyboardEvent,
    level: MenuLevelContext,
    content: Option<&HtmlElement>,
    close_sub_on_key: Option<(bool, Callback<()>)>,
) {
    if !BROWSER {
        return;
    }
    let Some(content) = content else {
        return;
    };
    let key = event.key().to_string();

    // Ignore events originating from a nested menu content.
    if let Some(target) = event
        .data()
        .downcast::<web_sys::KeyboardEvent>()
        .and_then(|ev| ev.target())
        .and_then(|t| t.dyn_into::<DomElement>().ok())
        && let Some(owner) = target.within("[data-radix-menu-content]")
        && !owner.is_same_node(Some(content.as_ref()))
    {
        return;
    }

    if let Some((rtl, close_sub)) = close_sub_on_key
        && is_sub_close_key(&key, rtl)
    {
        event.prevent_default();
        event.stop_propagation();
        close_sub.call(());
        return;
    }

    if key == "Tab" {
        event.prevent_default();
        return;
    }

    let nav_key = match key.as_str() {
        "ArrowDown" => Some(MenuNavKey::Down),
        "ArrowUp" => Some(MenuNavKey::Up),
        "Home" => Some(MenuNavKey::Home),
        "End" => Some(MenuNavKey::End),
        _ => None,
    };
    if let Some(nav) = nav_key {
        event.prevent_default();
        event.stop_propagation();
        let items = enabled_items_in(content);
        let active = dom::document().and_then(|d| d.active_element());
        let current = active
            .as_ref()
            .and_then(|el| items.iter().position(|item| item.is_same_node(Some(el))));
        if let Some(next_idx) = roving_index(current, items.len(), nav, level.r#loop)
            && let Some(target) = items.get(next_idx)
        {
            focus_element(target);
        }
        return;
    }

    let mods = event.modifiers();
    let has_shortcut_mod = mods.ctrl() || mods.alt() || mods.meta();
    if !has_shortcut_mod && key.chars().count() == 1 {
        handle_typeahead(level, content, &key);
    }
}

fn register_menu_content(mut contents: Signal<Vec<HtmlElement>>, el: &HtmlElement) {
    let mut list = contents.write();
    if !list.iter().any(|existing| existing.is_same_node(Some(el))) {
        list.push(el.clone());
    }
}

fn unregister_menu_content(mut contents: Signal<Vec<HtmlElement>>, el: &HtmlElement) {
    let _ = contents.try_write().map(|mut list| {
        list.retain(|existing| !existing.is_same_node(Some(el)));
    });
}

fn return_root_focus(mut root: RootMenuContext, on_drop: bool) {
    let skip = if root.modal {
        root.right_click_outside
            .try_read()
            .map(|v| *v)
            .unwrap_or(false)
    } else {
        root.interacted_outside
            .try_read()
            .map(|v| *v)
            .unwrap_or(false)
    };
    let _ = root.interacted_outside.try_write().map(|mut v| *v = false);
    let _ = root.right_click_outside.try_write().map(|mut v| *v = false);
    if skip {
        let _ = root.opener_focus.try_write().map(|mut slot| *slot = None);
        return;
    }
    let opener = if on_drop {
        root.opener_focus
            .try_write()
            .ok()
            .and_then(|mut slot| slot.take())
            .or_else(|| root.trigger.try_read().ok().and_then(|t| t.clone()))
    } else {
        root.opener_focus
            .write()
            .take()
            .or_else(|| root.trigger.peek().clone())
    };
    if let Some(el) = opener {
        // Defer to the next macrotask so a closing outside pointerdown/mousedown completes before
        // focus returns to the trigger, matching Radix FocusScope's setTimeout(0).
        let _ = root.focus_return_timer.try_write().map(|mut slot| {
            *slot = Some(timer::after(0.0, move || {
                restore_focus(&el);
            }));
        });
    }
}

/// Renders the optional leading adornment and trailing indicator for a menu row.
fn render_menu_item_body(
    children: Element,
    adornment: Option<ItemAdornmentValue>,
    identity: String,
    skip_auto_adornment: bool,
    trailing: Option<Element>,
) -> Element {
    let show = adornment.is_some() || !skip_auto_adornment;
    let value = menu_adornment(adornment);
    rsx! {
        if show {
            ItemAdornment { identity, value }
        }
        {children}
        if let Some(trailing) = trailing {
            {trailing}
        }
    }
}

/// Pure context provider for a context menu. Renders no wrapper element.
#[component]
pub fn ContextMenu(
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the menu opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Reading direction for keyboard navigation and submenu placement.
    #[props(default)]
    dir: ContextMenuDir,
    /// When `true`, traps keyboard focus inside the open menu and blocks outside pointer events.
    #[props(default = true)]
    modal: bool,
    children: Element,
) -> Element {
    let content_id_raw = use_hook(|| {
        let id = NEXT_MENU_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-context-menu-{id}")
    });
    let content_id = use_memo(move || content_id_raw.clone());
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let anchor_point = use_signal(|| (0.0_f64, 0.0_f64));
    let trigger = use_signal(|| None::<HtmlElement>);
    let opener_focus = use_signal(|| None::<HtmlElement>);
    let interacted_outside = use_signal(|| false);
    let right_click_outside = use_signal(|| false);
    let last_pointer_in_tree = use_signal(|| false);
    let menu_contents = use_signal(Vec::<HtmlElement>::new);
    let sub_portals = use_signal(Vec::<SubPortalEntry>::new);
    let focus_return_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let close_all = use_callback(move |()| {
        set_open.call(false);
    });

    use_context_provider(|| RootMenuContext {
        content_id,
        open,
        set_open,
        dir,
        modal,
        anchor_point,
        trigger,
        opener_focus,
        interacted_outside,
        right_click_outside,
        last_pointer_in_tree,
        menu_contents,
        sub_portals,
        focus_return_timer,
        close_all,
    });

    rsx! {
        {children}
        ContextMenuSubPortalHost {}
    }
}

/// Target region that opens the [`ContextMenu`] on right-click, touch long-press, or
/// `Shift+F10` / `ContextMenu` key.
#[component]
pub fn ContextMenuTrigger(
    /// Prevent opening the context menu from this trigger.
    #[props(default)]
    disabled: bool,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Caller handler invoked before the trigger opens the menu on right-click.
    on_context_menu: Option<EventHandler<MouseEvent>>,
    /// Caller handler invoked before `Shift+F10` / `ContextMenu` handling.
    on_key_down: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<RootMenuContext>();
    let is_open = (ctx.open)();
    let mut long_press_timer = use_hook(|| CopyValue::new(None::<Timer>));

    use_effect(use_reactive((&disabled,), move |(disabled,)| {
        if disabled {
            long_press_timer.set(None);
        }
    }));

    let open_at = use_callback(move |(x, y): (f64, f64)| {
        if BROWSER {
            if !*ctx.open.peek() {
                let active = capture_active_element().filter(|el| {
                    let is_body = dom::document()
                        .and_then(|d| d.body())
                        .is_some_and(|body| el.is_same_node(Some(&body)));
                    !is_body
                });
                ctx.opener_focus.set(active);
            }
            ctx.interacted_outside.set(false);
            ctx.right_click_outside.set(false);
            ctx.focus_return_timer.set(None);
        }
        ctx.anchor_point.set((x, y));
        ctx.set_open.call(true);
    });

    let on_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.trigger.set(el);
    });

    let on_contextmenu = use_callback(move |event: MouseEvent| {
        if let Some(handler) = on_context_menu {
            handler.call(event.clone());
        }
        if disabled {
            return;
        }
        long_press_timer.set(None);
        event.prevent_default();
        let coords = event.client_coordinates();
        open_at.call((coords.x, coords.y));
    });

    let on_keydown = use_callback(move |event: KeyboardEvent| {
        if let Some(handler) = on_key_down {
            handler.call(event.clone());
        }
        if disabled {
            return;
        }
        let key = event.key().to_string();
        let is_trigger_key = key == "ContextMenu" || (event.modifiers().shift() && key == "F10");
        if is_trigger_key {
            event.prevent_default();
            if BROWSER && let Some(el) = ctx.trigger.peek().as_ref() {
                let rect = el.get_bounding_client_rect();
                let (cx, cy) = trigger_center(rect.left(), rect.top(), rect.width(), rect.height());
                open_at.call((cx, cy));
            } else {
                open_at.call((0.0, 0.0));
            }
        }
    });

    let on_pointerdown = use_callback(move |event: PointerEvent| {
        if disabled || !BROWSER {
            return;
        }
        let data = event.data();
        let Some(raw) = data.downcast::<web_sys::PointerEvent>() else {
            return;
        };
        if raw.pointer_type() == "mouse" {
            return;
        }
        long_press_timer.set(None);
        if *ctx.open.peek() {
            ctx.set_open.call(false);
        }
        let (x, y) = dom::position(raw);
        long_press_timer.set(Some(timer::after(LONG_PRESS_MS, move || {
            open_at.call((x, y));
        })));
    });

    let cancel_long_press = use_callback(move |_: PointerEvent| {
        long_press_timer.set(None);
    });

    let base = attributes!(span {
        "data-slot": "context-menu-trigger",
        "data-part": "trigger",
        "data-context": "",
        "data-state": state_str(is_open),
        "data-disabled": disabled.then_some("true"),
        tabindex: "0",
        style: "-webkit-touch-callout: none;",
        onmounted: on_mount,
        oncontextmenu: on_contextmenu,
        onkeydown: on_keydown,
        onpointerdown: on_pointerdown,
        onpointermove: cancel_long_press,
        onpointerup: cancel_long_press,
        onpointercancel: cancel_long_press,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { span { ..merged, {children} } },
    }
}

/// Provides optional `force_mount` context for [`ContextMenuContent`] and
/// [`ContextMenuSubContent`].
///
/// Overlays render in the browser top layer (`popover="manual"`) rather than moving DOM nodes into
/// a portal container.
#[component]
pub fn ContextMenuPortal(
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    children: Element,
) -> Element {
    use_context_provider(|| PortalContext { force_mount });
    rsx! { {children} }
}

/// Floating root menu panel anchored at the pointer coordinate with collision handling, roving
/// keyboard focus, typeahead search, and flow/morph motion.
#[component]
pub fn ContextMenuContent(
    /// Preferred side relative to the pointer point.
    #[props(default = Side::Right)]
    side: Side,
    /// Distance in pixels from the pointer point along the main axis.
    #[props(default = 2.0)]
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
    /// Hide the overlay when its anchor falls outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Wrap keyboard navigation between first and last items.
    #[props(default)]
    r#loop: bool,
    /// Override [`ContextMenuPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<RootMenuContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *ctx.open.peek());

    use_effect(move || {
        if (force_mount || (ctx.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if !force_mount && !(ctx.open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        ContextMenuContentInner {
            side,
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            r#loop,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*ctx.open.peek() {
                    mounted.set(false);
                }
            },
            attributes,
            {children}
        }
    }
}

#[component]
fn ContextMenuContentInner(
    side: Side,
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    r#loop: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut root = use_context::<RootMenuContext>();
    let is_open = (root.open)();
    let open_signal: ReadSignal<bool> = root.open.into();
    let modal_open = use_memo(move || root.modal && (root.open)());
    use_body_pointer_events_none(modal_open.into());

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let open_sub_id = use_signal(|| None::<usize>);
    let search = use_signal(String::new);
    let search_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let grace_intent = use_signal(|| None::<GraceIntent>);
    let grace_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let last_pointer_x = use_hook(|| CopyValue::new(0.0_f64));
    let pointer_dir_right = use_hook(|| CopyValue::new(true));

    let mut level = use_context_provider(|| MenuLevelContext {
        content_el,
        r#loop,
        open_sub_id,
        search,
        search_timer,
        grace_intent,
        grace_timer,
        last_pointer_x,
        pointer_dir_right,
    });

    // Window-capture pointerdown runs strictly before document-capture in `overlay.rs`, allowing
    // submenu `on_outside_pointer` to distinguish clicks inside an ancestor menu from clicks outside
    // the entire menu tree.
    let mut window_capture = use_hook(|| CopyValue::new(None::<Listener>));
    use_effect(move || {
        window_capture.set(None);
        if !BROWSER || !(root.open)() {
            return;
        }
        let Some(win) = dom::window() else {
            return;
        };
        let contents = root.menu_contents;
        window_capture.set(Some(dom::capture(
            &win,
            "pointerdown",
            move |event: web_sys::PointerEvent| {
                let inside = event
                    .target()
                    .and_then(|t| t.dyn_into::<Node>().ok())
                    .is_some_and(|node| {
                        contents
                            .try_read()
                            .map(|list| list.iter().any(|el| el.contains(Some(&node))))
                            .unwrap_or(false)
                    });
                let _ = root
                    .last_pointer_in_tree
                    .try_write()
                    .map(|mut v| *v = inside);
            },
        )));
    });

    let anchor = use_memo(move || {
        let (x, y) = (root.anchor_point)();
        Some(OverlayAnchor::Point(x, y))
    });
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
        rtl: root.dir.is_rtl(),
    });

    use_overlay_position_anchor(
        anchor.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "context-menu",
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
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        wrapper_el.set(el);
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        group_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref el) = el {
            register_menu_content(root.menu_contents, el);
        }
        content_el.set(el);
    });

    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (root.open)();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            let active = dom::document().and_then(|d| d.active_element());
            if !active.is_some_and(|el| content.contains(Some(&el))) {
                focus_element(&content);
            }
        } else if !open {
            auto_focused.set(false);
        }
    });

    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (root.open)();
        let prev = was_open.replace(open);
        if prev && !open {
            level.open_sub_id.set(None);
            clear_search(level);
            if BROWSER {
                return_root_focus(root, false);
            }
        }
    });
    use_drop(move || {
        let _ = window_capture.try_write().map(|mut l| *l = None);
        if let Ok(Some(el)) = content_el.try_read().map(|c| c.clone()) {
            unregister_menu_content(root.menu_contents, &el);
        }
        if *was_open.peek() && BROWSER {
            return_root_focus(root, true);
        }
    });

    let on_escape = use_callback(move |()| {
        root.interacted_outside.set(false);
        root.right_click_outside.set(false);
        root.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |is_right_click: bool| {
        if root.modal {
            root.right_click_outside.set(is_right_click);
        } else {
            root.interacted_outside.set(true);
        }
        root.set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        None,
        OverlayLayerConfig {
            modal: root.modal,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let on_keydown = use_callback(move |event: KeyboardEvent| {
        handle_menu_keydown(&event, level, content_el.peek().as_ref(), None);
    });
    let on_pointermove = use_callback(move |event: PointerEvent| {
        if !BROWSER {
            return;
        }
        if let Some(raw) = event.data().downcast::<web_sys::PointerEvent>()
            && raw.pointer_type() == "mouse"
        {
            update_pointer_dir(&mut level, dom::position(raw).0);
        }
    });

    let base = attributes!(div {
        class: "v-menu",
        id: (root.content_id)(),
        role: "menu",
        aria_orientation: "vertical",
        tabindex: "-1",
        dir: root.dir.as_str(),
        "data-slot": "context-menu-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-orientation": "vertical",
        "data-radix-menu-content": "",
        style: "outline: none; pointer-events: auto;",
        onmounted: on_content_mount,
        onkeydown: on_keydown,
        onpointermove: on_pointermove,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: root.dir.as_str(),
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div {
                ..merged,
                ScrollAreaList {
                    {children}
                }
            }
        }
    }
}

/// Logical grouping wrapper inside [`ContextMenuContent`] or [`ContextMenuSubContent`].
#[component]
pub fn ContextMenuGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        role: "group",
        "data-slot": "context-menu-group",
    });
    let merged = merge(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// Mutually exclusive group of [`ContextMenuRadioItem`] choices.
#[component]
pub fn ContextMenuRadioGroup(
    /// Controlled selected value.
    value: ReadSignal<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(default)]
    default_value: String,
    /// Called when the user selects a radio item.
    #[props(default)]
    on_value_change: Callback<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (selected, set_selected) = use_controlled(value, default_value, on_value_change);
    use_context_provider(|| RadioGroupContext {
        value: selected,
        set_value: set_selected,
    });

    let base = attributes!(div {
        role: "group",
        "data-slot": "context-menu-radiogroup",
    });
    let merged = merge(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// Non-interactive section heading inside a context menu.
#[component]
pub fn ContextMenuLabel(
    /// Offset the leading edge to align with inset menu rows.
    #[props(default)]
    inset: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-menu__group",
        "data-slot": "context-menu-label",
        "data-part": "group",
        "data-inset": inset.then_some("true"),
    });
    let merged = merge(vec![base, attributes]);
    rsx! { div { ..merged, {children} } }
}

/// Horizontal hairline divider between menu groups.
#[component]
pub fn ContextMenuSeparator(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: "v-menu__sep",
        role: "separator",
        aria_orientation: "horizontal",
        "data-slot": "context-menu-separator",
        "data-part": "separator",
    });
    let merged = merge(vec![base, attributes]);
    rsx! { div { ..merged } }
}

/// Right-aligned keyboard shortcut hint inside a menu item.
#[component]
pub fn ContextMenuShortcut(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": "context-menu-shortcut",
    });
    let merged = merge(vec![base, attributes]);
    rsx! { span { ..merged, {children} } }
}

/// Shared event/highlight shell for standard, checkbox, and radio menu items.
#[component]
fn MenuItemShell(
    slot: &'static str,
    role: &'static str,
    variant: ContextMenuItemVariant,
    inset: bool,
    disabled: bool,
    text_value: Option<String>,
    aria_checked: Option<&'static str>,
    data_state: Option<&'static str>,
    adornment: Option<ItemAdornmentValue>,
    adornment_id: Option<String>,
    skip_auto_adornment: bool,
    close_on_select: bool,
    trailing: Option<Element>,
    on_select: Option<EventHandler<()>>,
    r#as: Option<AsChild>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root = use_context::<RootMenuContext>();
    let mut level = use_context::<MenuLevelContext>();
    let mut highlighted = use_signal(|| false);
    let mut item_el = use_signal(|| None::<HtmlElement>);

    let identity = adornment_id
        .or_else(|| text_value.clone())
        .unwrap_or_default();

    let class = match variant {
        ContextMenuItemVariant::Default => "v-menu__item",
        ContextMenuItemVariant::Danger => "v-menu__item -danger",
    };

    let activate = use_callback(move |()| {
        if disabled {
            return;
        }
        if let Some(handler) = on_select {
            handler.call(());
        }
        if close_on_select {
            root.close_all.call(());
        }
    });

    let on_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        item_el.set(el);
    });
    let on_click = use_callback(move |_: MouseEvent| {
        activate.call(());
    });
    let on_keydown = use_callback(move |event: KeyboardEvent| {
        if disabled {
            return;
        }
        let key = event.key().to_string();
        let typing_ahead = !level.search.peek().is_empty();
        if typing_ahead && key == " " {
            return;
        }
        if matches!(key.as_str(), "Enter" | " ") {
            event.prevent_default();
            event.stop_propagation();
            activate.call(());
        }
    });
    let on_focus = use_callback(move |_: FocusEvent| {
        if !disabled {
            highlighted.set(true);
            level.open_sub_id.set(None);
        }
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        highlighted.set(false);
    });
    let on_pointermove = use_callback(move |event: PointerEvent| {
        if !BROWSER {
            return;
        }
        if let Some(raw) = event.data().downcast::<web_sys::PointerEvent>()
            && raw.pointer_type() == "mouse"
        {
            let (x, y) = dom::position(raw);
            if disabled {
                if !is_pointer_moving_to_submenu(&level, x, y)
                    && let Some(content) = level.content_el.peek().as_ref()
                {
                    focus_element(content);
                }
                return;
            }
            if is_pointer_moving_to_submenu(&level, x, y) {
                return;
            }
            if let Some(el) = item_el.peek().as_ref() {
                focus_element(el);
            }
        }
    });
    let on_pointerleave = use_callback(move |event: PointerEvent| {
        if !BROWSER {
            return;
        }
        if let Some(raw) = event.data().downcast::<web_sys::PointerEvent>()
            && raw.pointer_type() == "mouse"
        {
            let (x, y) = dom::position(raw);
            if !is_pointer_moving_to_submenu(&level, x, y)
                && let Some(content) = level.content_el.peek().as_ref()
            {
                focus_element(content);
            }
        }
    });

    let is_highlighted = highlighted();
    let base = attributes!(div {
        class,
        role,
        tabindex: if is_highlighted && !disabled {
            Some("0")
        } else {
            Some("-1")
        },
        aria_checked,
        aria_disabled: disabled.then_some("true"),
        "data-slot": slot,
        "data-part": "item",
        "data-state": data_state,
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        "data-inset": inset.then_some("true"),
        "data-disabled": disabled.then_some("true"),
        "data-highlighted": is_highlighted.then_some("true"),
        onmounted: on_mount,
        onclick: on_click,
        onkeydown: on_keydown,
        onfocus: on_focus,
        onblur: on_blur,
        onpointermove: on_pointermove,
        onpointerleave: on_pointerleave,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => {
            let body =
                render_menu_item_body(children, adornment, identity, skip_auto_adornment, trailing);
            rsx! { div { ..merged, {body} } }
        }
    }
}

/// Action row inside [`ContextMenuContent`] or [`ContextMenuSubContent`].
#[component]
pub fn ContextMenuItem(
    /// Visual tone (`Default` or `Danger`).
    #[props(default)]
    variant: ContextMenuItemVariant,
    /// Offset the leading edge to align with inset rows.
    #[props(default)]
    inset: bool,
    /// Disable interaction and skip during keyboard navigation.
    #[props(default)]
    disabled: bool,
    /// Text used for typeahead search and deterministic adornment identity.
    text_value: Option<String>,
    /// Optional adornment override (`Auto`, `None`, `Config`, or `Custom`).
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for the automatic adornment.
    adornment_id: Option<String>,
    /// Skip automatic icon adornment (useful when supplying a custom icon inside `children`).
    #[props(default)]
    skip_auto_adornment: bool,
    /// Called when the item is activated via click, `Enter`, or `Space`.
    on_select: Option<EventHandler<()>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        MenuItemShell {
            slot: "context-menu-item",
            role: "menuitem",
            variant,
            inset,
            disabled,
            text_value,
            aria_checked: None,
            data_state: None,
            adornment,
            adornment_id,
            skip_auto_adornment,
            close_on_select: true,
            trailing: None,
            on_select,
            r#as,
            attributes,
            {children}
        }
    }
}

/// Toggleable checkbox row inside a context menu.
#[component]
pub fn ContextMenuCheckboxItem(
    /// Controlled checked state (`Unchecked`, `Checked`, or `Indeterminate`).
    checked: ReadSignal<Option<CheckboxState>>,
    /// Initial checked state when uncontrolled.
    #[props(default = CheckboxState::Unchecked)]
    default_checked: CheckboxState,
    /// Called when the user toggles the item.
    #[props(default)]
    on_checked_change: Callback<CheckboxState>,
    /// Offset the leading edge to align with inset rows.
    #[props(default)]
    inset: bool,
    /// Disable interaction and skip during keyboard navigation.
    #[props(default)]
    disabled: bool,
    /// Text used for typeahead search and deterministic adornment identity.
    text_value: Option<String>,
    /// Optional adornment override.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for the automatic adornment.
    adornment_id: Option<String>,
    /// Skip automatic icon adornment.
    #[props(default)]
    skip_auto_adornment: bool,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (state, set_state) = use_controlled(checked, default_checked, on_checked_change);
    let current = state();
    let is_indicator_visible = current != CheckboxState::Unchecked;

    let on_select = use_callback(move |()| {
        let next = match *state.peek() {
            CheckboxState::Checked => CheckboxState::Unchecked,
            CheckboxState::Unchecked | CheckboxState::Indeterminate => CheckboxState::Checked,
        };
        set_state.call(next);
    });

    let trailing = rsx! {
        span { class: "v-menu__check", "aria-hidden": "true",
            if is_indicator_visible {
                span {
                    "data-slot": "context-menu-item-indicator",
                    "data-part": "indicator",
                    "data-state": checked_state_str(current),
                    AnimatedIcon { icon: icons::CHECK, preset: IconMotion::Validation }
                }
            }
        }
    };

    rsx! {
        MenuItemShell {
            slot: "context-menu-checkbox-item",
            role: "menuitemcheckbox",
            variant: ContextMenuItemVariant::Default,
            inset,
            disabled,
            text_value,
            aria_checked: Some(aria_checked_str(current)),
            data_state: Some(checked_state_str(current)),
            adornment,
            adornment_id,
            skip_auto_adornment,
            close_on_select: true,
            trailing: Some(trailing),
            on_select: Some(on_select),
            r#as,
            attributes,
            {children}
        }
    }
}

/// Exclusive choice row inside a [`ContextMenuRadioGroup`].
#[component]
pub fn ContextMenuRadioItem(
    /// Value representing this radio choice within its [`ContextMenuRadioGroup`].
    #[props(into)]
    value: String,
    /// Offset the leading edge to align with inset rows.
    #[props(default)]
    inset: bool,
    /// Disable interaction and skip during keyboard navigation.
    #[props(default)]
    disabled: bool,
    /// Text used for typeahead search and deterministic adornment identity.
    text_value: Option<String>,
    /// Optional adornment override.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for the automatic adornment.
    adornment_id: Option<String>,
    /// Skip automatic icon adornment.
    #[props(default)]
    skip_auto_adornment: bool,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let radio = use_context::<RadioGroupContext>();
    let selected = use_memo({
        let value = value.clone();
        move || (radio.value)() == value
    });
    let is_checked = selected();
    let check_state = if is_checked {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    };

    let on_select = use_callback(move |()| {
        radio.set_value.call(value.clone());
    });

    let trailing = rsx! {
        span { class: "v-menu__check", "aria-hidden": "true",
            if is_checked {
                span {
                    "data-slot": "context-menu-item-indicator",
                    "data-part": "indicator",
                    "data-state": "checked",
                    AnimatedIcon { icon: icons::DOT, preset: IconMotion::Validation }
                }
            }
        }
    };

    rsx! {
        MenuItemShell {
            slot: "context-menu-radio-item",
            role: "menuitemradio",
            variant: ContextMenuItemVariant::Default,
            inset,
            disabled,
            text_value,
            aria_checked: Some(aria_checked_str(check_state)),
            data_state: Some(checked_state_str(check_state)),
            adornment,
            adornment_id,
            skip_auto_adornment,
            close_on_select: true,
            trailing: Some(trailing),
            on_select: Some(on_select),
            r#as,
            attributes,
            {children}
        }
    }
}

/// Context provider grouping a [`ContextMenuSubTrigger`] and [`ContextMenuSubContent`].
#[component]
pub fn ContextMenuSub(
    /// Controlled open state for this submenu.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called when the submenu opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    children: Element,
) -> Element {
    let root = use_context::<RootMenuContext>();
    let mut parent_level = use_context::<MenuLevelContext>();
    let (id, content_id_raw, trigger_id_raw) = use_hook(|| {
        let id = NEXT_MENU_ID.fetch_add(1, Ordering::Relaxed);
        (
            id,
            format!("cojeev-context-menu-sub-content-{id}"),
            format!("cojeev-context-menu-sub-trigger-{id}"),
        )
    });
    let content_id = use_memo(move || content_id_raw.clone());
    let trigger_id = use_memo(move || trigger_id_raw.clone());
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    let trigger = use_signal(|| None::<HtmlElement>);
    let content = use_signal(|| None::<HtmlElement>);
    let opened_by_keyboard = use_signal(|| false);

    // Sync sibling exclusivity with parent menu level.
    use_effect(move || {
        if (open)() {
            if *parent_level.open_sub_id.peek() != Some(id) {
                parent_level.open_sub_id.set(Some(id));
            }
        } else if *parent_level.open_sub_id.peek() == Some(id) {
            parent_level.open_sub_id.set(None);
        }
    });
    use_effect(move || {
        let active_sub = (parent_level.open_sub_id)();
        if active_sub != Some(id) && *open.peek() {
            set_open.call(false);
        }
    });
    // Close submenu automatically when the root menu closes.
    use_effect(move || {
        if !(root.open)() && *open.peek() {
            set_open.call(false);
        }
    });

    use_context_provider(|| SubMenuContext {
        id,
        parent_level,
        content_id,
        trigger_id,
        open,
        set_open,
        trigger,
        content,
        opened_by_keyboard,
    });

    rsx! { {children} }
}

/// Row inside a menu that opens its nested [`ContextMenuSubContent`].
#[component]
pub fn ContextMenuSubTrigger(
    /// Offset the leading edge to align with inset rows.
    #[props(default)]
    inset: bool,
    /// Disable opening this submenu.
    #[props(default)]
    disabled: bool,
    /// Text used for typeahead search and deterministic adornment identity.
    text_value: Option<String>,
    /// Optional adornment override.
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for the automatic adornment.
    adornment_id: Option<String>,
    /// Skip automatic icon adornment.
    #[props(default)]
    skip_auto_adornment: bool,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let root = use_context::<RootMenuContext>();
    let mut sub = use_context::<SubMenuContext>();
    let mut parent = sub.parent_level;
    let mut highlighted = use_signal(|| false);
    let mut open_timer = use_hook(|| CopyValue::new(None::<Timer>));

    let is_open = (sub.open)();
    let identity = adornment_id
        .or_else(|| text_value.clone())
        .unwrap_or_default();

    let open_sub = use_callback(move |from_keyboard: bool| {
        if disabled {
            return;
        }
        open_timer.set(None);
        sub.opened_by_keyboard.set(from_keyboard);
        parent.open_sub_id.set(Some(sub.id));
        sub.set_open.call(true);
    });

    let on_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        sub.trigger.set(el);
    });
    let on_click = use_callback(move |_: MouseEvent| {
        if disabled {
            return;
        }
        if let Some(el) = sub.trigger.peek().as_ref() {
            focus_element(el);
        }
        if !*sub.open.peek() {
            open_sub.call(false);
        }
    });
    let on_keydown = use_callback(move |event: KeyboardEvent| {
        if disabled {
            return;
        }
        let key = event.key().to_string();
        let typing_ahead = !parent.search.peek().is_empty();
        if typing_ahead && key == " " {
            return;
        }
        if is_sub_open_key(&key, root.dir.is_rtl()) {
            event.prevent_default();
            event.stop_propagation();
            open_sub.call(true);
        }
    });
    let on_focus = use_callback(move |_: FocusEvent| {
        if !disabled {
            highlighted.set(true);
        }
    });
    let on_blur = use_callback(move |_: FocusEvent| {
        highlighted.set(false);
    });
    let on_pointermove = use_callback(move |event: PointerEvent| {
        if !BROWSER {
            return;
        }
        if let Some(raw) = event.data().downcast::<web_sys::PointerEvent>()
            && raw.pointer_type() == "mouse"
        {
            let (x, y) = dom::position(raw);
            if disabled || is_pointer_moving_to_submenu(&parent, x, y) {
                return;
            }
            if let Some(el) = sub.trigger.peek().as_ref() {
                focus_element(el);
            }
            if !*sub.open.peek() && open_timer.peek().is_none() {
                parent.grace_intent.set(None);
                open_timer.set(Some(timer::after(SUB_OPEN_DELAY_MS, move || {
                    open_sub.call(false);
                    let _ = open_timer.try_write().map(|mut t| *t = None);
                })));
            }
        }
    });
    let on_pointerleave = use_callback(move |event: PointerEvent| {
        open_timer.set(None);
        if !BROWSER {
            return;
        }
        if let Some(raw) = event.data().downcast::<web_sys::PointerEvent>()
            && raw.pointer_type() == "mouse"
        {
            let (x, y) = dom::position(raw);
            if let Some(content) = sub.content.peek().as_ref() {
                let rect = content.get_bounding_client_rect();
                let side = if content.get_attribute("data-side").as_deref() == Some("left") {
                    Side::Left
                } else {
                    Side::Right
                };
                let right_side = side == Side::Right;
                let bleed = if right_side { -5.0 } else { 5.0 };
                let near_edge = if right_side {
                    rect.left()
                } else {
                    rect.right()
                };
                let far_edge = if right_side {
                    rect.right()
                } else {
                    rect.left()
                };
                parent.grace_intent.set(Some(GraceIntent {
                    polygon: vec![
                        (x + bleed, y),
                        (near_edge, rect.top()),
                        (far_edge, rect.top()),
                        (far_edge, rect.bottom()),
                        (near_edge, rect.bottom()),
                    ],
                    side,
                }));
                parent
                    .grace_timer
                    .set(Some(timer::after(SUB_GRACE_MS, move || {
                        let _ = parent.grace_intent.try_write().map(|mut g| *g = None);
                    })));
            } else {
                parent.grace_intent.set(None);
            }
        }
    });

    let is_highlighted = highlighted();
    let controls = is_open.then(|| (sub.content_id)());
    let base = attributes!(div {
        class: "v-menu__item",
        id: (sub.trigger_id)(),
        role: "menuitem",
        tabindex: if is_highlighted && !disabled {
            Some("0")
        } else {
            Some("-1")
        },
        aria_haspopup: "menu",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_controls: controls,
        aria_disabled: disabled.then_some("true"),
        "data-slot": "context-menu-sub-trigger",
        "data-part": "item",
        "data-state": state_str(is_open),
        "data-orientation": "vertical",
        "data-radix-collection-item": "",
        "data-inset": inset.then_some("true"),
        "data-disabled": disabled.then_some("true"),
        "data-highlighted": is_highlighted.then_some("true"),
        onmounted: on_mount,
        onclick: on_click,
        onkeydown: on_keydown,
        onfocus: on_focus,
        onblur: on_blur,
        onpointermove: on_pointermove,
        onpointerleave: on_pointerleave,
    });
    let merged = merge(vec![base, attributes]);

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => {
            let body = render_menu_item_body(
                children,
                adornment,
                identity,
                skip_auto_adornment,
                Some(rsx! {
                    StateChevron { direction: StateChevronDirection::Right }
                }),
            );
            rsx! { div { ..merged, {body} } }
        }
    }
}

/// Renders active [`ContextMenuSubContent`] portals as top-level siblings of the root menu
/// content so submenus escape parent transforms, scroll viewports, and overlay wrappers.
#[component]
fn ContextMenuSubPortalHost() -> Element {
    let root = use_context::<RootMenuContext>();
    let entries = (root.sub_portals)();
    rsx! {
        for entry in entries {
            ContextMenuSubContentPortalItem {
                key: "{entry.id}",
                entry,
            }
        }
    }
}

#[component]
fn ContextMenuSubContentPortalItem(entry: SubPortalEntry) -> Element {
    let mut root = use_context::<RootMenuContext>();
    let sub = entry.sub;
    let id = entry.id;
    let force_mount = entry.force_mount;
    use_context_provider(|| sub);
    rsx! {
        ContextMenuSubContentInner {
            side_offset: entry.side_offset,
            align: entry.align,
            align_offset: entry.align_offset,
            avoid_collisions: entry.avoid_collisions,
            collision_padding: entry.collision_padding,
            sticky: entry.sticky,
            portal: entry.portal,
            hide_when_detached: entry.hide_when_detached,
            r#loop: entry.r#loop,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*sub.open.peek() {
                    let _ = root.sub_portals.try_write().map(|mut list| {
                        list.retain(|item| item.id != id);
                    });
                }
            },
            attributes: entry.attributes,
            {entry.children}
        }
    }
}

/// Floating submenu panel anchored to its [`ContextMenuSubTrigger`] on its own overlay layer so
/// `Escape` closes only the submenu before closing the parent menu.
#[component]
pub fn ContextMenuSubContent(
    /// Distance in pixels from the parent trigger along the main axis.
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
    /// Hide the overlay when its anchor falls outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Wrap keyboard navigation between first and last items.
    #[props(default)]
    r#loop: bool,
    /// Override [`ContextMenuPortal`]'s `force_mount` setting.
    force_mount: Option<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut root = use_context::<RootMenuContext>();
    let sub = use_context::<SubMenuContext>();
    let portal_ctx = try_use_context::<PortalContext>();
    let force_mount = force_mount.unwrap_or_else(|| portal_ctx.is_some_and(|p| p.force_mount));
    let mut mounted = use_signal(|| force_mount || *sub.open.peek());

    use_effect(move || {
        if (force_mount || (sub.open)()) && !*mounted.peek() {
            mounted.set(true);
        }
    });

    if BROWSER {
        let should_mount = force_mount || (sub.open)();
        let entry = SubPortalEntry {
            id: sub.id,
            sub,
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            r#loop,
            force_mount,
            attributes,
            children,
        };
        use_effect(use_reactive(
            (&should_mount, &entry),
            move |(should_mount, entry)| {
                if should_mount {
                    let mut list = root.sub_portals.write();
                    if let Some(existing) = list.iter_mut().find(|item| item.id == entry.id) {
                        *existing = entry;
                    } else {
                        list.push(entry);
                    }
                }
            },
        ));
        use_drop(move || {
            let _ = root.sub_portals.try_write().map(|mut list| {
                list.retain(|item| item.id != sub.id);
            });
        });
        return rsx! {};
    }

    if !force_mount && !(sub.open)() && !mounted() {
        return rsx! {};
    }

    rsx! {
        ContextMenuSubContentInner {
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            r#loop,
            force_mount,
            on_exit_complete: move |()| {
                if !force_mount && !*sub.open.peek() {
                    mounted.set(false);
                }
            },
            attributes,
            {children}
        }
    }
}

#[component]
fn ContextMenuSubContentInner(
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    portal: bool,
    hide_when_detached: bool,
    r#loop: bool,
    force_mount: bool,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut root = use_context::<RootMenuContext>();
    let mut sub = use_context::<SubMenuContext>();
    let is_open = (sub.open)();
    let open_signal: ReadSignal<bool> = sub.open.into();
    let side = if root.dir.is_rtl() {
        Side::Left
    } else {
        Side::Right
    };

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let open_sub_id = use_signal(|| None::<usize>);
    let search = use_signal(String::new);
    let search_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let grace_intent = use_signal(|| None::<GraceIntent>);
    let grace_timer = use_hook(|| CopyValue::new(None::<Timer>));
    let last_pointer_x = use_hook(|| CopyValue::new(0.0_f64));
    let pointer_dir_right = use_hook(|| CopyValue::new(true));

    let mut level = use_context_provider(|| MenuLevelContext {
        content_el,
        r#loop,
        open_sub_id,
        search,
        search_timer,
        grace_intent,
        grace_timer,
        last_pointer_x,
        pointer_dir_right,
    });

    let anchor = use_memo(move || (sub.trigger)().map(OverlayAnchor::Element));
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
        rtl: root.dir.is_rtl(),
    });

    use_overlay_position_anchor(
        anchor.into(),
        wrapper_el.into(),
        content_el.into(),
        options.into(),
        "context-menu",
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
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        wrapper_el.set(el);
    });
    let on_content_mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        group_mount.call(event.clone());
        flow_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref el) = el {
            register_menu_content(root.menu_contents, el);
        }
        content_el.set(el.clone());
        sub.content.set(el);
    });

    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (sub.open)();
        let Some(content) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            if *sub.opened_by_keyboard.peek() {
                if let Some(first) = enabled_items_in(&content).first() {
                    focus_element(first);
                } else {
                    focus_element(&content);
                }
            }
        } else if !open {
            auto_focused.set(false);
        }
    });

    use_drop(move || {
        if let Ok(Some(el)) = content_el.try_read().map(|c| c.clone()) {
            unregister_menu_content(root.menu_contents, &el);
        }
        let _ = sub.content.try_write().map(|mut c| *c = None);
        clear_search(level);
    });

    let close_only_sub = use_callback(move |()| {
        sub.opened_by_keyboard.set(false);
        sub.set_open.call(false);
        if BROWSER && let Some(trigger) = sub.trigger.peek().as_ref() {
            restore_focus(trigger);
        }
    });

    // Submenu pushes onto the shared overlay stack above root so Escape closes strictly this
    // submenu first, leaving the parent menu open.
    let on_outside_pointer = use_callback(move |is_right_click: bool| {
        let in_tree = *root.last_pointer_in_tree.peek();
        sub.opened_by_keyboard.set(false);
        sub.set_open.call(false);
        if !in_tree {
            if root.modal {
                root.right_click_outside.set(is_right_click);
            } else {
                root.interacted_outside.set(true);
            }
            root.set_open.call(false);
        }
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(sub.trigger.into()),
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        close_only_sub,
        on_outside_pointer,
    );

    let on_keydown = use_callback(move |event: KeyboardEvent| {
        handle_menu_keydown(
            &event,
            level,
            content_el.peek().as_ref(),
            Some((root.dir.is_rtl(), close_only_sub)),
        );
    });
    let on_pointermove = use_callback(move |event: PointerEvent| {
        if !BROWSER {
            return;
        }
        if let Some(raw) = event.data().downcast::<web_sys::PointerEvent>()
            && raw.pointer_type() == "mouse"
        {
            update_pointer_dir(&mut level, dom::position(raw).0);
        }
    });

    let base = attributes!(div {
        class: "v-menu",
        id: (sub.content_id)(),
        role: "menu",
        aria_orientation: "vertical",
        aria_labelledby: (sub.trigger_id)(),
        tabindex: "-1",
        dir: root.dir.as_str(),
        "data-slot": "context-menu-sub-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-orientation": "vertical",
        "data-radix-menu-content": "",
        style: "outline: none; pointer-events: auto;",
        onmounted: on_content_mount,
        onkeydown: on_keydown,
        onpointermove: on_pointermove,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: root.dir.as_str(),
            popover: portal.then_some("manual"),
            onmounted: on_wrapper_mount,
            div {
                ..merged,
                ScrollAreaList {
                    {children}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roving_navigation_respects_bounds_and_loop() {
        assert_eq!(roving_index(None, 3, MenuNavKey::Down, false), Some(0));
        assert_eq!(roving_index(None, 3, MenuNavKey::Up, false), Some(2));
        assert_eq!(roving_index(Some(0), 3, MenuNavKey::Up, false), Some(0));
        assert_eq!(roving_index(Some(0), 3, MenuNavKey::Up, true), Some(2));
        assert_eq!(roving_index(Some(2), 3, MenuNavKey::Down, false), Some(2));
        assert_eq!(roving_index(Some(2), 3, MenuNavKey::Down, true), Some(0));
        assert_eq!(roving_index(Some(1), 3, MenuNavKey::Home, false), Some(0));
        assert_eq!(roving_index(Some(1), 3, MenuNavKey::End, false), Some(2));
        assert_eq!(roving_index(None, 0, MenuNavKey::Down, true), None);
    }

    #[test]
    fn typeahead_matches_prefix_and_cycles_repeated_letters() {
        let items = ["Cut", "Copy", "Duplicate", "Delete", "Pin note"];
        assert_eq!(next_match(&items, "d", None), Some(2));
        assert_eq!(next_match(&items, "d", Some("Duplicate")), Some(3));
        assert_eq!(next_match(&items, "dd", Some("Duplicate")), Some(3));
        assert_eq!(next_match(&items, "pin", None), Some(4));
        assert_eq!(next_match(&items, "c", Some("Cut")), Some(1));
        assert_eq!(next_match(&items, "z", None), None);
        assert_eq!(next_match(&items, "", None), None);
    }

    #[test]
    fn grace_polygon_detects_points_inside_and_outside() {
        let triangle = [(0.0, 50.0), (100.0, 0.0), (100.0, 100.0)];
        assert!(is_point_in_polygon(60.0, 50.0, &triangle));
        assert!(is_point_in_polygon(90.0, 10.0, &triangle));
        assert!(!is_point_in_polygon(10.0, 10.0, &triangle));
        assert!(!is_point_in_polygon(120.0, 50.0, &triangle));
        assert!(!is_point_in_polygon(
            10.0,
            10.0,
            &[(0.0, 0.0), (10.0, 10.0)]
        ));
    }

    #[test]
    fn submenu_keys_flip_in_rtl() {
        assert!(is_sub_open_key("ArrowRight", false));
        assert!(!is_sub_open_key("ArrowLeft", false));
        assert!(is_sub_open_key("Enter", false));
        assert!(is_sub_open_key(" ", false));
        assert!(is_sub_close_key("ArrowLeft", false));
        assert!(!is_sub_close_key("ArrowRight", false));

        assert!(is_sub_open_key("ArrowLeft", true));
        assert!(!is_sub_open_key("ArrowRight", true));
        assert!(is_sub_close_key("ArrowRight", true));
        assert!(!is_sub_close_key("ArrowLeft", true));
    }

    #[test]
    fn menu_adornment_keeps_a_single_layer() {
        match menu_adornment(None) {
            ItemAdornmentValue::Config(cfg) => {
                assert_eq!(cfg.show_background, Some(false));
                assert_eq!(cfg.show_icon, None);
            }
            other => panic!("expected Config, got {other:?}"),
        }
        match menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_background: Some(true),
            ..Default::default()
        }))) {
            ItemAdornmentValue::Config(cfg) => {
                assert_eq!(cfg.show_background, Some(true));
                assert_eq!(cfg.show_icon, Some(false));
            }
            other => panic!("expected Config, got {other:?}"),
        }
        match menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_icon: Some(false),
            ..Default::default()
        }))) {
            ItemAdornmentValue::Config(cfg) => {
                assert_eq!(cfg.show_icon, Some(false));
            }
            other => panic!("expected Config, got {other:?}"),
        }
        assert!(matches!(
            menu_adornment(Some(ItemAdornmentValue::None)),
            ItemAdornmentValue::None
        ));
    }
}
