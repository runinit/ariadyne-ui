//! Opens a list of options from a trigger and stores one selected value.
//!
//! Exports [`Select`], [`SelectContent`], [`SelectGroup`], [`SelectItem`], [`SelectLabel`],
//! [`SelectScrollDownButton`], [`SelectScrollUpButton`], [`SelectSeparator`], [`SelectTrigger`],
//! and [`SelectValue`], plus [`SelectPosition`].
//!
//! Per D5 and D6, this module uses the shared controlled state hook directly rather than
//! wrapping `dioxus_primitives::select::Select`. Primitives' `Select` requires explicit `index`
//! props on every option, wraps the root in a `<div>`, lacks top-layer (`popover="manual"`)
//! collision-aware positioning, omits `data-slot`/`data-part`/`data-highlighted`/`data-placeholder`
//! markers, lacks scroll buttons, and does not handle HTML form reset semantics.
//!
//! Note on [`SelectValue`]: because Dioxus cannot render closed [`SelectContent`] children into a
//! detached `DocumentFragment` portal, pass the selected label as children to [`SelectValue`] when
//! rendering a controlled or initially non-empty value on the server or before the menu first
//! opens. Once opened, each [`SelectItem`] registers its `text_value` (or rendered text) so
//! subsequent selections update an empty [`SelectValue`] automatically.
//!
//! Note on [`SelectItem::description`]: accepts `Option<String>` (matching `MultiSelect`) rather
//! than arbitrary rich JSX nodes.

use super::{
    AnimatedIcon, ControlRadius, Direction, FieldAppearance, Icon, IconMotion, IconSize,
    ItemAdornment, ItemAdornmentValue, ScrollAreaList, StateChevron, icons,
};
use crate::attributes::attributes;
use crate::{Controlled, controlled::use_controlled_resettable};
use crate::{
    attributes::{merge, style},
    motion::{
        FlowAppearanceKind, FlowOptions, MorphCategory, OverlayLayerConfig,
        PointerGestureResetGuard, arm_pointer_gesture_reset_for_pointer, focus_no_scroll,
        restore_focus, use_closing_wrapper_passthrough, use_flow_appearance, use_flow_group,
        use_flow_press, use_modal_pointer_shield, use_morph, use_overlay_layer,
        use_overlay_position,
    },
    position::{Align, Padding, PositionOptions, Side, Sticky},
};
use dioxus::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, Node};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{
    dom::{self, ElementExt, StyleExt},
    timer,
};
#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

const BROWSER: bool = cfg!(target_arch = "wasm32");
#[cfg(target_arch = "wasm32")]
const TYPEAHEAD_TIMEOUT_MS: f64 = 1000.0;
#[cfg(target_arch = "wasm32")]
const SCROLL_STEP_PX: f64 = 5.0;
#[cfg(target_arch = "wasm32")]
const SCROLL_INTERVAL_MS: f64 = 50.0;

/// Placement strategy for [`SelectContent`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SelectPosition {
    /// Positioned relative to the trigger with collision handling (default).
    #[default]
    Popper,
    /// Positioned flush against the trigger edge (`side_offset = 0.0`) inside the top layer.
    ItemAligned,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum OpenEdge {
    SelectedOrFirst,
    Last,
}

#[derive(Clone, Debug, PartialEq)]
struct ItemEntry {
    value: String,
    label: String,
    disabled: bool,
    el: Option<HtmlElement>,
}

#[derive(Clone, Debug, PartialEq)]
struct OptionMeta {
    value: String,
    label: String,
    disabled: bool,
}

#[derive(Clone, Copy)]
struct SelectContext {
    content_id: Memo<String>,
    value: Memo<String>,
    set_value: Callback<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    disabled: ReadSignal<bool>,
    required: bool,
    has_name: bool,
    dir: Memo<Direction>,
    pointer: Signal<bool>,
    trigger_width: CopyValue<i32>,
    trigger_el: Signal<Option<HtmlElement>>,
    labels: Signal<HashMap<String, String>>,
    options: Signal<Vec<OptionMeta>>,
    items: Signal<BTreeMap<usize, ItemEntry>>,
    highlighted: Signal<Option<String>>,
    open_edge: Signal<OpenEdge>,
    interacted_outside: Signal<bool>,
    handled_pointer_down: Signal<bool>,
    typeahead_buffer: Signal<String>,
    #[cfg(target_arch = "wasm32")]
    typeahead_timer: Signal<Option<Rc<RefCell<Option<timer::Timer>>>>>,
}

#[derive(Clone, Copy)]
struct GroupContext {
    label_id: Memo<String>,
    label_ids: Signal<Vec<(usize, String)>>,
}

#[derive(Clone, Copy)]
struct ScrollStateContext {
    #[cfg_attr(not(target_arch = "wasm32"), expect(dead_code))]
    viewport: Signal<Option<HtmlElement>>,
    can_scroll_up: Signal<bool>,
    can_scroll_down: Signal<bool>,
}

#[cfg(target_arch = "wasm32")]
struct TriggerWidthGuard(
    #[expect(dead_code, reason = "keeps trigger ResizeObserver alive")] dom::Resizes,
);

#[cfg(not(target_arch = "wasm32"))]
struct TriggerWidthGuard;

#[cfg(target_arch = "wasm32")]
fn sync_select_anchor_width(
    trigger: &HtmlElement,
    content: &HtmlElement,
    width_store: &mut CopyValue<i32>,
) {
    let w = trigger.offset_width();
    if *width_store.peek() != w {
        width_store.set(w);
    }
    content.style_to("--select-anchor-width", &format!("{w}px"));
}

#[cfg(target_arch = "wasm32")]
struct ScrollButtonGuard {
    _listener: Option<dom::Listener>,
}

#[cfg(target_arch = "wasm32")]
struct AutoScrollGuard {
    timer: Rc<RefCell<Option<timer::Timer>>>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for AutoScrollGuard {
    fn drop(&mut self) {
        self.timer.borrow_mut().take();
    }
}

#[cfg(target_arch = "wasm32")]
struct AutoFocusTimerHolder(
    #[expect(dead_code, reason = "cancels pending focus timer on drop")] timer::Timer,
);

#[cfg(not(target_arch = "wasm32"))]
struct AutoFocusTimerHolder;

/// Simplifies menu row decoration to one layer: a glyph by default, or an explicit silhouette.
fn menu_adornment(value: ItemAdornmentValue) -> ItemAdornmentValue {
    super::item_adornment::menu_adornment(Some(value))
}

/// Resolves the display label for `value` from registered items, falling back to `value`.
fn display_value_text(value: &str, labels: &HashMap<String, String>) -> String {
    labels
        .get(value)
        .filter(|label| !label.is_empty())
        .cloned()
        .unwrap_or_else(|| value.to_string())
}

/// Computes whether the viewport can scroll up or down.
#[cfg_attr(not(any(test, target_arch = "wasm32")), expect(dead_code))]
fn can_scroll_edges(scroll_top: f64, client_height: f64, scroll_height: f64) -> (bool, bool) {
    (
        scroll_top > 0.5,
        scroll_top + client_height < scroll_height - 1.0,
    )
}

/// Finds the next or previous enabled index relative to `current`.
fn find_next_enabled(
    disabled: &[bool],
    current: Option<usize>,
    delta: isize,
    wrap: bool,
) -> Option<usize> {
    let len = disabled.len();
    if len == 0 || delta == 0 {
        return None;
    }
    let step = if delta > 0 { 1isize } else { -1isize };
    let start = match current {
        Some(idx) if idx < len => idx as isize + step,
        _ if step > 0 => 0,
        _ => len as isize - 1,
    };
    if wrap {
        for offset in 0..len {
            let idx = (start + step * offset as isize).rem_euclid(len as isize) as usize;
            if !disabled[idx] {
                return Some(idx);
            }
        }
        None
    } else {
        let mut idx = start;
        while idx >= 0 && (idx as usize) < len {
            let u = idx as usize;
            if !disabled[u] {
                return Some(u);
            }
            idx += step;
        }
        None
    }
}

/// Finds the first (`from_end = false`) or last (`from_end = true`) enabled index.
fn find_edge_enabled(disabled: &[bool], from_end: bool) -> Option<usize> {
    if from_end {
        disabled.iter().rposition(|&d| !d)
    } else {
        disabled.iter().position(|&d| !d)
    }
}

/// Matches Radix's `findNextItem` typeahead algorithm.
fn find_typeahead_match(
    items: &[ItemEntry],
    search: &str,
    current: Option<usize>,
) -> Option<usize> {
    let trimmed = search.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    let is_repeated = {
        let mut chars = trimmed.chars();
        if let Some(first) = chars.next() {
            trimmed.chars().count() > 1 && chars.all(|c| c.eq_ignore_ascii_case(&first))
        } else {
            false
        }
    };
    let normalized_search = if is_repeated {
        trimmed.chars().next()?.to_lowercase().collect::<String>()
    } else {
        trimmed.to_lowercase()
    };

    let advance = is_repeated || normalized_search.chars().count() == 1;
    let start = current
        .filter(|&i| items.get(i).is_some_and(|item| !item.disabled))
        .map_or(0, |i| i + usize::from(advance));
    (start..items.len()).chain(0..start).find(|&i| {
        let item = &items[i];
        !item.disabled
            && item
                .label
                .trim()
                .to_lowercase()
                .starts_with(&normalized_search)
    })
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn register_label(mut labels: Signal<HashMap<String, String>>, value: &str, label: &str) {
    let label = label.trim();
    if label.is_empty() || labels.peek().get(value).is_some_and(|old| old == label) {
        return;
    }
    labels.write().insert(value.to_string(), label.to_string());
}

fn mounted_items(items: &BTreeMap<usize, ItemEntry>) -> Vec<ItemEntry> {
    let mut seen = HashSet::new();
    let mut unique = Vec::new();
    for item in items.values().rev() {
        if seen.insert(item.value.as_str()) {
            unique.push(item.clone());
        }
    }
    unique.reverse();
    unique
}

fn option_metadata(mut sorted: Vec<ItemEntry>) -> Vec<OptionMeta> {
    if BROWSER {
        sort_items_by_dom_order(&mut sorted);
    }
    sorted
        .into_iter()
        .map(|i| OptionMeta {
            value: i.value,
            label: i.label,
            disabled: i.disabled,
        })
        .collect()
}

fn sync_options_from_items(sorted: Vec<ItemEntry>, mut options: Signal<Vec<OptionMeta>>) {
    let next = option_metadata(sorted);
    if *options.peek() != next {
        options.set(next);
    }
}

#[cfg(target_arch = "wasm32")]
fn queue_options_sync(ctx: SelectContext, mut queued: CopyValue<bool>) {
    let Some(window) = dom::window() else {
        return;
    };
    if queued.replace(true) {
        return;
    }
    let callback = wasm_bindgen::closure::Closure::once_into_js(move || {
        let Ok(mut pending) = queued.try_write() else {
            return;
        };
        *pending = false;
        let Ok(items) = ctx.items.try_read() else {
            return;
        };
        if !items.is_empty() {
            sync_options_from_items(mounted_items(&items), ctx.options);
        }
    });
    window.queue_microtask(callback.unchecked_ref());
}

#[cfg(target_arch = "wasm32")]
fn select_items_moved(records: &[web_sys::MutationRecord]) -> bool {
    for record in records {
        let nodes = record.removed_nodes();
        for index in 0..nodes.length() {
            let Some(node) = nodes.item(index) else {
                continue;
            };
            if !node.is_connected() {
                continue;
            }
            let Some(element) = node.dyn_ref::<web_sys::Element>() else {
                continue;
            };
            if element.is(r#"[data-slot="select-item"]"#)
                || element
                    .query_selector(r#"[data-slot="select-item"]"#)
                    .ok()
                    .flatten()
                    .is_some()
            {
                return true;
            }
        }
    }
    false
}

fn sort_items_by_dom_order(items: &mut [ItemEntry]) {
    items.sort_by(|a, b| match (&a.el, &b.el) {
        (Some(ea), Some(eb)) => {
            let na: &Node = ea.as_ref();
            let nb: &Node = eb.as_ref();
            let pos = na.compare_document_position(nb);
            if pos & Node::DOCUMENT_POSITION_FOLLOWING != 0 {
                std::cmp::Ordering::Less
            } else if pos & Node::DOCUMENT_POSITION_PRECEDING != 0 {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        }
        _ => std::cmp::Ordering::Equal,
    });
}

fn sorted_items(items_sig: Signal<BTreeMap<usize, ItemEntry>>) -> Vec<ItemEntry> {
    let mut list = mounted_items(&items_sig.peek());
    if BROWSER {
        sort_items_by_dom_order(&mut list);
    }
    list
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

    fn clear(&mut self) {
        self.handled_pointer_down = false;
    }
}

#[cfg(target_arch = "wasm32")]
fn scroll_item_into_select_viewport(el: &HtmlElement) {
    let Ok(Some(vp_node)) = el.closest("[data-radix-select-viewport],.v-scroll__viewport") else {
        return;
    };
    let Ok(vp) = vp_node.dyn_into::<HtmlElement>() else {
        return;
    };
    super::menu_shared::reveal_item(el, &vp);
}

#[cfg(not(target_arch = "wasm32"))]
fn scroll_item_into_select_viewport(_el: &HtmlElement) {}

#[cfg(target_arch = "wasm32")]
fn focus_initial_select_item(
    ctx: SelectContext,
    content_el: Signal<Option<HtmlElement>>,
    mut auto_focused: CopyValue<bool>,
) {
    if auto_focused.try_read().is_ok_and(|v| *v) || !ctx.open.try_read().is_ok_and(|v| *v) {
        return;
    }
    let Ok(mut sorted) = ctx.items.try_read().map(|v| mounted_items(&v)) else {
        return;
    };
    if sorted.is_empty() {
        return;
    }
    let _ = auto_focused.try_write().map(|mut v| *v = true);
    sort_items_by_dom_order(&mut sorted);
    let current_hl = ctx.highlighted.try_read().ok().and_then(|v| v.clone());
    let edge = ctx
        .open_edge
        .try_read()
        .map_or(OpenEdge::SelectedOrFirst, |v| *v);
    let selected_val = ctx.value.try_read().map(|v| v.clone()).unwrap_or_default();
    let target = current_hl
        .as_deref()
        .and_then(|val| sorted.iter().find(|i| !i.disabled && i.value == val))
        .or_else(|| {
            if edge == OpenEdge::Last {
                sorted.iter().rev().find(|i| !i.disabled)
            } else {
                sorted
                    .iter()
                    .find(|i| !i.disabled && i.value == selected_val)
                    .or_else(|| sorted.iter().find(|i| !i.disabled))
            }
        });
    if let Some(entry) = target {
        highlight_and_focus(ctx, entry);
    } else if let Ok(content) = content_el.try_read()
        && let Some(content) = content.as_ref()
    {
        focus_no_scroll(content);
    }
}

fn focus_item_entry(entry: &ItemEntry) {
    if BROWSER && let Some(el) = &entry.el {
        focus_no_scroll(el);
        scroll_item_into_select_viewport(el);
    }
}

fn highlight_and_focus(mut ctx: SelectContext, entry: &ItemEntry) {
    ctx.highlighted.set(Some(entry.value.clone()));
    focus_item_entry(entry);
}

fn return_focus_if_allowed(mut ctx: SelectContext) {
    let skip = ctx.interacted_outside.try_read().is_ok_and(|v| *v);
    let _ = ctx.interacted_outside.try_write().map(|mut v| *v = false);
    if !skip
        && BROWSER
        && let Ok(trigger) = ctx.trigger_el.try_read()
        && let Some(trigger) = trigger.as_ref()
    {
        restore_focus(trigger);
    }
}

#[cfg(target_arch = "wasm32")]
fn update_scroll_edges(
    viewport: Option<&HtmlElement>,
    mut can_up: Signal<bool>,
    mut can_down: Signal<bool>,
) {
    let (up, down) = match viewport {
        Some(el) => can_scroll_edges(
            el.scroll_top() as f64,
            el.client_height() as f64,
            el.scroll_height() as f64,
        ),
        None => (false, false),
    };
    if *can_up.peek() != up {
        can_up.set(up);
    }
    if *can_down.peek() != down {
        can_down.set(down);
    }
}

#[cfg(target_arch = "wasm32")]
fn schedule_typeahead_clear(mut ctx: SelectContext) {
    let existing = ctx.typeahead_timer.peek().clone();
    let slot = existing.unwrap_or_else(|| {
        let rc = Rc::new(RefCell::new(None));
        let _ = ctx
            .typeahead_timer
            .try_write()
            .map(|mut s| *s = Some(rc.clone()));
        rc
    });
    slot.borrow_mut().take();
    let slot_inner = slot.clone();
    let mut buffer = ctx.typeahead_buffer;
    *slot.borrow_mut() = Some(timer::after(TYPEAHEAD_TIMEOUT_MS, move || {
        let _ = buffer.try_write().map(|mut b| b.clear());
        slot_inner.borrow_mut().take();
    }));
}

#[cfg(not(target_arch = "wasm32"))]
fn schedule_typeahead_clear(_ctx: SelectContext) {}

fn append_typeahead(mut ctx: SelectContext, ch: &str) -> String {
    let mut next = ctx.typeahead_buffer.peek().clone();
    next.push_str(ch);
    ctx.typeahead_buffer.set(next.clone());
    schedule_typeahead_clear(ctx);
    next
}

fn clear_typeahead(mut ctx: SelectContext) {
    if !ctx.typeahead_buffer.peek().is_empty() {
        ctx.typeahead_buffer.set(String::new());
    }
    #[cfg(target_arch = "wasm32")]
    if let Some(slot) = ctx.typeahead_timer.peek().as_ref() {
        slot.borrow_mut().take();
    }
}

fn select_value_and_close(mut ctx: SelectContext, next: String) {
    if *ctx.disabled.peek() {
        return;
    }
    ctx.set_value.call(next);
    ctx.handled_pointer_down.set(false);
    ctx.interacted_outside.set(false);
    ctx.set_open.call(false);
}

fn is_keyboard_interaction_key_parts(key: &Key, has_shortcut_modifier: bool) -> bool {
    match key {
        Key::ArrowDown
        | Key::ArrowUp
        | Key::ArrowLeft
        | Key::ArrowRight
        | Key::Home
        | Key::End
        | Key::PageUp
        | Key::PageDown
        | Key::Tab
        | Key::Enter
        | Key::Escape => true,
        Key::Character(ch) => !has_shortcut_modifier && ch.chars().count() == 1,
        _ => false,
    }
}

/// Whether `event` is a real keyboard navigation, activation, or typeahead key rather than a
/// bare modifier or OS/capture shortcut key (e.g. Shift, Control, Meta, Alt, PrintScreen).
fn is_keyboard_interaction_key(event: &KeyboardEvent) -> bool {
    let mods = event.modifiers();
    is_keyboard_interaction_key_parts(&event.key(), mods.ctrl() || mods.meta() || mods.alt())
}

fn handle_open_key(ctx: SelectContext, event: &KeyboardEvent) -> bool {
    let key = event.key();
    let current_index = |items: &[ItemEntry]| {
        let highlighted = ctx.highlighted.peek();
        let value = highlighted.as_ref()?;
        let index = items.iter().position(|item| &item.value == value);
        // The highlighted item may have unmounted before focus moved to a surviving option.
        #[cfg(target_arch = "wasm32")]
        if index.is_none() {
            let active = dom::document()?
                .active_element()?
                .dyn_into::<HtmlElement>()
                .ok()?;
            return items
                .iter()
                .position(|item| item.el.as_ref() == Some(&active));
        }
        index
    };
    let commit = || {
        event.prevent_default();
        event.stop_propagation();
        let items = sorted_items(ctx.items);
        if let Some(idx) = current_index(&items)
            && !items[idx].disabled
        {
            select_value_and_close(ctx, items[idx].value.clone());
        }
    };

    match key {
        Key::ArrowDown | Key::ArrowUp | Key::Home | Key::End => {
            event.prevent_default();
            event.stop_propagation();
            clear_typeahead(ctx);
            let items = sorted_items(ctx.items);
            let disabled: Vec<bool> = items.iter().map(|i| i.disabled).collect();
            let next = match key {
                Key::ArrowDown => find_next_enabled(&disabled, current_index(&items), 1, false),
                Key::ArrowUp => find_next_enabled(&disabled, current_index(&items), -1, false),
                _ => find_edge_enabled(&disabled, key == Key::End),
            };
            if let Some(idx) = next {
                highlight_and_focus(ctx, &items[idx]);
            }
            true
        }
        Key::Enter => {
            clear_typeahead(ctx);
            commit();
            true
        }
        Key::Character(ref ch) if ch == " " && ctx.typeahead_buffer.peek().is_empty() => {
            commit();
            true
        }
        Key::Character(ref ch)
            if !event.modifiers().ctrl()
                && !event.modifiers().meta()
                && !event.modifiers().alt()
                && ch.chars().count() == 1 =>
        {
            let items = sorted_items(ctx.items);
            let search = append_typeahead(ctx, ch);
            if let Some(idx) = find_typeahead_match(&items, &search, current_index(&items)) {
                highlight_and_focus(ctx, &items[idx]);
            }
            true
        }
        _ => false,
    }
}

/// Root provider and inline menu host wrapper for a custom select control.
#[component]
pub fn Select(
    /// Controlled selected value.
    #[props(default, into)]
    value: Controlled<Option<String>>,
    /// Initial selected value when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Called when the selected value changes.
    #[props(default)]
    on_value_change: Callback<Option<String>>,
    /// Controlled open state.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called when the popup opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Disables the trigger and prevents opening.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Marks the control as required for assistive technologies and forms.
    #[props(default)]
    required: bool,
    /// Form field name submitted via a hidden input when present inside a form.
    #[props(default, into)]
    name: Option<String>,
    /// Explicit HTML form ID to associate reset and submission with.
    #[props(default, into)]
    form: Option<String>,
    /// Writing direction for trigger, popup, and scrollport.
    #[props(default)]
    dir: Option<Direction>,
    /// Attributes forwarded to the `span.v-menuhost` root container.
    #[props(default)]
    container_attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let dir = super::menu_shared::use_menu_direction(dir);
    let content_id_str = crate::id::use_instance_id("cojeev-select");
    let content_id = use_memo(move || content_id_str.clone());

    let (selected, set_value_inner, reset) =
        use_controlled_resettable(value, default_value, on_value_change);
    let current_value = use_memo(move || selected().unwrap_or_default());
    let (is_open, set_open) =
        super::menu_shared::use_menu_open(open, default_open, on_open_change, disabled);

    let pointer = use_signal(|| false);
    let trigger_width = use_hook(|| CopyValue::new(0i32));
    let trigger_el = use_signal(|| None::<HtmlElement>);
    let labels = use_signal(HashMap::<String, String>::new);
    let options = use_signal(Vec::<OptionMeta>::new);
    let items = use_signal(BTreeMap::<usize, ItemEntry>::new);
    // Cache labels across closes, with the same last-mounted winner as navigation and forms.
    use_effect(move || {
        for item in items.read().values() {
            register_label(labels, &item.value, &item.label);
        }
    });
    let highlighted = use_signal(|| None::<String>);
    let open_edge = use_signal(|| OpenEdge::SelectedOrFirst);
    let interacted_outside = use_signal(|| false);
    let handled_pointer_down = use_signal(|| false);
    let typeahead_buffer = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let typeahead_timer = use_signal(|| None::<Rc<RefCell<Option<timer::Timer>>>>);

    let mut host_el = use_signal(|| None::<HtmlElement>);
    let set_value = use_callback(move |next: String| {
        if *disabled.peek() || next == *current_value.peek() {
            return;
        }
        set_value_inner.call(Some(next));
    });

    let has_name = name.is_some();
    let ctx = use_context_provider(|| SelectContext {
        content_id,
        value: current_value,
        set_value,
        open: is_open,
        set_open,
        disabled,
        required,
        has_name,
        dir,
        pointer,
        trigger_width,
        trigger_el,
        labels,
        options,
        items,
        highlighted,
        open_edge,
        interacted_outside,
        handled_pointer_down,
        typeahead_buffer,
        #[cfg(target_arch = "wasm32")]
        typeahead_timer,
    });

    // Clear typeahead timer on unmount.
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        if let Some(slot) = typeahead_timer.peek().as_ref() {
            slot.borrow_mut().take();
        }
    });

    let reset_host = use_hook(|| ReadSignal::from(host_el));
    crate::form::use_form_reset(reset_host, form.clone(), reset);

    let mount_host = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        host_el.set(el);
    });

    let registered_options = ctx.options.read();
    let selected_val = (ctx.value)();
    let base = attributes!(span {
        class: "v-menuhost",
        "data-slot": "select",
        "data-part": "root",
        "data-select": "",
        onmounted: mount_host,
    });
    let merged = merge(vec![base, container_attributes]);

    rsx! {
        span { ..merged,
            {children}
        }
        if name.is_some() {
            select {
                "aria-hidden": "true",
                tabindex: "-1",
                name: name.clone(),
                disabled: disabled(),
                required: required,
                form: form.clone(),
                value: selected_val.clone(),
                style: "position:absolute;border:0;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;overflow-wrap:normal",
                if selected_val.is_empty() {
                    option { value: "", selected: true, disabled: true }
                }
                if registered_options.is_empty() && !selected_val.is_empty() {
                    option { value: selected_val.clone(), selected: true, "{selected_val}" }
                } else {
                    {registered_options.iter().map(|opt| rsx! {
                        option {
                            key: "{opt.value}",
                            value: opt.value.clone(),
                            selected: opt.value == selected_val,
                            disabled: opt.disabled,
                            "{opt.label}"
                        }
                    })}
                }
            }
        }
    }
}

/// Button that opens and closes the select menu, acting as its positioning anchor.
#[component]
pub fn SelectTrigger(
    /// Corner radius override.
    radius: Option<ControlRadius>,
    /// Surface treatment (`editorial` disables morph motion).
    appearance: Option<FieldAppearance>,
    /// Disables this trigger independently of the parent [`Select`].
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional pointer-down handler chained before the trigger's open logic.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Optional key-down handler chained before the trigger's keyboard logic.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Optional click handler chained before the trigger's toggle logic.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<SelectContext>();
    let is_open = (ctx.open)();
    let is_disabled = (ctx.disabled)() || disabled();
    let show_placeholder = (ctx.value)().is_empty();
    let controls = is_open.then(|| (ctx.content_id)());

    let morph_mount = use_morph(MorphCategory::Buttons);
    let press_mount = use_flow_press();
    let mut reset_guard = use_hook(|| CopyValue::new(None::<PointerGestureResetGuard>));
    use_drop(move || {
        reset_guard.set(None);
    });

    let mount = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        press_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        // Capture initial layout width (offsetWidth) non-reactively so the popup's first render
        // already matches the trigger without press springs resizing the portalled menu.
        #[cfg(target_arch = "wasm32")]
        if let Some(ref node) = el {
            ctx.trigger_width.set(node.offset_width());
        }
        ctx.trigger_el.set(el);
    });

    let handle_pointer_down = use_callback(move |event: PointerEvent| {
        if *ctx.disabled.peek() || *disabled.peek() {
            return;
        }
        if let Some(handler) = onpointerdown {
            handler.call(event.clone());
        }
        if super::event_helpers::is_pointer_default_prevented(&event) {
            super::menu_shared::suppress_trailing_click(
                &event,
                ctx.handled_pointer_down,
                reset_guard,
            );
            return;
        }
        let pointer_type = event.pointer_type();
        let mut state = TriggerGestureState {
            handled_pointer_down: *ctx.handled_pointer_down.peek(),
        };
        if pointer_type != "mouse" {
            state.clear();
            if *ctx.handled_pointer_down.peek() {
                ctx.handled_pointer_down.set(false);
            }
        }
        let primary = event
            .trigger_button()
            .is_some_and(|b| b == dioxus::html::input_data::MouseButton::Primary);
        let ctrl = event.modifiers().ctrl();
        if primary && !ctrl && !*ctx.pointer.peek() {
            ctx.pointer.set(true);
        }
        let next =
            state.on_pointer_down(&pointer_type, primary, ctrl, is_disabled, *ctx.open.peek());
        if state.handled_pointer_down != *ctx.handled_pointer_down.peek() {
            ctx.handled_pointer_down.set(state.handled_pointer_down);
            reset_guard.set(None);
        }
        if let Some(next_open) = next {
            let pointer_id = event.data().pointer_id();
            reset_guard.set(None);
            let mut handled = ctx.handled_pointer_down;
            reset_guard.set(Some(arm_pointer_gesture_reset_for_pointer(
                Some(pointer_id),
                move || {
                    let _ = handled.try_write().map(|mut v| *v = false);
                },
            )));
            if next_open {
                ctx.open_edge.set(OpenEdge::SelectedOrFirst);
                ctx.interacted_outside.set(false);
            }
            if BROWSER && let Some(trigger) = ctx.trigger_el.peek().as_ref() {
                focus_no_scroll(trigger);
            }
            ctx.set_open.call(next_open);
        }
    });

    let handle_click = use_callback(move |event: MouseEvent| {
        if *ctx.disabled.peek() || *disabled.peek() {
            return;
        }
        if let Some(handler) = onclick {
            handler.call(event.clone());
        }
        if super::event_helpers::is_mouse_default_prevented(&event) {
            return;
        }
        let mut state = TriggerGestureState {
            handled_pointer_down: *ctx.handled_pointer_down.peek(),
        };
        let next = state.on_click(is_disabled, *ctx.open.peek());
        if state.handled_pointer_down != *ctx.handled_pointer_down.peek() {
            ctx.handled_pointer_down.set(state.handled_pointer_down);
            reset_guard.set(None);
        }
        let Some(next_open) = next else {
            return;
        };
        if next_open {
            ctx.open_edge.set(OpenEdge::SelectedOrFirst);
            ctx.interacted_outside.set(false);
        }
        ctx.set_open.call(next_open);
    });

    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if *ctx.disabled.peek() || *disabled.peek() {
            return;
        }
        if let Some(handler) = onkeydown {
            handler.call(event.clone());
        }
        if super::event_helpers::is_key_default_prevented(&event) {
            return;
        }
        if is_keyboard_interaction_key(&event) {
            ctx.pointer.set(false);
        }
        if *ctx.handled_pointer_down.peek() {
            ctx.handled_pointer_down.set(false);
            reset_guard.set(None);
        }
        if *ctx.open.peek() {
            if matches!(event.key(), Key::Tab) {
                ctx.interacted_outside.set(true);
                ctx.set_open.call(false);
                return;
            }
            if handle_open_key(ctx, &event) {
                return;
            }
        }
        let key = event.key();
        match key {
            Key::ArrowDown | Key::Enter => {
                event.prevent_default();
                event.stop_propagation();
                ctx.open_edge.set(OpenEdge::SelectedOrFirst);
                ctx.interacted_outside.set(false);
                // Seed highlight immediately so flow_group sees data-highlighted on first paint
                // and rapid consecutive ArrowDown presses advance cleanly.
                let items = sorted_items(ctx.items);
                if let Some(entry) = items
                    .iter()
                    .find(|i| !i.disabled && i.value == *ctx.value.peek())
                    .or_else(|| items.iter().find(|i| !i.disabled))
                {
                    ctx.highlighted.set(Some(entry.value.clone()));
                } else {
                    let current_val = ctx.value.peek().clone();
                    if !current_val.is_empty() {
                        ctx.highlighted.set(Some(current_val));
                    }
                }
                ctx.set_open.call(true);
            }
            Key::ArrowUp => {
                event.prevent_default();
                event.stop_propagation();
                ctx.open_edge.set(OpenEdge::Last);
                ctx.interacted_outside.set(false);
                ctx.set_open.call(true);
            }
            Key::Character(ref ch) if ch == " " => {
                event.prevent_default();
                event.stop_propagation();
                ctx.open_edge.set(OpenEdge::SelectedOrFirst);
                ctx.interacted_outside.set(false);
                let current_val = ctx.value.peek().clone();
                if !current_val.is_empty() {
                    ctx.highlighted.set(Some(current_val));
                }
                ctx.set_open.call(true);
            }
            Key::Character(ref ch)
                if !event.modifiers().ctrl()
                    && !event.modifiers().meta()
                    && !event.modifiers().alt()
                    && ch.chars().count() == 1 =>
            {
                let search = append_typeahead(ctx, ch);
                let items = sorted_items(ctx.items);
                let current_val = ctx.value.peek().clone();
                let current_idx = items.iter().position(|i| i.value == current_val);
                if let Some(next_idx) = find_typeahead_match(&items, &search, current_idx) {
                    ctx.set_value.call(items[next_idx].value.clone());
                }
            }
            _ => {}
        }
    });

    let mut base = attributes!(button {
        r#type: "button",
        role: "combobox",
        aria_controls: controls,
        aria_expanded: if is_open { "true" } else { "false" },
        aria_required: ctx.required.then_some("true"),
        aria_autocomplete: "none",
        dir: (ctx.dir)().as_str(),
        "data-state": state_str(is_open),
        disabled: is_disabled,
        "data-disabled": is_disabled.then_some("true"),
        "data-placeholder": show_placeholder.then_some("true"),
        "data-slot": "select-trigger",
        "data-stable-hit": "true",
        "data-appearance": appearance.map(ariadyne_primitives::__internal::field_appearance_name),
        "data-motion": (appearance == Some(FieldAppearance::Editorial)).then_some("off"),
        "data-part": "trigger",
        class: "v-select",
        onmounted: mount,
        onpointerdown: handle_pointer_down,
        onkeydown: handle_key_down,
        onclick: handle_click,
    });
    base.extend(radius.map(ControlRadius::style));
    let merged = merge(vec![base, attributes]);

    rsx! {
        button { ..merged,
            {children}
            StateChevron { open: is_open }
        }
    }
}

/// Displays the currently selected option's label or placeholder text inside [`SelectTrigger`].
#[component]
pub fn SelectValue(
    /// Text shown when the select value is empty.
    #[props(default, into)]
    placeholder: Option<String>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    /// Explicit label content to display when a value is selected.
    #[props(default)]
    children: Option<Element>,
) -> Element {
    let ctx = use_context::<SelectContext>();
    let current = ctx.value.read();
    let show_placeholder = current.is_empty();

    let base = attributes!(span {
        "data-slot": "select-value",
        "data-value": "",
        style: "pointer-events:none",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        span { ..merged,
            if show_placeholder {
                {placeholder.unwrap_or_default()}
            } else if let Some(children) = children {
                {children}
            } else {
                {display_value_text(&current, &ctx.labels.read())}
            }
        }
    }
}

/// Floating listbox panel anchored to [`SelectTrigger`] in the browser top layer.
#[component]
pub fn SelectContent(
    /// Placement strategy (`popper` default or `item-aligned`).
    #[props(default)]
    position: SelectPosition,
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
    /// Viewport padding kept clear during collision handling.
    #[props(default = Padding::all(12.0))]
    collision_padding: Padding,
    /// Collision sticking behaviour.
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Hide the popup when its trigger scrolls completely out of view.
    #[props(default)]
    hide_when_detached: bool,
    /// Keep content mounted even while closed.
    #[props(default)]
    force_mount: bool,
    /// Optional key-down handler invoked before internal keyboard navigation.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Optional pointer-move handler invoked before updating pointer interaction mode.
    onpointermove: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<SelectContext>();
    let Some(on_exit_complete) = super::portal::use_overlay_presence(ctx.open, force_mount) else {
        return rsx! {};
    };

    let effective_side_offset = match position {
        SelectPosition::Popper => side_offset,
        SelectPosition::ItemAligned => 0.0,
    };

    rsx! {
        SelectContentInner {
            side,
            side_offset: effective_side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            hide_when_detached,
            force_mount,
            onkeydown,
            onpointermove,
            on_exit_complete,
            attributes,
            {children}
        }
    }
}

#[component]
fn SelectContentInner(
    side: Side,
    side_offset: f64,
    align: Align,
    align_offset: f64,
    avoid_collisions: bool,
    collision_padding: Padding,
    sticky: Sticky,
    hide_when_detached: bool,
    force_mount: bool,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onpointermove: Option<EventHandler<PointerEvent>>,
    on_exit_complete: Callback<()>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<SelectContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();
    let pointer = (ctx.pointer)();
    let trigger_width = *ctx.trigger_width.peek();

    let viewport = use_signal(|| None::<HtmlElement>);
    let can_scroll_up = use_signal(|| false);
    let can_scroll_down = use_signal(|| false);
    use_context_provider(|| ScrollStateContext {
        viewport,
        can_scroll_up,
        can_scroll_down,
    });

    let mut wrapper_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);

    let options = crate::motion::use_position_options(PositionOptions {
        side,
        align,
        side_offset,
        align_offset,
        avoid_collisions,
        collision_padding,
        sticky,
        rtl: (ctx.dir)() == Direction::Rtl,
        ..PositionOptions::default()
    });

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

    use_overlay_position(
        ctx.trigger_el.into(),
        wrapper_el.into(),
        content_el.into(),
        options,
        "select",
        true,
        hide_when_detached,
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
        #[cfg(target_arch = "wasm32")]
        if BROWSER
            && let Some(content) = el.as_ref()
            && let Some(trigger) = ctx.trigger_el.peek().as_ref()
        {
            sync_select_anchor_width(trigger, content, &mut ctx.trigger_width);
        }
        content_el.set(el);
    });

    // Keep --select-anchor-width synced with trigger resizes while content is mounted without
    // writing to reactive Signals.
    let mut trigger_width_guard = use_hook(|| CopyValue::new(None::<TriggerWidthGuard>));
    use_effect(move || {
        trigger_width_guard.set(None);
        let Some(_trigger) = (ctx.trigger_el)() else {
            return;
        };
        let Some(_content) = content_el() else {
            return;
        };
        #[cfg(target_arch = "wasm32")]
        if BROWSER {
            let mut width_store = ctx.trigger_width;
            sync_select_anchor_width(&_trigger, &_content, &mut width_store);
            let trigger_obs = _trigger.clone();
            let content_obs = _content.clone();
            if let Some(observer) = dom::Resizes::new(move |_| {
                sync_select_anchor_width(&trigger_obs, &content_obs, &mut width_store);
            }) {
                observer.observe(&_trigger);
                trigger_width_guard.set(Some(TriggerWidthGuard(observer)));
            }
        }
    });

    // Observe viewport scrolling and resize to toggle ScrollUp/ScrollDown buttons.
    let mut scroll_guard = use_hook(|| CopyValue::new(None::<ScrollObserverHolder>));
    use_effect(move || {
        scroll_guard.set(None);
        let Some(_vp) = viewport() else {
            return;
        };
        #[cfg(target_arch = "wasm32")]
        if BROWSER {
            update_scroll_edges(Some(&_vp), can_scroll_up, can_scroll_down);
            let vp_scroll = _vp.clone();
            let scroll_listener = dom::listen(&_vp, "scroll", move |_: web_sys::Event| {
                update_scroll_edges(Some(&vp_scroll), can_scroll_up, can_scroll_down);
            });
            let vp_resize = _vp.clone();
            let resize_obs = dom::Resizes::new(move |_| {
                update_scroll_edges(Some(&vp_resize), can_scroll_up, can_scroll_down);
                // Mounting scroll arrows can shrink the viewport after keyboard focus moves.
                if let Ok(Some(item)) =
                    vp_resize.query_selector(r#"[data-slot="select-item"]:focus"#)
                    && let Some(item) = item.dyn_ref::<HtmlElement>()
                {
                    super::menu_shared::reveal_item(item, &vp_resize);
                }
            });
            if let Some(ref obs) = resize_obs {
                obs.observe(&_vp);
            }
            scroll_guard.set(Some(ScrollObserverHolder(
                ScrollButtonGuard {
                    _listener: Some(scroll_listener),
                },
                resize_obs,
            )));
        }
    });

    // Shield background pointer events while the modal listbox is open, matching Radix Select.
    use_modal_pointer_shield(ctx.open.into(), true, content_el.into());
    use_closing_wrapper_passthrough(ctx.open.into(), wrapper_el.into());

    // Highlight and focus the selected enabled item (or first/last edge) once all mounted
    // SelectItems have registered into ctx.items (bottom-up mount effects finish in the same turn).
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    let mut auto_focus_timer = use_hook(|| CopyValue::new(None::<AutoFocusTimerHolder>));
    // Mounted items register one at a time. Sort and publish the final list once per batch.
    #[cfg(target_arch = "wasm32")]
    let options_queued = use_hook(|| CopyValue::new(false));
    #[cfg(target_arch = "wasm32")]
    let mut order_observer = use_hook(|| CopyValue::new(None::<dom::Mutations>));
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        order_observer.set(None);
        if !ctx.has_name {
            return;
        }
        let Some(content) = content_el() else {
            return;
        };
        if let Some(observer) = dom::Mutations::new(move |records| {
            if select_items_moved(&records) {
                queue_options_sync(ctx, options_queued);
            }
        }) {
            observer.descendant_lists(&content);
            order_observer.set(Some(observer));
        }
    });
    use_effect(move || {
        if !ctx.has_name || ctx.items.read().is_empty() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if dom::window().is_some() {
            queue_options_sync(ctx, options_queued);
            return;
        }
        sync_options_from_items(mounted_items(&ctx.items.read()), ctx.options);
    });
    // Highlight and focus the selected enabled item (or first/last edge) once mounted items exist.
    use_effect(move || {
        let open = (ctx.open)();
        if !open {
            auto_focus_timer.set(None);
            auto_focused.set(false);
            clear_typeahead(ctx);
            if ctx.highlighted.peek().is_some() {
                ctx.highlighted.set(None);
            }
        } else {
            #[cfg(target_arch = "wasm32")]
            if !*auto_focused.peek() && BROWSER {
                auto_focus_timer.set(None);
                let mut auto_focus_timer_cb = auto_focus_timer;
                let t = timer::after(0.0, move || {
                    let _ = auto_focus_timer_cb.try_write().map(|mut slot| *slot = None);
                    focus_initial_select_item(ctx, content_el, auto_focused);
                });
                auto_focus_timer.set(Some(AutoFocusTimerHolder(t)));
            }
        }
    });

    // Return focus to the trigger when closing unless an outside pointer click moved focus.
    let mut was_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let prev = was_open.replace(open);
        if prev && !open && BROWSER {
            return_focus_if_allowed(ctx);
        }
    });
    use_drop(move || {
        if *was_open.peek() && BROWSER {
            return_focus_if_allowed(ctx);
        }
    });

    let on_escape = use_callback(move |()| {
        ctx.handled_pointer_down.set(false);
        ctx.interacted_outside.set(false);
        ctx.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        ctx.handled_pointer_down.set(false);
        ctx.interacted_outside.set(true);
        ctx.set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        content_el.into(),
        Some(ctx.trigger_el.into()),
        OverlayLayerConfig {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if *ctx.disabled.peek() {
            return;
        }
        if let Some(handler) = onkeydown {
            handler.call(event.clone());
        }
        if super::event_helpers::is_key_default_prevented(&event) {
            return;
        }
        if is_keyboard_interaction_key(&event) {
            ctx.pointer.set(false);
        }
        if matches!(event.key(), Key::Tab) {
            ctx.interacted_outside.set(true);
            ctx.set_open.call(false);
            return;
        }
        let _ = handle_open_key(ctx, &event);
    });

    let handle_pointer_move = use_callback(move |event: PointerEvent| {
        if *ctx.disabled.peek() {
            return;
        }
        if let Some(handler) = onpointermove {
            handler.call(event.clone());
        }
        if super::event_helpers::is_pointer_default_prevented(&event) {
            return;
        }
        if event.pointer_type() == "mouse" && !*ctx.pointer.peek() {
            ctx.pointer.set(true);
        }
    });

    let mount_viewport = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        let mut vp = viewport;
        vp.set(el);
    });

    let mut vp_attrs = attributes!(div {
        "data-radix-select-viewport": "",
        onmounted: mount_viewport,
    });
    vp_attrs.push(style("overflow", "hidden auto"));
    vp_attrs.push(style("position", "relative"));
    vp_attrs.push(style("flex", "1 1 0%"));

    let mut base = attributes!(div {
        class: "v-listbox v-menu",
        id: (ctx.content_id)(),
        role: "listbox",
        tabindex: "-1",
        dir: (ctx.dir)().as_str(),
        "data-slot": "select-content",
        "data-part": "content",
        "data-state": state_str(is_open),
        "data-side": side.as_str(),
        "data-align": align.as_str(),
        "data-pointer-interaction": pointer.then_some(""),
        onmounted: on_content_mount,
        onkeydown: handle_key_down,
        onpointermove: handle_pointer_move,
        oncontextmenu: move |e: MouseEvent| e.prevent_default(),
    });
    base.push(style("box-sizing", "border-box"));
    base.push(style("display", "flex"));
    base.push(style("flex-direction", "column"));
    base.push(style("outline", "none"));
    base.push(style(
        "pointer-events",
        if is_open { "auto" } else { "none" },
    ));
    base.push(style("--select-anchor-width", format!("{trigger_width}px")));
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            "data-radix-popper-content-wrapper": "",
            dir: (ctx.dir)().as_str(),
            popover: "manual",
            onmounted: on_wrapper_mount,
            div { ..merged,
                SelectScrollUpButton {}
                ScrollAreaList {
                    max_height: "min(320px, calc(var(--radix-select-content-available-height, 60dvh) - 24px))".to_string(),
                    dir: (ctx.dir)(),
                    viewport_attributes: vp_attrs,
                    {children}
                }
                SelectScrollDownButton {}
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct ScrollObserverHolder(
    #[expect(dead_code, reason = "keeps scroll listener alive")] ScrollButtonGuard,
    #[expect(dead_code, reason = "keeps ResizeObserver alive")] Option<dom::Resizes>,
);

#[cfg(not(target_arch = "wasm32"))]
struct ScrollObserverHolder;

/// One selectable option inside [`SelectContent`].
#[component]
pub fn SelectItem(
    /// Value written to [`Select`] when chosen.
    #[props(into)]
    value: String,
    /// Prevents selection and skips this row during keyboard navigation.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Label text used for typeahead search and updating an empty [`SelectValue`].
    #[props(default, into)]
    text_value: Option<String>,
    /// Menu row decoration mode (`Auto` renders a glyph only; `None` hides it).
    #[props(default)]
    adornment: Option<ItemAdornmentValue>,
    /// Stable identity override for [`ItemAdornment`].
    #[props(default, into)]
    adornment_id: Option<String>,
    /// Render an explicit checkmark indicator on the selected item.
    #[props(default)]
    show_indicator: bool,
    /// Supporting text kept outside the selected label.
    #[props(default, into)]
    description: Option<String>,
    /// Optional pointer-move handler chained before highlight updates.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional pointer-up handler chained before selection commit.
    onpointerup: Option<EventHandler<PointerEvent>>,
    /// Optional click handler chained before selection commit.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut ctx = use_context::<SelectContext>();
    let morph_mount = use_morph(MorphCategory::Nav);

    let id = crate::id::use_instance_uid();
    let (text_id, desc_id) = use_hook(|| {
        (
            format!("cojeev-select-item-text-{id}"),
            format!("cojeev-select-item-desc-{id}"),
        )
    });

    let is_disabled = (ctx.disabled)() || disabled();
    let item_value_sig = use_signal(|| value.clone());
    use_effect(use_reactive(&value, move |next| {
        ariadyne_foundation::hooks::set_if_changed(item_value_sig, next);
    }));
    let is_selected = use_memo(move || (ctx.value)() == *item_value_sig.read());
    let is_highlighted =
        use_memo(move || (ctx.highlighted)().as_deref() == Some(item_value_sig.read().as_str()));
    let is_selected = is_selected();
    let is_highlighted = is_highlighted();
    let has_description = description.is_some();

    let mut item_el = use_signal(|| None::<HtmlElement>);
    let mut text_el = use_signal(|| None::<HtmlElement>);
    let mut suppress_click = use_hook(|| CopyValue::new(false));

    use_effect(use_reactive(&text_value, move |explicit_label| {
        let item_value_for_reg = item_value_sig();
        let disabled_now = disabled();
        let el = item_el();
        if BROWSER && el.is_none() {
            return;
        }
        let label = explicit_label
            .filter(|s| !s.trim().is_empty())
            .or_else(|| {
                if BROWSER {
                    text_el()
                        .and_then(|el| el.text_content())
                        .map(|t| t.trim().to_string())
                        .filter(|s| !s.is_empty())
                } else {
                    None
                }
            })
            .unwrap_or_else(|| item_value_for_reg.clone());

        let entry = ItemEntry {
            value: item_value_for_reg,
            label,
            disabled: disabled_now,
            el,
        };
        let items = ctx.items.peek();
        if let Some(previous) = items.get(&id) {
            if previous == &entry {
                return;
            }
            // Keep keyboard navigation anchored to the focused row when its value changes.
            #[cfg(target_arch = "wasm32")]
            if previous.value != entry.value
                && ctx.highlighted.peek().as_ref() == Some(&previous.value)
                && entry.el.as_ref().is_some_and(|el| el.is(":focus"))
            {
                ctx.highlighted.set(Some(entry.value.clone()));
            }
        }
        drop(items);
        ctx.items.write().insert(id, entry);
    }));

    use_drop(move || {
        let _ = ctx.items.try_write().map(|mut list| list.remove(&id));
    });

    let mount_item = use_callback(move |event: MountedEvent| {
        morph_mount.call(event.clone());
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        item_el.set(el);
    });
    let mount_text = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        text_el.set(el);
    });

    let value_for_move = value.clone();
    let handle_pointer_move = use_callback(move |event: PointerEvent| {
        if *ctx.disabled.peek() || *disabled.peek() {
            return;
        }
        if let Some(handler) = onpointermove {
            handler.call(event.clone());
        }
        if super::event_helpers::is_pointer_default_prevented(&event) {
            return;
        }
        if event.pointer_type() != "mouse" {
            return;
        }
        if !*ctx.pointer.peek() {
            ctx.pointer.set(true);
        }
        if ctx.highlighted.peek().as_deref() != Some(value_for_move.as_str()) {
            ctx.highlighted.set(Some(value_for_move.clone()));
            if BROWSER && let Some(el) = item_el.peek().as_ref() {
                focus_no_scroll(el);
            }
        }
    });

    let value_for_leave = value.clone();
    let handle_pointer_leave = use_callback(move |event: PointerEvent| {
        if event.pointer_type() != "mouse" {
            return;
        }
        if ctx.highlighted.peek().as_deref() == Some(value_for_leave.as_str()) {
            ctx.highlighted.set(None);
        }
    });

    let value_for_up = value.clone();
    let handle_pointer_up = use_callback(move |event: PointerEvent| {
        if *ctx.disabled.peek() || *disabled.peek() {
            return;
        }
        if let Some(handler) = onpointerup {
            handler.call(event.clone());
        }
        let vetoed = super::event_helpers::is_pointer_default_prevented(&event);
        let mouse = event.pointer_type() == "mouse";
        suppress_click.set(vetoed || mouse);
        if mouse && !vetoed {
            select_value_and_close(ctx, value_for_up.clone());
        }
    });

    let value_for_click = value.clone();
    let handle_click = use_callback(move |event: MouseEvent| {
        if *ctx.disabled.peek() || *disabled.peek() {
            return;
        }
        if let Some(handler) = onclick {
            handler.call(event.clone());
        }
        if suppress_click.replace(false) || super::event_helpers::is_mouse_default_prevented(&event)
        {
            return;
        }
        select_value_and_close(ctx, value_for_click.clone());
    });

    let identity = adornment_id
        .or_else(|| text_value.clone())
        .unwrap_or_else(|| value.clone());
    let adornment_value = menu_adornment(adornment.unwrap_or_default());

    let base = attributes!(div {
        role: "option",
        class: "v-menu__item",
        "data-slot": "select-item",
        "data-part": "item",
        "data-radix-collection-item": "",
        "data-state": if is_selected { "checked" } else { "unchecked" },
        "data-highlighted": is_highlighted.then_some("true"),
        "data-disabled": is_disabled.then_some("true"),
        aria_labelledby: text_id.clone(),
        aria_describedby: has_description.then_some(desc_id.clone()),
        aria_selected: if is_selected && is_highlighted { "true" } else { "false" },
        aria_disabled: is_disabled.then_some("true"),
        tabindex: (!is_disabled).then_some("-1"),
        onmounted: mount_item,
        onpointermove: handle_pointer_move,
        onpointerleave: handle_pointer_leave,
        onpointerup: handle_pointer_up,
        onclick: handle_click,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            ItemAdornment {
                identity,
                value: adornment_value,
            }
            if let Some(desc) = description {
                span { class: "v-select__rich",
                    span { id: text_id, onmounted: mount_text, {children} }
                    span { id: desc_id, class: "v-select__description", "{desc}" }
                }
            } else {
                span { id: text_id, onmounted: mount_text, {children} }
            }
            if show_indicator && is_selected {
                span {
                    class: "v-select__indicator",
                    "aria-hidden": "true",
                    AnimatedIcon { icon: icons::CHECK, preset: IconMotion::Validation }
                }
            }
        }
    }
}

/// Groups related [`SelectItem`] options with an accessible label reference.
#[component]
pub fn SelectGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let label_id_str = crate::id::use_instance_id("cojeev-select-group");
    let label_id = use_memo(move || label_id_str.clone());
    let label_ids = use_signal(Vec::<(usize, String)>::new);
    use_context_provider(|| GroupContext {
        label_id,
        label_ids,
    });
    let labelledby = use_memo(move || label_ids.read().last().map(|(_, id)| id.clone()));

    let base = attributes!(div {
        role: "group",
        aria_labelledby: labelledby(),
        "data-slot": "select-group",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Heading label for a [`SelectGroup`].
#[component]
pub fn SelectLabel(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let group = try_use_context::<GroupContext>();
    let label_uid = crate::id::use_instance_uid();
    let supplied_id = attributes.iter().rev().find_map(|attr| {
        if attr.name == "id" {
            match &attr.value {
                dioxus::core::AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    });
    let resolved_id = supplied_id.or_else(|| group.map(|g| (g.label_id)()));
    let effect_id = resolved_id.clone();
    use_effect(use_reactive((&effect_id,), move |(next,)| {
        let (Some(mut group), Some(next)) = (group, next) else {
            return;
        };
        let already_current = group
            .label_ids
            .peek()
            .iter()
            .any(|(uid, id)| *uid == label_uid && *id == next);
        if !already_current {
            let mut ids = group.label_ids.write();
            if let Some((_, id)) = ids.iter_mut().find(|(uid, _)| *uid == label_uid) {
                *id = next;
            } else {
                ids.push((label_uid, next));
            }
        }
    }));
    use_drop(move || {
        if let Some(mut group) = group {
            let _ = group
                .label_ids
                .try_write()
                .map(|mut ids| ids.retain(|(uid, _)| *uid != label_uid));
        }
    });

    let base = attributes!(div {
        id: resolved_id,
        class: "v-menu__group",
        "data-slot": "select-label",
        "data-part": "group",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged, {children} }
    }
}

/// Visual divider between option groups inside [`SelectContent`].
#[component]
pub fn SelectSeparator(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: "v-menu__sep",
        "data-slot": "select-separator",
        "data-part": "separator",
        "aria-hidden": "true",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged }
    }
}

/// Auto-scrolling upward indicator shown at the top of a scrollable [`SelectContent`].
#[component]
pub fn SelectScrollUpButton(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    #[props(default)] children: Option<Element>,
) -> Element {
    let scroll = try_use_context::<ScrollStateContext>();
    let visible = scroll.is_some_and(|s| (s.can_scroll_up)());
    let mut auto_guard = use_hook(|| CopyValue::new(None::<ScrollTimerHolder>));
    let handle_pointer_enter = use_callback(move |_: PointerEvent| {
        auto_guard.set(None);
        #[cfg(target_arch = "wasm32")]
        if let Some(scroll) = scroll
            && let Some(vp) = scroll.viewport.peek().clone()
        {
            auto_guard.set(Some(ScrollTimerHolder(start_auto_scroll(
                vp,
                -SCROLL_STEP_PX,
            ))));
        }
    });
    let handle_pointer_leave = use_callback(move |_: PointerEvent| {
        auto_guard.set(None);
    });

    if !visible {
        auto_guard.set(None);
        return rsx! {};
    }

    let base = attributes!(div {
        "aria-hidden": "true",
        "data-slot": "select-scroll-up",
        onpointerenter: handle_pointer_enter,
        onpointerleave: handle_pointer_leave,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            if let Some(children) = children {
                {children}
            } else {
                Icon { icon: icons::CHEVRON_UP, size: IconSize::Sm }
            }
        }
    }
}

/// Auto-scrolling downward indicator shown at the bottom of a scrollable [`SelectContent`].
#[component]
pub fn SelectScrollDownButton(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    #[props(default)] children: Option<Element>,
) -> Element {
    let scroll = try_use_context::<ScrollStateContext>();
    let visible = scroll.is_some_and(|s| (s.can_scroll_down)());
    let mut auto_guard = use_hook(|| CopyValue::new(None::<ScrollTimerHolder>));
    let handle_pointer_enter = use_callback(move |_: PointerEvent| {
        auto_guard.set(None);
        #[cfg(target_arch = "wasm32")]
        if let Some(scroll) = scroll
            && let Some(vp) = scroll.viewport.peek().clone()
        {
            auto_guard.set(Some(ScrollTimerHolder(start_auto_scroll(
                vp,
                SCROLL_STEP_PX,
            ))));
        }
    });
    let handle_pointer_leave = use_callback(move |_: PointerEvent| {
        auto_guard.set(None);
    });

    if !visible {
        auto_guard.set(None);
        return rsx! {};
    }

    let base = attributes!(div {
        "aria-hidden": "true",
        "data-slot": "select-scroll-down",
        onpointerenter: handle_pointer_enter,
        onpointerleave: handle_pointer_leave,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            if let Some(children) = children {
                {children}
            } else {
                Icon { icon: icons::CHEVRON_DOWN, size: IconSize::Sm }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn start_auto_scroll(vp: HtmlElement, delta_y: f64) -> AutoScrollGuard {
    let slot: Rc<RefCell<Option<timer::Timer>>> = Rc::default();
    fn tick(vp: HtmlElement, delta_y: f64, slot: Rc<RefCell<Option<timer::Timer>>>) {
        vp.set_scroll_top(vp.scroll_top() + delta_y as i32);
        let slot_next = slot.clone();
        *slot.borrow_mut() = Some(timer::after(SCROLL_INTERVAL_MS, move || {
            tick(vp, delta_y, slot_next);
        }));
    }
    tick(vp, delta_y, slot.clone());
    AutoScrollGuard { timer: slot }
}

#[cfg(target_arch = "wasm32")]
struct ScrollTimerHolder(
    #[expect(dead_code, reason = "keeps auto-scroll timer alive")] AutoScrollGuard,
);

#[cfg(not(target_arch = "wasm32"))]
struct ScrollTimerHolder;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn controlled_empty_uses_placeholder_and_inherits_direction_unless_overridden() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                crate::ui::DirectionProvider { dir: Direction::Rtl,
                    Select { value: Controlled::Value(None::<String>), default_value: "daily",
                        SelectTrigger { SelectValue { placeholder: "Choose a day" } }
                    }
                    Select { dir: Direction::Ltr, default_value: "daily",
                        SelectTrigger { SelectValue {} }
                    }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let mut triggers = html.split("<button").skip(1);
        let inherited = triggers.next().unwrap();
        assert!(
            inherited.contains(r#"dir="rtl""#) && inherited.contains("Choose a day"),
            "{html}"
        );
        let local = triggers.next().unwrap();
        assert!(
            local.contains(r#"dir="ltr""#) && local.contains("daily"),
            "{html}"
        );
    }
    use crate::ui::ItemAdornmentConfig;

    #[test]
    fn menu_adornment_simplifies_to_one_layer() {
        match menu_adornment(ItemAdornmentValue::Auto) {
            ItemAdornmentValue::Config(cfg) => {
                assert_eq!(cfg.show_background, Some(false));
                assert_eq!(cfg.show_icon, None);
            }
            other => panic!("expected Config, got {other:?}"),
        }

        match menu_adornment(ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_background: Some(true),
            icon: Some(icons::SAVE),
            ..Default::default()
        })) {
            ItemAdornmentValue::Config(cfg) => {
                assert_eq!(cfg.show_background, Some(true));
                assert_eq!(cfg.show_icon, Some(false));
            }
            other => panic!("expected Config, got {other:?}"),
        }

        match menu_adornment(ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_icon: Some(false),
            ..Default::default()
        })) {
            ItemAdornmentValue::Config(cfg) => {
                assert_eq!(cfg.show_icon, Some(false));
            }
            other => panic!("expected Config, got {other:?}"),
        }

        assert!(matches!(
            menu_adornment(ItemAdornmentValue::None),
            ItemAdornmentValue::None
        ));
    }

    #[test]
    fn display_value_resolves_registered_label_or_falls_back() {
        let labels = HashMap::from([
            ("daily".into(), "Daily".into()),
            ("weekly".into(), "Weekly".into()),
            ("empty".into(), "".into()),
        ]);
        assert_eq!(display_value_text("daily", &labels), "Daily");
        assert_eq!(display_value_text("empty", &labels), "empty");
        assert_eq!(display_value_text("missing", &labels), "missing");
    }

    #[test]
    fn repeated_values_use_the_last_mounted_entry() {
        let entry = |value: &str, label: &str, disabled| ItemEntry {
            value: value.into(),
            label: label.into(),
            disabled,
            el: None,
        };
        let items = BTreeMap::from([
            (1, entry("a", "First", false)),
            (2, entry("b", "Second", true)),
            (3, entry("a", "Duplicate", false)),
        ]);
        let options = option_metadata(mounted_items(&items));
        assert_eq!(
            options,
            vec![
                OptionMeta {
                    value: "b".into(),
                    label: "Second".into(),
                    disabled: true
                },
                OptionMeta {
                    value: "a".into(),
                    label: "Duplicate".into(),
                    disabled: false
                },
            ]
        );
    }

    #[test]
    fn scroll_edges_detect_top_and_bottom() {
        assert_eq!(can_scroll_edges(0.0, 200.0, 200.0), (false, false));
        assert_eq!(can_scroll_edges(0.0, 200.0, 400.0), (false, true));
        assert_eq!(can_scroll_edges(50.0, 200.0, 400.0), (true, true));
        assert_eq!(can_scroll_edges(200.0, 200.0, 400.0), (true, false));
    }

    #[test]
    fn next_and_edge_enabled_skip_disabled_items() {
        let flags = [true, false, true, false, false, true];
        assert_eq!(find_edge_enabled(&flags, false), Some(1));
        assert_eq!(find_edge_enabled(&flags, true), Some(5 - 1));
        assert_eq!(find_next_enabled(&flags, None, 1, false), Some(1));
        assert_eq!(find_next_enabled(&flags, None, -1, false), Some(4));
        assert_eq!(find_next_enabled(&flags, Some(1), 1, false), Some(3));
        assert_eq!(find_next_enabled(&flags, Some(3), 1, false), Some(4));
        assert_eq!(find_next_enabled(&flags, Some(4), 1, false), None);
        assert_eq!(find_next_enabled(&flags, Some(4), 1, true), Some(1));
        assert_eq!(find_next_enabled(&flags, Some(1), -1, false), None);
        assert_eq!(find_next_enabled(&flags, Some(1), -1, true), Some(4));
        assert_eq!(find_edge_enabled(&[true, true], false), None);
    }

    #[test]
    fn typeahead_matches_prefix_cycles_and_skips_disabled() {
        let items = [
            ("Alpha", false),
            ("Apricot", true),
            ("Avocado", false),
            ("Banana", false),
            ("Blueberry", false),
            (" Éclair ", false),
        ]
        .map(|(label, disabled)| ItemEntry {
            value: String::new(),
            label: label.to_string(),
            disabled,
            el: None,
        });
        assert_eq!(find_typeahead_match(&items, "é", Some(5)), Some(5));
        assert_eq!(find_typeahead_match(&items, "a", Some(1)), Some(0));
        assert_eq!(find_typeahead_match(&items, "b", Some(4)), Some(3));
        assert_eq!(find_typeahead_match(&items, "b", None), Some(3));
        assert_eq!(find_typeahead_match(&items, "b", Some(3)), Some(4));
        assert_eq!(find_typeahead_match(&items, "bb", Some(3)), Some(4));
        assert_eq!(find_typeahead_match(&items, "ap", None), None);
        assert_eq!(find_typeahead_match(&items, "a", Some(0)), Some(2));
        assert_eq!(find_typeahead_match(&items, "av", Some(0)), Some(2));
        assert_eq!(find_typeahead_match(&items, "   ", None), None);
    }

    #[test]
    fn trigger_gesture_mouse_open_swallowed_click_escape_then_touch_opens_once() {
        let mut state = TriggerGestureState::default();
        let mut open = false;

        // Mouse pointerdown opens while setting the suppression flag; modal body swallows click.
        assert_eq!(
            state.on_pointer_down("mouse", true, false, false, open),
            Some(true)
        );
        open = true;
        assert!(open);
        assert!(state.handled_pointer_down);

        // Escape clears the suppression flag.
        state.clear();
        open = false;
        assert!(!state.handled_pointer_down);

        // First touch tap: non-mouse pointerdown clears, then click opens on the first try.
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
        state.clear();
        open = false;

        // Programmatic `.click()` after Escape is not consumed.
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

        // Trailing click in the same event turn is consumed and must not reopen.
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
        // A second click toggles closed as usual (not stuck).
        assert_eq!(state.on_click(false, open), Some(false));
        open = false;
        assert!(!open);
        assert!(!state.handled_pointer_down);
    }

    #[test]
    fn keyboard_interaction_key_ignores_bare_modifiers_and_shortcuts() {
        assert!(is_keyboard_interaction_key_parts(&Key::ArrowDown, false));
        assert!(is_keyboard_interaction_key_parts(&Key::Enter, false));
        assert!(is_keyboard_interaction_key_parts(&Key::Tab, false));
        assert!(is_keyboard_interaction_key_parts(
            &Key::Character("p".into()),
            false
        ));
        assert!(!is_keyboard_interaction_key_parts(&Key::Shift, false));
        assert!(!is_keyboard_interaction_key_parts(&Key::Control, false));
        assert!(!is_keyboard_interaction_key_parts(&Key::Meta, false));
        assert!(!is_keyboard_interaction_key_parts(&Key::Alt, false));
        assert!(!is_keyboard_interaction_key_parts(&Key::PrintScreen, false));
        assert!(!is_keyboard_interaction_key_parts(
            &Key::Character("s".into()),
            true
        ));
    }

    #[test]
    fn controlled_parent_declining_selection_keeps_value_and_open() {
        #[component]
        fn Capture(out: CopyValue<Option<SelectContext>>) -> Element {
            let ctx = use_context::<SelectContext>();
            let mut out = out;
            use_hook(|| out.set(Some(ctx)));
            rsx! {}
        }
        let mut dom = VirtualDom::new(|| {
            let mut value_requests = use_signal(Vec::<Option<String>>::new);
            let mut open_requests = use_signal(Vec::<bool>::new);
            let out = use_hook(|| CopyValue::new(None::<SelectContext>));
            use_context_provider(|| (out, value_requests, open_requests));
            let on_value_change =
                use_callback(move |next: Option<String>| value_requests.write().push(next));
            let on_open_change = use_callback(move |next: bool| open_requests.write().push(next));
            rsx! {
                Select {
                    value: Some("daily".to_string()),
                    default_value: "weekly",
                    open: true,
                    on_value_change,
                    on_open_change,
                    Capture { out }
                }
            }
        });
        dom.rebuild_in_place();
        type Captured = (
            CopyValue<Option<SelectContext>>,
            Signal<Vec<Option<String>>>,
            Signal<Vec<bool>>,
        );
        let (out, value_requests, open_requests) =
            dom.in_scope(ScopeId::APP, consume_context::<Captured>);
        dom.in_runtime(|| {
            let ctx = (*out.peek()).unwrap();
            assert_eq!((ctx.value)(), "daily");
            assert!((ctx.open)());
            select_value_and_close(ctx, "weekly".to_string());
            assert_eq!((ctx.value)(), "daily");
            assert!((ctx.open)());
            assert_eq!(&*value_requests.peek(), &[Some("weekly".to_string())]);
            assert_eq!(&*open_requests.peek(), &[false]);
        });
    }
}
