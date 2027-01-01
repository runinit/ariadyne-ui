//! Shared overlay stack, focus trap/return, ref-counted scroll lock, and top-layer helpers.
//!
//! All open overlays (dialogs, alert dialogs, popovers, selects, menus, submenus, comboboxes,
//! navigation panels) push onto a single LIFO stack so `Escape` closes strictly the topmost layer,
//! `Tab` stays trapped inside the topmost modal layer, and outside pointer-down dismisses only the
//! topmost dismissible layer.

use super::dom::{self, ElementExt, Listener};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Document, EventTarget, HtmlElement, Node};

static NEXT_OVERLAY_ID: AtomicUsize = AtomicUsize::new(1);

/// Configuration for registering an overlay on the shared LIFO stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OverlayLayerConfig {
    /// When `true`, traps `Tab` / `Shift+Tab` inside this layer when it is the topmost modal.
    pub modal: bool,
    /// When `true`, pressing `Escape` dismisses this layer when it is on top of the stack.
    pub close_on_escape: bool,
    /// When `true`, pressing a pointer outside this layer dismisses it when it is on top.
    pub close_on_outside_pointer: bool,
    /// When `true`, pointer-downs inside `[data-slot="toast-viewport"]` do not dismiss a
    /// non-modal layer.
    pub ignore_toast_viewport: bool,
}

impl Default for OverlayLayerConfig {
    fn default() -> Self {
        Self {
            modal: false,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        }
    }
}

/// Pure routing metadata for one entry in [`OverlayStackState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct OverlayEntryMeta {
    pub id: usize,
    pub modal: bool,
    pub close_on_escape: bool,
    pub close_on_outside_pointer: bool,
}

/// Pure LIFO overlay stack routing logic, tested natively without a browser.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct OverlayStackState {
    entries: Vec<OverlayEntryMeta>,
}

impl OverlayStackState {
    pub fn push(&mut self, entry: OverlayEntryMeta) {
        self.entries.retain(|existing| existing.id != entry.id);
        self.entries.push(entry);
    }

    pub fn remove(&mut self, id: usize) {
        self.entries.retain(|existing| existing.id != id);
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns the topmost entry's id if it opts in to closing on `Escape`.
    pub fn escape_target(&self) -> Option<usize> {
        let top = self.entries.last()?;
        top.close_on_escape.then_some(top.id)
    }

    /// Returns the topmost modal entry's id for `Tab` trapping.
    pub fn tab_trap_target(&self) -> Option<usize> {
        self.entries.iter().rev().find(|e| e.modal).map(|e| e.id)
    }

    /// Returns the topmost entry's id if it opts in to closing on outside pointer-down.
    pub fn outside_pointer_target(&self) -> Option<usize> {
        let top = self.entries.last()?;
        top.close_on_outside_pointer.then_some(top.id)
    }

    /// Returns the topmost entry's id regardless of flags.
    pub fn top_id(&self) -> Option<usize> {
        self.entries.last().map(|e| e.id)
    }
}

/// Calls `showPopover()` or `hidePopover()` only when the element supports it, degrading gracefully
/// in older environments or when already in the target state.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn call_popover_method(el: &HtmlElement, method: &str) {
    let Ok(prop) = js_sys::Reflect::get(el, &JsValue::from_str(method)) else {
        return;
    };
    let Ok(func) = prop.dyn_into::<js_sys::Function>() else {
        return;
    };
    let _ = func.call0(el);
}

/// Presents `el` in the browser top layer (`popover="manual"`) until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct TopLayerGuard {
    el: HtmlElement,
}

impl Drop for TopLayerGuard {
    fn drop(&mut self) {
        call_popover_method(&self.el, "hidePopover");
    }
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount_top_layer(el: HtmlElement) -> TopLayerGuard {
    call_popover_method(&el, "showPopover");
    TopLayerGuard { el }
}

/// Ref-counted body scroll lock guard. Restores `document.body.style.overflow` when the last
/// active lock is released.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct ScrollLockGuard(());

struct ScrollLockState {
    count: usize,
    previous_overflow: String,
    previous_position: String,
}

thread_local! {
    static SCROLL_LOCK: RefCell<ScrollLockState> = const {
        RefCell::new(ScrollLockState {
            count: 0,
            previous_overflow: String::new(),
            previous_position: String::new(),
        })
    };
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn acquire_scroll_lock() -> ScrollLockGuard {
    SCROLL_LOCK.with(|state| {
        let mut state = state.borrow_mut();
        if state.count == 0
            && let Some(body) = dom::document().and_then(|d| d.body())
        {
            let style = body.style();
            state.previous_overflow = style.get_property_value("overflow").unwrap_or_default();
            state.previous_position = style.get_property_value("position").unwrap_or_default();
            let _ = style.set_property("overflow", "hidden");
            let _ = style.set_property("position", "relative");
        }
        state.count += 1;
    });
    ScrollLockGuard(())
}

impl Drop for ScrollLockGuard {
    fn drop(&mut self) {
        let _ = SCROLL_LOCK.try_with(|state| {
            let mut state = state.borrow_mut();
            state.count = state.count.saturating_sub(1);
            if state.count == 0
                && let Some(body) = dom::document().and_then(|d| d.body())
            {
                let style = body.style();
                let prev_overflow = std::mem::take(&mut state.previous_overflow);
                if prev_overflow.is_empty() {
                    let _ = style.remove_property("overflow");
                } else {
                    let _ = style.set_property("overflow", &prev_overflow);
                }
                let prev_position = std::mem::take(&mut state.previous_position);
                if prev_position.is_empty() {
                    let _ = style.remove_property("position");
                } else {
                    let _ = style.set_property("position", &prev_position);
                }
            }
        });
    }
}

/// Ref-counted guard setting `document.body.style.pointerEvents = "none"` while any modal overlay
/// is open, restoring the original inline value only after the last guard drops.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct BodyPointerEventsGuard(());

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

#[doc(hidden)]
#[allow(missing_docs)]
pub fn acquire_body_pointer_events_none() -> BodyPointerEventsGuard {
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

/// Pure check whether any modal layer other than `self_id` is present.
fn has_other_modal_layer(
    layers: impl IntoIterator<Item = (usize, bool)>,
    self_id: Option<usize>,
) -> bool {
    layers
        .into_iter()
        .any(|(id, modal)| modal && Some(id) != self_id)
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn runtime_has_other_modal_layer(self_content: Option<&HtmlElement>) -> bool {
    OVERLAY_RUNTIME
        .try_with(|rt| {
            let rt = rt.borrow();
            let self_id = self_content.and_then(|content| {
                rt.layers
                    .iter()
                    .find(|layer| layer.content == *content)
                    .map(|layer| layer.id)
            });
            has_other_modal_layer(
                rt.layers.iter().map(|layer| (layer.id, layer.config.modal)),
                self_id,
            )
        })
        .unwrap_or(false)
}

struct ModalPointerShieldState {
    count: usize,
    shield: Option<HtmlElement>,
    listener: Option<Listener>,
}

thread_local! {
    static MODAL_POINTER_SHIELD: RefCell<ModalPointerShieldState> = const {
        RefCell::new(ModalPointerShieldState {
            count: 0,
            shield: None,
            listener: None,
        })
    };
}

/// Ref-counted guard for the transparent top-layer-sized pointer shield used by non-modal
/// portaled menus. Falls back to the shared body `pointer-events: none` lock when needed.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct ModalPointerShieldGuard {
    shield: bool,
    _body: Option<BodyPointerEventsGuard>,
}

impl ModalPointerShieldGuard {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn is_shield(&self) -> bool {
        self.shield
    }
}

impl Drop for ModalPointerShieldGuard {
    fn drop(&mut self) {
        if !self.shield {
            return;
        }
        let _ = MODAL_POINTER_SHIELD.try_with(|state| {
            let mut state = state.borrow_mut();
            state.count = state.count.saturating_sub(1);
            if state.count == 0 {
                if let Some(shield) = state.shield.take() {
                    shield.remove();
                }
                state.listener.take();
            }
        });
    }
}

fn mount_pointer_shield(state: &mut ModalPointerShieldState) {
    let Some(document) = dom::document() else {
        return;
    };
    let Some(body) = document.body() else {
        return;
    };
    let Ok(element) = document.create_element("div") else {
        return;
    };
    let Ok(shield) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    shield.attr("data-ariadyne-pointer-shield", "true");
    shield.attr("aria-hidden", "true");
    shield.attr(
        "style",
        "position:fixed;inset:0;z-index:2147483646;background:transparent;pointer-events:auto",
    );
    let listener = dom::listen_active(&shield, "mousedown", |event: web_sys::MouseEvent| {
        event.prevent_default();
    });
    let _ = body.append_child(&shield);
    state.shield = Some(shield);
    state.listener = Some(listener);
}

/// Keeps a transparent pointer shield over the page while a portaled menu is open, unless another
/// modal overlay layer is already underneath (then body `pointer-events: none` remains accurate).
/// The fallback also applies when `portal` is false.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn acquire_modal_pointer_shield(
    portal: bool,
    self_content: Option<&HtmlElement>,
) -> ModalPointerShieldGuard {
    if !portal || runtime_has_other_modal_layer(self_content) {
        return ModalPointerShieldGuard {
            shield: false,
            _body: Some(acquire_body_pointer_events_none()),
        };
    }
    MODAL_POINTER_SHIELD.with(|state| {
        let mut state = state.borrow_mut();
        if state.count == 0 {
            mount_pointer_shield(&mut state);
        }
        state.count += 1;
    });
    ModalPointerShieldGuard {
        shield: true,
        _body: None,
    }
}

struct RegisteredLayer {
    id: usize,
    content: HtmlElement,
    trigger: Option<HtmlElement>,
    config: OverlayLayerConfig,
    on_escape: Rc<dyn Fn()>,
    on_outside_pointer: Rc<dyn Fn(bool)>,
    _foreground_yield: Option<super::priority::ForegroundYieldGuard>,
}

#[derive(Default)]
struct OverlayRuntime {
    state: OverlayStackState,
    layers: Vec<RegisteredLayer>,
    listeners: Option<(Listener, Listener)>,
}

impl OverlayRuntime {
    fn get(&self, id: usize) -> Option<&RegisteredLayer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    fn ensure_listeners(&mut self) {
        if self.listeners.is_some() {
            return;
        }
        let Some(document) = dom::document() else {
            return;
        };
        let doc_target: EventTarget = document.clone().into();
        let on_keydown =
            dom::capture_active(&doc_target, "keydown", move |e: web_sys::KeyboardEvent| {
                let key = e.key();
                if key == "Escape" && !e.default_prevented() {
                    let callback = OVERLAY_RUNTIME.with(|rt| {
                        let rt = rt.borrow();
                        let id = rt.state.escape_target()?;
                        rt.get(id).map(|layer| layer.on_escape.clone())
                    });
                    if let Some(callback) = callback {
                        e.prevent_default();
                        e.stop_propagation();
                        callback();
                    }
                    return;
                }
                if key == "Tab" {
                    let content = OVERLAY_RUNTIME.with(|rt| {
                        let rt = rt.borrow();
                        let id = rt.state.tab_trap_target()?;
                        rt.get(id).map(|layer| layer.content.clone())
                    });
                    if let Some(content) = content {
                        trap_tab(&content, &document, &e);
                    }
                }
            });
        let on_pointerdown = dom::capture(&doc_target, "pointerdown", move |e: web_sys::Event| {
            let Some(target) = e.target().and_then(|t| t.dyn_into::<Node>().ok()) else {
                return;
            };
            let is_right_click = e
                .dyn_ref::<web_sys::PointerEvent>()
                .is_some_and(|pe| pe.button() == 2 || (pe.button() == 0 && pe.ctrl_key()));
            let callback = OVERLAY_RUNTIME.with(|rt| {
                let rt = rt.borrow();
                let id = rt.state.outside_pointer_target()?;
                let layer = rt.get(id)?;
                if layer.content.contains(Some(&target)) {
                    return None;
                }
                if layer
                    .trigger
                    .as_ref()
                    .is_some_and(|trigger| trigger.contains(Some(&target)))
                {
                    return None;
                }
                if !layer.config.modal
                    && layer.config.ignore_toast_viewport
                    && target
                        .dyn_ref::<web_sys::Element>()
                        .is_some_and(|el| el.within("[data-slot=\"toast-viewport\"]").is_some())
                {
                    return None;
                }
                Some(layer.on_outside_pointer.clone())
            });
            if let Some(callback) = callback {
                callback(is_right_click);
            }
        });
        self.listeners = Some((on_keydown, on_pointerdown));
    }
}

thread_local! {
    static OVERLAY_RUNTIME: RefCell<OverlayRuntime> = RefCell::new(OverlayRuntime::default());
}

/// Owned registration on the shared overlay stack. Removes itself and detaches document listeners
/// when dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct OverlayLayerGuard {
    id: usize,
}

impl Drop for OverlayLayerGuard {
    fn drop(&mut self) {
        let id = self.id;
        let _ = OVERLAY_RUNTIME.try_with(|rt| {
            let (removed_layers, removed_listeners) = {
                let mut rt = rt.borrow_mut();
                rt.state.remove(id);
                let mut removed = Vec::new();
                let mut i = 0;
                while i < rt.layers.len() {
                    if rt.layers[i].id == id {
                        removed.push(rt.layers.swap_remove(i));
                    } else {
                        i += 1;
                    }
                }
                let listeners = if rt.state.is_empty() {
                    rt.listeners.take()
                } else {
                    None
                };
                (removed, listeners)
            };
            // Releasing the last modal can synchronously resume renderers that use the stack.
            drop(removed_layers);
            drop(removed_listeners);
        });
    }
}

fn modal_yield_guard(modal: bool) -> Option<super::priority::ForegroundYieldGuard> {
    modal.then(super::priority::acquire_foreground_yield)
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount_layer(
    content: HtmlElement,
    trigger: Option<HtmlElement>,
    config: OverlayLayerConfig,
    on_escape: Rc<dyn Fn()>,
    on_outside_pointer: Rc<dyn Fn(bool)>,
) -> OverlayLayerGuard {
    let id = NEXT_OVERLAY_ID.fetch_add(1, Ordering::Relaxed);
    let foreground_yield = modal_yield_guard(config.modal);
    OVERLAY_RUNTIME.with(|rt| {
        let mut rt = rt.borrow_mut();
        rt.state.push(OverlayEntryMeta {
            id,
            modal: config.modal,
            close_on_escape: config.close_on_escape,
            close_on_outside_pointer: config.close_on_outside_pointer,
        });
        rt.layers.push(RegisteredLayer {
            id,
            content,
            trigger,
            config,
            on_escape,
            on_outside_pointer,
            _foreground_yield: foreground_yield,
        });
        rt.ensure_listeners();
    });
    OverlayLayerGuard { id }
}

/// Returns `true` when `content` belongs to the topmost active overlay layer.
#[allow(dead_code, reason = "used by Wave 2-4 overlays")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn is_top_layer(id: usize) -> bool {
    OVERLAY_RUNTIME
        .try_with(|rt| rt.borrow().state.top_id() == Some(id))
        .unwrap_or(false)
}

/// Captures the currently focused `HtmlElement`, if any.
pub fn capture_active_element() -> Option<HtmlElement> {
    dom::document()?
        .active_element()?
        .dyn_into::<HtmlElement>()
        .ok()
}

/// Focuses `el` without scrolling any viewport, matching Radix's overlay focus handling.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn focus_no_scroll(el: &HtmlElement) {
    let options = web_sys::FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = el.focus_with_options(&options);
}

/// Restores keyboard focus to `el` when still connected to the document.
pub fn restore_focus(el: &HtmlElement) {
    if el.is_connected() {
        focus_no_scroll(el);
    }
}

/// Returns visible, enabled, tabbable descendants of `container` in document order.
pub fn focusable_descendants(container: &HtmlElement) -> Vec<HtmlElement> {
    let Ok(list) = container.query_selector_all(
        "a[href],area[href],button:not([disabled]),input:not([disabled]),select:not([disabled]),textarea:not([disabled]),iframe,[tabindex]:not([tabindex=\"-1\"]),[contenteditable=\"true\"]",
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..list.length() {
        let Some(node) = list.item(i) else { continue };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        if el.hidden() || el.get_attribute("aria-hidden").as_deref() == Some("true") {
            continue;
        }
        if el.closest("[inert],[hidden]").ok().flatten().is_some() {
            continue;
        }
        if el.tag_name() == "INPUT" && el.get_attribute("type").as_deref() == Some("hidden") {
            continue;
        }
        if el.tab_index() < 0 {
            continue;
        }
        out.push(el);
    }
    out
}

/// Focuses the first focusable descendant of `content`, or `content` itself if none exist.
pub fn focus_first_or_self(content: &HtmlElement) {
    let candidates = focusable_descendants(content);
    let active = dom::document().and_then(|d| d.active_element());
    if active.is_some_and(|el| content.contains(Some(&el))) {
        return;
    }
    if let Some(first) = candidates.first() {
        focus_no_scroll(first);
    } else {
        focus_no_scroll(content);
    }
}

/// Focuses the first element matching `selector` inside `content`, falling back to
/// [`focus_first_or_self`].
pub fn focus_selector_or_first(content: &HtmlElement, selector: &str) {
    let active = dom::document().and_then(|d| d.active_element());
    if active.is_some_and(|el| content.contains(Some(&el))) {
        return;
    }
    if let Ok(Some(node)) = content.query_selector(selector)
        && let Ok(el) = node.dyn_into::<HtmlElement>()
        && !el.hidden()
        && el.get_attribute("disabled").is_none()
        && el.get_attribute("aria-disabled").as_deref() != Some("true")
    {
        focus_no_scroll(&el);
        return;
    }
    focus_first_or_self(content);
}

/// Cycles `Tab` / `Shift+Tab` focus strictly inside `content`.
pub fn trap_tab(content: &HtmlElement, document: &Document, event: &web_sys::KeyboardEvent) {
    let candidates = focusable_descendants(content);
    if candidates.is_empty() {
        event.prevent_default();
        let _ = content.focus();
        return;
    }
    let active = document.active_element();
    let Some(first) = candidates.first() else {
        return;
    };
    let Some(last) = candidates.last() else {
        return;
    };
    let active_in_content = active.as_ref().is_some_and(|el| content.contains(Some(el)));
    let is_first = active
        .as_ref()
        .is_some_and(|el| el.is_same_node(Some(first.as_ref())));
    let is_last = active
        .as_ref()
        .is_some_and(|el| el.is_same_node(Some(last.as_ref())));
    let is_container = active
        .as_ref()
        .is_some_and(|el| el.is_same_node(Some(content.as_ref())));

    if event.shift_key() {
        if !active_in_content || is_first || is_container {
            event.prevent_default();
            let _ = last.focus();
        }
    } else if !active_in_content || is_last {
        event.prevent_default();
        let _ = first.focus();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::browser::priority;
    use std::cell::Cell;

    #[test]
    fn only_modals_yield_until_the_last_modal_closes() {
        let resumes = Rc::new(Cell::new(0));
        let count = resumes.clone();
        let _listener = priority::on_decorative_resume(move || count.set(count.get() + 1));

        assert!(modal_yield_guard(false).is_none());
        assert!(!priority::decorative_yielded());
        let outer = modal_yield_guard(true);
        assert!(outer.is_some());
        assert!(priority::decorative_yielded());
        let inner = modal_yield_guard(true);
        assert!(inner.is_some());
        drop(inner);
        assert!(priority::decorative_yielded());
        assert_eq!(resumes.get(), 0);

        drop(outer);
        assert!(!priority::decorative_yielded());
        assert_eq!(resumes.get(), 1);
    }

    fn meta(id: usize, modal: bool, esc: bool, outside: bool) -> OverlayEntryMeta {
        OverlayEntryMeta {
            id,
            modal,
            close_on_escape: esc,
            close_on_outside_pointer: outside,
        }
    }

    #[test]
    fn nested_overlays_route_escape_and_outside_pointer_only_to_top() {
        let mut stack = OverlayStackState::default();
        stack.push(meta(1, true, true, true)); // Dialog
        stack.push(meta(2, false, true, true)); // Popover / Select / Submenu inside Dialog

        assert_eq!(stack.escape_target(), Some(2));
        assert_eq!(stack.outside_pointer_target(), Some(2));
        assert_eq!(stack.tab_trap_target(), Some(1));

        // After inner pops, next Escape routes to outer Dialog.
        stack.remove(2);
        assert_eq!(stack.escape_target(), Some(1));
        assert_eq!(stack.outside_pointer_target(), Some(1));
        assert_eq!(stack.tab_trap_target(), Some(1));

        stack.remove(1);
        assert!(stack.is_empty());
        assert_eq!(stack.escape_target(), None);
    }

    #[test]
    fn alert_dialog_ignores_outside_pointer_but_traps_tab_and_handles_escape() {
        let mut stack = OverlayStackState::default();
        stack.push(meta(10, true, true, false));

        assert_eq!(stack.escape_target(), Some(10));
        assert_eq!(stack.tab_trap_target(), Some(10));
        assert_eq!(stack.outside_pointer_target(), None);
    }

    #[test]
    fn out_of_order_removal_keeps_remaining_layers_intact() {
        let mut stack = OverlayStackState::default();
        stack.push(meta(1, true, true, true));
        stack.push(meta(2, false, true, true));
        stack.push(meta(3, false, false, true));

        assert_eq!(stack.escape_target(), None);
        assert_eq!(stack.outside_pointer_target(), Some(3));

        stack.remove(1);
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.tab_trap_target(), None);
        assert_eq!(stack.outside_pointer_target(), Some(3));

        stack.remove(3);
        assert_eq!(stack.escape_target(), Some(2));
        assert_eq!(stack.top_id(), Some(2));
    }

    #[test]
    fn modal_inner_overlay_takes_over_tab_trap() {
        let mut stack = OverlayStackState::default();
        stack.push(meta(1, true, true, true));
        stack.push(meta(2, true, true, true));
        assert_eq!(stack.tab_trap_target(), Some(2));
        stack.remove(2);
        assert_eq!(stack.tab_trap_target(), Some(1));
    }

    #[test]
    fn other_modal_layer_detection_excludes_self_content() {
        assert!(!has_other_modal_layer([(1, false), (2, false)], Some(1)));
        assert!(!has_other_modal_layer([(1, true), (2, false)], Some(1)));
        assert!(has_other_modal_layer([(1, true), (2, false)], None));
        assert!(has_other_modal_layer([(1, true), (2, true)], Some(1)));
        assert!(has_other_modal_layer([(1, true)], None));
    }
}
