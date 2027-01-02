//! Small owned wrappers over listeners, observers and element styles.

use js_sys::Array;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, convert::FromWasmAbi};
use web_sys::{
    AddEventListenerOptions, CssStyleDeclaration, Document, Element, EventTarget, HtmlElement,
    IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, MediaQueryList,
    MutationObserver, MutationObserverInit, MutationRecord, PointerEvent, ResizeObserver,
    ResizeObserverEntry, Window,
};

#[doc(hidden)]
#[allow(missing_docs)]
pub fn window() -> Option<Window> {
    web_sys::window()
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn document() -> Option<Document> {
    window()?.document()
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn root() -> Option<HtmlElement> {
    document()?.document_element()?.dyn_into().ok()
}

fn client_position(event: &JsValue) -> (f64, f64) {
    let read = |name| {
        js_sys::Reflect::get(event, &JsValue::from_str(name))
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or_default()
    };
    (read("clientX"), read("clientY"))
}

/// Where a pointer event happened in the viewport. `web-sys` cuts these fractions to integers.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn position(event: &PointerEvent) -> (f64, f64) {
    client_position(event)
}

/// Where a mouse or pointer event happened in the viewport without integer truncation.
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn mouse_position(event: &web_sys::MouseEvent) -> (f64, f64) {
    client_position(event)
}

/// Milliseconds on the same clock as animation frames.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn now() -> f64 {
    window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn hidden() -> bool {
    document().is_none_or(|d| d.hidden())
}

/// An event listener that is removed when dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Listener {
    target: EventTarget,
    name: &'static str,
    capture: bool,
    callback: JsValue,
    _closure: Box<dyn std::any::Any>,
}

/// Listens on `target` in the bubble phase.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn listen<E: FromWasmAbi + 'static>(
    target: &EventTarget,
    name: &'static str,
    f: impl FnMut(E) + 'static,
) -> Listener {
    listen_with(target, name, false, true, f)
}

/// Listens on `target` in the bubble phase without `passive`, allowing `prevent_default`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn listen_active<E: FromWasmAbi + 'static>(
    target: &EventTarget,
    name: &'static str,
    f: impl FnMut(E) + 'static,
) -> Listener {
    listen_with(target, name, false, false, f)
}

/// Listens on `target` before the event reaches its descendants.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn capture<E: FromWasmAbi + 'static>(
    target: &EventTarget,
    name: &'static str,
    f: impl FnMut(E) + 'static,
) -> Listener {
    listen_with(target, name, true, true, f)
}

/// Listens on `target` in the capture phase without `passive`, allowing `prevent_default`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn capture_active<E: FromWasmAbi + 'static>(
    target: &EventTarget,
    name: &'static str,
    f: impl FnMut(E) + 'static,
) -> Listener {
    listen_with(target, name, true, false, f)
}

fn listen_with<E: FromWasmAbi + 'static>(
    target: &EventTarget,
    name: &'static str,
    capture: bool,
    passive: bool,
    f: impl FnMut(E) + 'static,
) -> Listener {
    let closure = Closure::<dyn FnMut(E)>::new(f);
    let callback = closure.as_ref().clone();
    let options = AddEventListenerOptions::new();
    options.set_capture(capture);
    options.set_passive(passive);
    let _ = target.add_event_listener_with_callback_and_add_event_listener_options(
        name,
        callback.unchecked_ref(),
        &options,
    );
    Listener {
        target: target.clone(),
        name,
        capture,
        callback,
        _closure: Box::new(closure),
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.unchecked_ref(),
            self.capture,
        );
    }
}

/// Parses inline CSS declarations into sorted lowercase `(name, trimmed_value)` pairs.
pub(super) fn parse_style_declarations(text: Option<&str>) -> Vec<(String, &str)> {
    let mut entries = Vec::new();
    let Some(text) = text else {
        return entries;
    };
    for part in text.split(';') {
        let Some((name, value)) = part.split_once(':') else {
            continue;
        };
        let key = name.trim().to_ascii_lowercase();
        if !key.is_empty() {
            entries.push((key, value.trim()));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    entries
}

fn is_non_theme_style_prop(name: &str) -> bool {
    [
        "--assembly-",
        "--glide-",
        "--trail-",
        "--hov-",
        "--flow-",
        "--presence-",
        "--radix-",
        "--command-",
        "--disclosure-",
        "--scroll-",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
        || matches!(
            name,
            "transform"
                | "transform-origin"
                | "transform-box"
                | "opacity"
                | "scale"
                | "translate"
                | "rotate"
                | "clip-path"
                | "left"
                | "top"
                | "right"
                | "bottom"
                | "width"
                | "height"
                | "min-width"
                | "min-height"
                | "max-width"
                | "max-height"
                | "will-change"
                | "transition-property"
                | "transition"
                | "animation"
                | "pointer-events"
                | "outline"
                | "visibility"
                | "z-index"
                | "display"
                | "--mpad"
                | "--mfill"
                | "--mstroke"
                | "--v-theme-clip"
                | "--v-theme-glyph"
                | "--v-theme-glyph-position"
                | "--v-theme-glyph-size"
                | "--v-theme-glyph-mask"
                | "--select-anchor-width"
        )
}

fn style_affects_theme(old: Option<&str>, new: Option<&str>) -> bool {
    let filter = |text| {
        parse_style_declarations(text)
            .into_iter()
            .filter(|(name, _)| !is_non_theme_style_prop(name))
            .collect::<Vec<_>>()
    };
    filter(old) != filter(new)
}

/// Returns whether two `class` attribute values contain the same class tokens once `ignored`
/// names are excluded.
pub(super) fn same_class_set_except(
    old: Option<&str>,
    new: Option<&str>,
    ignored: &[&str],
) -> bool {
    fn classes<'a>(text: Option<&'a str>, ignored: &[&str]) -> Vec<&'a str> {
        let mut set: Vec<&'a str> = text
            .unwrap_or_default()
            .split_ascii_whitespace()
            .filter(|class| !ignored.contains(class))
            .collect();
        set.sort_unstable();
        set.dedup();
        set
    }
    classes(old, ignored) == classes(new, ignored)
}

const THEME_ANCESTOR_ATTRS: &[&str] = &[
    "class",
    "data-mode",
    "data-theme",
    "data-palette",
    "data-contrast",
];
const DOC_HIDDEN_IGNORED: &[&str] = &["-doc-hidden"];

type ThemeCallback = Rc<dyn Fn()>;

type ThemeAlive = Rc<Cell<bool>>;

struct ThemeEntry {
    id: u64,
    host: Element,
    alive: ThemeAlive,
    callback: ThemeCallback,
}

fn dispatch_theme(callbacks: Vec<(ThemeAlive, ThemeCallback)>) {
    for (alive, cb) in callbacks {
        if alive.get() {
            cb();
        }
    }
}

struct ThemePool {
    doc_root: Option<HtmlElement>,
    _subtree_observer: Option<Mutations>,
    style_observer: Option<Mutations>,
    _event: Option<Listener>,
    entries: Rc<RefCell<Vec<ThemeEntry>>>,
    pending_all: Cell<bool>,
    pending_ids: RefCell<Vec<u64>>,
    notify_pending: Cell<bool>,
    sync_pending: Cell<bool>,
}

thread_local! {
    static THEME_POOL: RefCell<Option<ThemePool>> = const { RefCell::new(None) };
    static THEME_NOTIFY_CLOSURE: OnceCell<Closure<dyn FnMut(JsValue)>> = const { OnceCell::new() };
    static THEME_SYNC_CLOSURE: OnceCell<Closure<dyn FnMut(JsValue)>> = const { OnceCell::new() };
}

fn schedule_theme_notify() {
    THEME_NOTIFY_CLOSURE.with(|cell| {
        let cb = cell.get_or_init(|| Closure::new(|_: JsValue| flush_theme_notify()));
        let _ = js_sys::Promise::resolve(&JsValue::UNDEFINED).then(cb);
    });
}

fn flush_theme_notify() {
    let callbacks = THEME_POOL.with(|pool| {
        let Ok(slot) = pool.try_borrow() else {
            return Vec::new();
        };
        let Some(state) = slot.as_ref() else {
            return Vec::new();
        };
        state.notify_pending.set(false);
        let all = state.pending_all.replace(false);
        let ids = std::mem::take(&mut *state.pending_ids.borrow_mut());
        if !all && ids.is_empty() {
            return Vec::new();
        }
        let Ok(list) = state.entries.try_borrow() else {
            return Vec::new();
        };
        list.iter()
            .filter(|entry| all || ids.contains(&entry.id))
            .map(|entry| (Rc::clone(&entry.alive), Rc::clone(&entry.callback)))
            .collect()
    });
    dispatch_theme(callbacks);
}

fn schedule_theme_style_sync() {
    THEME_SYNC_CLOSURE.with(|cell| {
        let cb = cell.get_or_init(|| Closure::new(|_: JsValue| flush_theme_style_sync()));
        let _ = js_sys::Promise::resolve(&JsValue::UNDEFINED).then(cb);
    });
}

fn flush_theme_style_sync() {
    THEME_POOL.with(|pool| {
        let Ok(slot) = pool.try_borrow() else {
            return;
        };
        let Some(state) = slot.as_ref() else {
            return;
        };
        state.sync_pending.set(false);
        let Ok(entries) = state.entries.try_borrow() else {
            return;
        };
        if !entries.is_empty() {
            state.sync_style_targets(&entries);
        }
    });
}

fn enqueue_theme_ids(ids: impl IntoIterator<Item = u64>) {
    let should_schedule = THEME_POOL.with(|pool| {
        let Ok(slot) = pool.try_borrow() else {
            return false;
        };
        let Some(state) = slot.as_ref() else {
            return false;
        };
        let mut added = false;
        if !state.pending_all.get() {
            let mut pending = state.pending_ids.borrow_mut();
            for id in ids {
                if !pending.contains(&id) {
                    pending.push(id);
                    added = true;
                }
            }
        }
        (added || state.pending_all.get()) && !state.notify_pending.replace(true)
    });
    if should_schedule {
        schedule_theme_notify();
    }
}

fn enqueue_theme_all() {
    let should_schedule = THEME_POOL.with(|pool| {
        let Ok(slot) = pool.try_borrow() else {
            return false;
        };
        let Some(state) = slot.as_ref() else {
            return false;
        };
        state.pending_all.set(true);
        !state.notify_pending.replace(true)
    });
    if should_schedule {
        schedule_theme_notify();
    }
}

impl ThemePool {
    fn new() -> Self {
        let doc_root = root();
        let entries: Rc<RefCell<Vec<ThemeEntry>>> = Rc::default();

        let subtree_observer = doc_root.as_ref().and_then(|doc_root| {
            let entries_cb = Rc::clone(&entries);
            let doc_root_cb = doc_root.clone();
            let observer = Mutations::new(move |records| {
                let mut changed: Vec<Element> = Vec::new();
                let list = entries_cb.borrow();
                for record in records {
                    let Some(node) = record.target().and_then(|t| t.dyn_into::<Element>().ok())
                    else {
                        continue;
                    };
                    let is_doc_root = doc_root_cb.is_same_node(Some(&node));
                    if is_doc_root
                        && record.attribute_name().as_deref() == Some("class")
                        && same_class_set_except(
                            record.old_value().as_deref(),
                            node.get_attribute("class").as_deref(),
                            DOC_HIDDEN_IGNORED,
                        )
                    {
                        continue;
                    }
                    if node.child_element_count() == 0 && !list.iter().any(|e| e.host == node) {
                        continue;
                    }
                    if !changed.contains(&node) {
                        changed.push(node);
                    }
                }
                if changed.is_empty() {
                    return;
                }
                let ids: Vec<u64> = list
                    .iter()
                    .filter(|entry| {
                        changed
                            .iter()
                            .any(|t| *t == entry.host || t.contains(Some(&entry.host)))
                    })
                    .map(|entry| entry.id)
                    .collect();
                drop(list);
                if !ids.is_empty() {
                    enqueue_theme_ids(ids);
                }
            })?;
            observer.subtree_attributes(doc_root, THEME_ANCESTOR_ATTRS);
            Some(observer)
        });

        let style_observer = Mutations::new({
            let entries_cb = Rc::clone(&entries);
            let doc_root_cb = doc_root.clone();
            move |records| {
                let mut root_style_changed = false;
                let mut changed_hosts: Vec<Element> = Vec::new();
                let revealing = doc_root_cb
                    .as_ref()
                    .is_some_and(|r| r.has_attribute("data-theme-reveal"));
                for record in records {
                    let Some(node) = record.target().and_then(|t| t.dyn_into::<Element>().ok())
                    else {
                        continue;
                    };
                    let is_doc_root = doc_root_cb
                        .as_ref()
                        .is_some_and(|r| r.is_same_node(Some(&node)));
                    if is_doc_root {
                        // Skip 60fps `--v-theme-clip` / `--flow-*` inline style writes on `<html>`
                        // while a theme reveal transition is actively animating.
                        if !revealing
                            && style_affects_theme(
                                record.old_value().as_deref(),
                                node.get_attribute("style").as_deref(),
                            )
                        {
                            root_style_changed = true;
                        }
                    } else if style_affects_theme(
                        record.old_value().as_deref(),
                        node.get_attribute("style").as_deref(),
                    ) && !changed_hosts.contains(&node)
                    {
                        changed_hosts.push(node);
                    }
                }
                if !root_style_changed && changed_hosts.is_empty() {
                    return;
                }
                let ids: Vec<u64> = {
                    let list = entries_cb.borrow();
                    list.iter()
                        .filter(|entry| {
                            let hit_root = root_style_changed
                                && doc_root_cb.as_ref().is_some_and(|r| {
                                    r.is_same_node(Some(&entry.host))
                                        || r.contains(Some(&entry.host))
                                });
                            hit_root || changed_hosts.contains(&entry.host)
                        })
                        .map(|entry| entry.id)
                        .collect()
                };
                if !ids.is_empty() {
                    enqueue_theme_ids(ids);
                }
            }
        });
        if let (Some(observer), Some(doc_root)) = (&style_observer, &doc_root) {
            observer.attributes(doc_root, &["style"]);
        }

        let event = window().map(|win| {
            listen::<web_sys::Event>(&win, "cojeev:appearancechange", move |_| {
                enqueue_theme_all();
            })
        });

        Self {
            doc_root,
            _subtree_observer: subtree_observer,
            style_observer,
            _event: event,
            entries,
            pending_all: Cell::new(false),
            pending_ids: RefCell::new(Vec::new()),
            notify_pending: Cell::new(false),
            sync_pending: Cell::new(false),
        }
    }

    fn observe_host_style(&self, host: &Element) {
        if let Some(observer) = &self.style_observer
            && self
                .doc_root
                .as_ref()
                .is_none_or(|r| !r.is_same_node(Some(host)))
        {
            observer.attributes(host, &["style"]);
        }
    }

    fn sync_style_targets(&self, entries: &[ThemeEntry]) {
        let Some(observer) = &self.style_observer else {
            return;
        };
        observer.observer.disconnect();
        if let Some(doc_root) = &self.doc_root {
            observer.attributes(doc_root, &["style"]);
        }
        let mut observed: Vec<&Element> = Vec::new();
        for entry in entries {
            if self
                .doc_root
                .as_ref()
                .is_some_and(|r| r.is_same_node(Some(&entry.host)))
            {
                continue;
            }
            if !observed.iter().any(|known| **known == entry.host) {
                observer.attributes(&entry.host, &["style"]);
                observed.push(&entry.host);
            }
        }
    }
}

/// Watches theme/appearance changes on `host` and its ancestors without observing inline `style`
/// on intermediate ancestors (preventing 60fps storms from animated wrappers), plus window
/// `cojeev:appearancechange`.
///
/// Shares one document-level observer pool and one window listener across all active subscribers,
/// coalescing notifications per microtask tick and tearing down automatically when the last
/// subscriber drops.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct ThemeObserver {
    id: u64,
    host: Element,
    alive: ThemeAlive,
}

impl ThemeObserver {
    pub fn new(host: &Element, f: impl Fn() + 'static) -> Self {
        let id = next_watch_id();
        let alive = Rc::new(Cell::new(true));
        let callback: ThemeCallback = Rc::new(f);
        THEME_POOL.with(|pool| {
            let mut slot = pool.borrow_mut();
            let state = slot.get_or_insert_with(ThemePool::new);
            let already_watched = state
                .entries
                .borrow()
                .iter()
                .any(|entry| entry.host == *host);
            state.entries.borrow_mut().push(ThemeEntry {
                id,
                host: host.clone(),
                alive: Rc::clone(&alive),
                callback,
            });
            if !already_watched {
                state.observe_host_style(host);
            }
        });
        Self {
            id,
            host: host.clone(),
            alive,
        }
    }
}

impl Drop for ThemeObserver {
    fn drop(&mut self) {
        self.alive.set(false);
        let mut schedule_sync = false;
        let _ = THEME_POOL.try_with(|pool| {
            let Ok(mut slot) = pool.try_borrow_mut() else {
                return;
            };
            let Some(state) = slot.as_ref() else {
                return;
            };
            let empty = {
                let Ok(mut entries) = state.entries.try_borrow_mut() else {
                    return;
                };
                entries.retain(|entry| entry.id != self.id);
                let host_still_watched = entries.iter().any(|entry| entry.host == self.host);
                if !entries.is_empty() && !host_still_watched && !state.sync_pending.replace(true) {
                    schedule_sync = true;
                }
                entries.is_empty()
            };
            if empty {
                *slot = None;
            }
        });
        if schedule_sync {
            schedule_theme_style_sync();
        }
    }
}

/// Follows a media query until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn media(query: &str) -> Option<MediaQueryList> {
    window()?.match_media(query).ok()?
}

#[doc(hidden)]
#[allow(missing_docs)]
pub const REDUCED: &str = "(prefers-reduced-motion: reduce)";

#[derive(Default)]
struct SharedEventHub {
    subscribers: Vec<(u64, Rc<dyn Fn()>)>,
    listener: Option<Listener>,
}

thread_local! {
    // The query stays live when the OS preference changes.
    static REDUCED_QUERY: Option<MediaQueryList> = media(REDUCED);
    static REDUCED_HUB: RefCell<SharedEventHub> = const {
        RefCell::new(SharedEventHub {
            subscribers: Vec::new(),
            listener: None,
        })
    };
    static VISIBILITY_CHANGE_HUB: RefCell<SharedEventHub> = const {
        RefCell::new(SharedEventHub {
            subscribers: Vec::new(),
            listener: None,
        })
    };
}

fn sync_doc_hidden() {
    if let Some(root) = root() {
        let is_hidden = hidden();
        let list = root.class_list();
        if list.contains("-doc-hidden") != is_hidden {
            let _ = list.toggle_with_force("-doc-hidden", is_hidden);
        }
    }
}

fn notify_hub(hub: &'static std::thread::LocalKey<RefCell<SharedEventHub>>) {
    let callbacks: Vec<Rc<dyn Fn()>> = hub.with(|state| {
        state
            .borrow()
            .subscribers
            .iter()
            .map(|(_, cb)| Rc::clone(cb))
            .collect()
    });
    for cb in callbacks {
        cb();
    }
}

fn unsubscribe_hub(hub: &'static std::thread::LocalKey<RefCell<SharedEventHub>>, id: u64) {
    if id == 0 {
        return;
    }
    let _ = hub.try_with(|hub| {
        if let Ok(mut hub) = hub.try_borrow_mut() {
            hub.subscribers.retain(|(entry_id, _)| *entry_id != id);
            if hub.subscribers.is_empty() {
                hub.listener.take();
            }
        }
    });
}

/// Guard returned by [`on_visibility_change`]; removes its subscription when dropped and tears
/// down the shared document `visibilitychange` listener once empty.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct VisibilityChangeGuard(u64);

impl Drop for VisibilityChangeGuard {
    fn drop(&mut self) {
        unsubscribe_hub(&VISIBILITY_CHANGE_HUB, self.0);
    }
}

/// Subscribes `f` to the single shared document `visibilitychange` listener, which also maintains
/// the `-doc-hidden` class on `<html>`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn on_visibility_change(f: impl Fn() + 'static) -> VisibilityChangeGuard {
    let cb: Rc<dyn Fn()> = Rc::new(f);
    let (id, attached_first) = VISIBILITY_CHANGE_HUB.with(|hub| {
        let mut hub = hub.borrow_mut();
        let mut attached_first = false;
        if hub.listener.is_none() {
            let Some(doc) = document() else {
                return (0, false);
            };
            hub.listener = Some(listen(
                &doc,
                "visibilitychange",
                move |_: web_sys::Event| {
                    sync_doc_hidden();
                    notify_hub(&VISIBILITY_CHANGE_HUB);
                },
            ));
            attached_first = true;
        }
        let id = next_watch_id();
        hub.subscribers.push((id, cb));
        (id, attached_first)
    });
    if attached_first {
        sync_doc_hidden();
    }
    VisibilityChangeGuard(id)
}

/// Guard returned by [`on_reduced_shared`]; removes its subscription when dropped and tears down
/// the shared reduced-motion listener once empty.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct ReducedGuard(u64);

impl Drop for ReducedGuard {
    fn drop(&mut self) {
        unsubscribe_hub(&REDUCED_HUB, self.0);
    }
}

/// Subscribes `f` to the single shared `(prefers-reduced-motion: reduce)` change listener.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn on_reduced_shared(f: impl Fn() + 'static) -> ReducedGuard {
    let cb: Rc<dyn Fn()> = Rc::new(f);
    let id = REDUCED_HUB.with(|hub| {
        let mut hub = hub.borrow_mut();
        if hub.listener.is_none() {
            let Some(listener) = on_reduced(move |_| notify_hub(&REDUCED_HUB)) else {
                return 0;
            };
            hub.listener = Some(listener);
        }
        let id = next_watch_id();
        hub.subscribers.push((id, cb));
        id
    });
    ReducedGuard(id)
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn reduced() -> bool {
    REDUCED_QUERY.with(|query| query.as_ref().is_some_and(MediaQueryList::matches))
}

/// Calls `f` whenever the system's reduced motion setting changes.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn on_reduced(f: impl FnMut(web_sys::Event) + 'static) -> Option<Listener> {
    REDUCED_QUERY.with(|query| query.as_ref().map(|q| listen(q, "change", f)))
}

/// Watches DOM changes until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Mutations {
    observer: MutationObserver,
    _closure: Closure<dyn FnMut(Array)>,
}

impl Mutations {
    pub fn new(mut f: impl FnMut(Vec<MutationRecord>) + 'static) -> Option<Self> {
        let closure = Closure::<dyn FnMut(Array)>::new(move |records: Array| {
            f(records.iter().filter_map(|r| r.dyn_into().ok()).collect());
        });
        let observer = MutationObserver::new(closure.as_ref().unchecked_ref()).ok()?;
        Some(Self {
            observer,
            _closure: closure,
        })
    }

    fn observe_with_attrs(
        &self,
        target: &Element,
        names: &[&str],
        subtree: bool,
        child_list: bool,
        character_data: bool,
    ) {
        let options = MutationObserverInit::new();
        options.set_attributes(true);
        options.set_attribute_old_value(true);
        options.set_attribute_filter(
            &names
                .iter()
                .map(|n| JsValue::from_str(n))
                .collect::<Array>(),
        );
        if subtree {
            options.set_subtree(true);
        }
        if child_list {
            options.set_child_list(true);
        }
        if character_data {
            options.set_character_data(true);
        }
        let _ = self.observer.observe_with_options(target, &options);
    }

    /// Watches the named attributes of `target`.
    pub fn attributes(&self, target: &Element, names: &[&str]) {
        self.observe_with_attrs(target, names, false, false, false);
    }

    /// Watches the direct children of `target`.
    pub fn children(&self, target: &Element) {
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        let _ = self.observer.observe_with_options(target, &options);
    }

    /// Watches child-list changes without subscribing to style, text or SVG attribute writes.
    pub fn descendant_lists(&self, target: &Element) {
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        options.set_subtree(true);
        let _ = self.observer.observe_with_options(target, &options);
    }

    /// Watches named attributes across `target`'s subtree without observing child lists or text.
    pub fn subtree_attributes(&self, target: &Element, names: &[&str]) {
        self.observe_with_attrs(target, names, true, false, false);
    }

    /// Watches both direct children and the named attributes of `target`.
    pub fn attributes_and_children(&self, target: &Element, names: &[&str]) {
        self.observe_with_attrs(target, names, false, true, false);
    }

    /// Watches everything inside `target`, and the named attributes on it and its descendants.
    pub fn subtree(&self, target: &Element, names: &[&str]) {
        self.observe_with_attrs(target, names, true, true, true);
    }
}

impl Drop for Mutations {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

type ResizeCallback<M> = Rc<RefCell<Box<dyn FnMut(Vec<M>)>>>;
type ContentResizeCallback = ResizeCallback<(f64, f64)>;
type BorderResizeCallback = ResizeCallback<(Element, f64, f64)>;

struct ResizeSubscriber<F> {
    id: u64,
    targets: Vec<Element>,
    callback: F,
}

struct ResizePoolEntry<F> {
    observer: ResizeObserver,
    _closure: Closure<dyn FnMut(Array)>,
    subscribers: Rc<RefCell<Vec<ResizeSubscriber<F>>>>,
}

impl<F> Drop for ResizePoolEntry<F> {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

#[derive(Clone, Copy)]
enum ResizeKind {
    Content,
    Border,
}

thread_local! {
    static CONTENT_RESIZE_POOL: RefCell<Option<ResizePoolEntry<ContentResizeCallback>>> =
        const { RefCell::new(None) };
    static BORDER_RESIZE_POOL: RefCell<Option<ResizePoolEntry<BorderResizeCallback>>> =
        const { RefCell::new(None) };
}

fn pool_observe<F: 'static>(
    pool: &'static std::thread::LocalKey<RefCell<Option<ResizePoolEntry<F>>>>,
    id: u64,
    target: &Element,
) {
    let observer = pool.with(|slot| {
        let Ok(slot) = slot.try_borrow() else {
            return None;
        };
        let entry = slot.as_ref()?;
        let Ok(mut subs) = entry.subscribers.try_borrow_mut() else {
            return None;
        };
        let already_observed = subs
            .iter()
            .any(|sub| sub.targets.iter().any(|el| el == target));
        if let Some(sub) = subs.iter_mut().find(|sub| sub.id == id)
            && !sub.targets.iter().any(|el| el == target)
        {
            sub.targets.push(target.clone());
        }
        (!already_observed).then(|| entry.observer.clone())
    });
    if let Some(observer) = observer {
        observer.observe(target);
    }
}

fn pool_unobserve<F: 'static>(
    pool: &'static std::thread::LocalKey<RefCell<Option<ResizePoolEntry<F>>>>,
    id: u64,
    target: &Element,
) {
    let observer = pool.with(|slot| {
        let Ok(slot) = slot.try_borrow() else {
            return None;
        };
        let entry = slot.as_ref()?;
        let Ok(mut subs) = entry.subscribers.try_borrow_mut() else {
            return None;
        };
        if let Some(sub) = subs.iter_mut().find(|sub| sub.id == id) {
            sub.targets.retain(|el| el != target);
        }
        let still_observed = subs
            .iter()
            .any(|sub| sub.targets.iter().any(|el| el == target));
        (!still_observed).then(|| entry.observer.clone())
    });
    if let Some(observer) = observer {
        observer.unobserve(target);
    }
}

fn pool_remove<F: 'static>(
    pool: &'static std::thread::LocalKey<RefCell<Option<ResizePoolEntry<F>>>>,
    id: u64,
) {
    let mut to_unobserve: Option<(ResizeObserver, Vec<Element>)> = None;
    let _ = pool.try_with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return;
        };
        let Some(entry) = slot.as_ref() else {
            return;
        };
        let empty = {
            let Ok(mut subs) = entry.subscribers.try_borrow_mut() else {
                return;
            };
            let removed_targets = subs
                .iter()
                .position(|sub| sub.id == id)
                .map(|pos| subs.swap_remove(pos).targets)
                .unwrap_or_default();
            if !subs.is_empty() && !removed_targets.is_empty() {
                let unobserve: Vec<Element> = removed_targets
                    .into_iter()
                    .filter(|target| {
                        !subs
                            .iter()
                            .any(|sub| sub.targets.iter().any(|el| el == target))
                    })
                    .collect();
                if !unobserve.is_empty() {
                    to_unobserve = Some((entry.observer.clone(), unobserve));
                }
            }
            subs.is_empty()
        };
        if empty {
            *slot = None;
        }
    });
    if let Some((observer, targets)) = to_unobserve {
        for target in targets {
            observer.unobserve(&target);
        }
    }
}

/// Reports size changes of its targets until dropped.
///
/// Shares one content-box `ResizeObserver` and one border-box `ResizeObserver` across all active
/// subscribers, ref-counting targets and tearing down each pooled observer when empty.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Resizes {
    id: u64,
    kind: ResizeKind,
}

fn border_box_size(entry: &ResizeObserverEntry) -> (f64, f64) {
    let sizes = entry.border_box_size();
    if sizes.length() > 0 {
        let size = sizes.get(0);
        let read = |name| {
            js_sys::Reflect::get(&size, &JsValue::from_str(name))
                .ok()
                .and_then(|value| value.as_f64())
        };
        if let (Some(width), Some(height)) = (read("inlineSize"), read("blockSize")) {
            return (width, height);
        }
    }
    let rect = entry.content_rect();
    (rect.width(), rect.height())
}

fn resize_pool_subscribe<M: Clone + 'static>(
    pool: &'static std::thread::LocalKey<RefCell<Option<ResizePoolEntry<ResizeCallback<M>>>>>,
    id: u64,
    callback: ResizeCallback<M>,
    extract: fn(ResizeObserverEntry) -> (Element, M),
) -> bool {
    pool.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            let subscribers: Rc<RefCell<Vec<ResizeSubscriber<ResizeCallback<M>>>>> = Rc::default();
            let subs_cb = Rc::clone(&subscribers);
            let closure = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
                let parsed: Vec<(Element, M)> = entries
                    .iter()
                    .filter_map(|e| e.dyn_into::<ResizeObserverEntry>().ok())
                    .map(extract)
                    .collect();
                if parsed.is_empty() {
                    return;
                }
                let dispatch: Vec<(ResizeCallback<M>, Vec<M>)> = {
                    let Ok(subs) = subs_cb.try_borrow() else {
                        return;
                    };
                    subs.iter()
                        .filter_map(|sub| {
                            let matching: Vec<M> = parsed
                                .iter()
                                .filter(|(el, _)| sub.targets.iter().any(|t| t == el))
                                .map(|(_, value)| value.clone())
                                .collect();
                            (!matching.is_empty()).then(|| (Rc::clone(&sub.callback), matching))
                        })
                        .collect()
                };
                for (cb, sizes) in dispatch {
                    if let Ok(mut f) = cb.try_borrow_mut() {
                        f(sizes);
                    }
                }
            });
            let Ok(observer) = ResizeObserver::new(closure.as_ref().unchecked_ref()) else {
                return false;
            };
            *slot = Some(ResizePoolEntry {
                observer,
                _closure: closure,
                subscribers,
            });
        }
        let Some(entry) = slot.as_ref() else {
            return false;
        };
        entry.subscribers.borrow_mut().push(ResizeSubscriber {
            id,
            targets: Vec::new(),
            callback,
        });
        true
    })
}

impl Resizes {
    /// `f` gets each target's content width and height.
    pub fn new(f: impl FnMut(Vec<(f64, f64)>) + 'static) -> Option<Self> {
        let id = next_watch_id();
        let callback: ContentResizeCallback = Rc::new(RefCell::new(Box::new(f)));
        let ok = resize_pool_subscribe(&CONTENT_RESIZE_POOL, id, callback, |entry| {
            let rect = entry.content_rect();
            (entry.target(), (rect.width(), rect.height()))
        });
        ok.then_some(Self {
            id,
            kind: ResizeKind::Content,
        })
    }

    /// `f` gets each target, its untransformed border-box width and its height.
    pub fn tracked(f: impl FnMut(Vec<(Element, f64, f64)>) + 'static) -> Option<Self> {
        let id = next_watch_id();
        let callback: BorderResizeCallback = Rc::new(RefCell::new(Box::new(f)));
        let ok = resize_pool_subscribe(&BORDER_RESIZE_POOL, id, callback, |entry| {
            let (width, height) = border_box_size(&entry);
            let target = entry.target();
            (target.clone(), (target, width, height))
        });
        ok.then_some(Self {
            id,
            kind: ResizeKind::Border,
        })
    }

    pub fn observe(&self, target: &Element) {
        match self.kind {
            ResizeKind::Content => pool_observe(&CONTENT_RESIZE_POOL, self.id, target),
            ResizeKind::Border => pool_observe(&BORDER_RESIZE_POOL, self.id, target),
        }
    }

    pub fn unobserve(&self, target: &Element) {
        match self.kind {
            ResizeKind::Content => pool_unobserve(&CONTENT_RESIZE_POOL, self.id, target),
            ResizeKind::Border => pool_unobserve(&BORDER_RESIZE_POOL, self.id, target),
        }
    }
}

impl Drop for Resizes {
    fn drop(&mut self) {
        match self.kind {
            ResizeKind::Content => pool_remove(&CONTENT_RESIZE_POOL, self.id),
            ResizeKind::Border => pool_remove(&BORDER_RESIZE_POOL, self.id),
        }
    }
}

/// Reports whether an element is on screen until dropped.
///
/// Shares one `IntersectionObserver` per `(threshold, root_margin)` across all active elements so
/// pages with many cards or icons do not allocate hundreds of independent browser observers.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Visibility {
    key: (u64, &'static str),
    id: u64,
    target: Element,
}

type VisibilityCallback = Rc<RefCell<Box<dyn FnMut(bool)>>>;

type VisibilityTarget = (u64, Element, VisibilityCallback);

struct VisibilityPoolEntry {
    observer: IntersectionObserver,
    _closure: Closure<dyn FnMut(Array)>,
    targets: Rc<RefCell<Vec<VisibilityTarget>>>,
}

impl Drop for VisibilityPoolEntry {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

thread_local! {
    static NEXT_WATCH_ID: Cell<u64> = const { Cell::new(1) };
    static VISIBILITY_POOL: RefCell<Vec<((u64, &'static str), VisibilityPoolEntry)>> =
        const { RefCell::new(Vec::new()) };
    static ANCESTOR_POOL: RefCell<Option<AncestorPool>> = const { RefCell::new(None) };
}

fn next_watch_id() -> u64 {
    NEXT_WATCH_ID.with(|cell| {
        let id = cell.get();
        cell.set(id.wrapping_add(1).max(1));
        id
    })
}

impl Visibility {
    /// `threshold` is the share of the element that must show.
    pub fn new(target: &Element, threshold: f64, f: impl FnMut(bool) + 'static) -> Option<Self> {
        Self::with_margin(target, threshold, "", f)
    }

    /// Like [`Self::new`], pooling observers by `(threshold, root_margin)`.
    pub fn with_margin(
        target: &Element,
        threshold: f64,
        root_margin: &'static str,
        f: impl FnMut(bool) + 'static,
    ) -> Option<Self> {
        let key = (threshold.to_bits(), root_margin);
        let id = next_watch_id();
        let cb: VisibilityCallback = Rc::new(RefCell::new(Box::new(f)));

        let ok = VISIBILITY_POOL.with(|pool| {
            let mut pool = pool.borrow_mut();
            let entry = if let Some((_, existing)) = pool.iter_mut().find(|(k, _)| *k == key) {
                existing
            } else {
                let targets: Rc<RefCell<Vec<VisibilityTarget>>> = Rc::default();
                let targets_cb = Rc::clone(&targets);
                let closure = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
                    // Keep the latest intersecting state per target element in this batch.
                    let mut updates: Vec<(Element, bool)> = Vec::new();
                    for raw in entries.iter() {
                        let Ok(entry) = raw.dyn_into::<IntersectionObserverEntry>() else {
                            continue;
                        };
                        let el = entry.target();
                        let intersecting = entry.is_intersecting();
                        if let Some((_, slot)) = updates.iter_mut().find(|(known, _)| *known == el)
                        {
                            *slot = intersecting;
                        } else {
                            updates.push((el, intersecting));
                        }
                    }
                    let callbacks: Vec<(VisibilityCallback, bool)> = {
                        let list = targets_cb.borrow();
                        updates
                            .into_iter()
                            .flat_map(|(el, intersecting)| {
                                list.iter()
                                    .filter(move |(_, watched, _)| *watched == el)
                                    .map(move |(_, _, cb)| (Rc::clone(cb), intersecting))
                            })
                            .collect()
                    };
                    for (cb, intersecting) in callbacks {
                        if let Ok(mut f) = cb.try_borrow_mut() {
                            f(intersecting);
                        }
                    }
                });
                let options = IntersectionObserverInit::new();
                options.set_threshold(&JsValue::from_f64(threshold));
                if !root_margin.is_empty() {
                    options.set_root_margin(root_margin);
                }
                let Ok(observer) = IntersectionObserver::new_with_options(
                    closure.as_ref().unchecked_ref(),
                    &options,
                ) else {
                    return false;
                };
                pool.push((
                    key,
                    VisibilityPoolEntry {
                        observer,
                        _closure: closure,
                        targets,
                    },
                ));
                let Some((_, created)) = pool.last_mut() else {
                    return false;
                };
                created
            };
            let already_observed = entry
                .targets
                .borrow()
                .iter()
                .any(|(_, watched, _)| *watched == *target);
            entry.targets.borrow_mut().push((id, target.clone(), cb));
            if !already_observed {
                entry.observer.observe(target);
            }
            true
        });

        ok.then(|| Self {
            key,
            id,
            target: target.clone(),
        })
    }
}

impl Drop for Visibility {
    fn drop(&mut self) {
        let _ = VISIBILITY_POOL.try_with(|pool| {
            let Ok(mut pool) = pool.try_borrow_mut() else {
                return;
            };
            let Some(pos) = pool.iter().position(|(k, _)| *k == self.key) else {
                return;
            };
            let empty = {
                let entry = &pool[pos].1;
                let Ok(mut targets) = entry.targets.try_borrow_mut() else {
                    return;
                };
                targets.retain(|(id, _, _)| *id != self.id);
                let still_observed = targets
                    .iter()
                    .any(|(_, watched, _)| *watched == self.target);
                if !still_observed {
                    entry.observer.unobserve(&self.target);
                }
                targets.is_empty()
            };
            if empty {
                pool.remove(pos);
            }
        });
    }
}

type AncestorCallback = Rc<RefCell<Box<dyn FnMut()>>>;

struct AncestorEntry {
    id: u64,
    target: Element,
    associated: Option<Element>,
    attrs: &'static [&'static str],
    callback: AncestorCallback,
}

struct AncestorPool {
    doc_root: HtmlElement,
    observer: Mutations,
    union_attrs: Vec<&'static str>,
    entries: Rc<RefCell<Vec<AncestorEntry>>>,
}

/// Watches a set of attributes on `target`, its ancestors, and an optional associated element via
/// one shared document-level `MutationObserver` across all active attribute subsets.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct AncestorWatch {
    attrs: &'static [&'static str],
    id: u64,
}

impl AncestorWatch {
    pub fn new(
        target: &Element,
        associated: Option<Element>,
        attrs: &'static [&'static str],
        f: impl FnMut() + 'static,
    ) -> Option<Self> {
        let doc_root = root()?;
        let id = next_watch_id();
        let callback: AncestorCallback = Rc::new(RefCell::new(Box::new(f)));
        let associated = associated.filter(|a| *a != *target);

        let ok = ANCESTOR_POOL.with(|slot| {
            let mut slot = slot.borrow_mut();
            if slot.is_none() {
                let entries: Rc<RefCell<Vec<AncestorEntry>>> = Rc::default();
                let entries_cb = Rc::clone(&entries);
                let Some(observer) = Mutations::new(move |records| {
                    let mut changed: Vec<(Element, String)> = Vec::new();
                    for record in records {
                        let Some(attr) = record.attribute_name() else {
                            continue;
                        };
                        let Some(node) = record.target().and_then(|t| t.dyn_into::<Element>().ok())
                        else {
                            continue;
                        };
                        if !changed
                            .iter()
                            .any(|(seen_el, seen_attr)| *seen_el == node && *seen_attr == attr)
                        {
                            changed.push((node, attr));
                        }
                    }
                    if changed.is_empty() {
                        return;
                    }
                    let callbacks: Vec<AncestorCallback> = {
                        let list = entries_cb.borrow();
                        list.iter()
                            .filter(|entry| {
                                changed.iter().any(|(t, attr)| {
                                    entry.attrs.contains(&attr.as_str())
                                        && (*t == entry.target
                                            || t.contains(Some(&entry.target))
                                            || entry
                                                .associated
                                                .as_ref()
                                                .is_some_and(|a| *t == *a || t.contains(Some(a))))
                                })
                            })
                            .map(|entry| Rc::clone(&entry.callback))
                            .collect()
                    };
                    for cb in callbacks {
                        if let Ok(mut f) = cb.try_borrow_mut() {
                            f();
                        }
                    }
                }) else {
                    return false;
                };
                *slot = Some(AncestorPool {
                    doc_root,
                    observer,
                    union_attrs: Vec::new(),
                    entries,
                });
            }
            let Some(pool) = slot.as_mut() else {
                return false;
            };
            let mut union_changed = false;
            for &attr in attrs {
                if !pool.union_attrs.contains(&attr) {
                    pool.union_attrs.push(attr);
                    union_changed = true;
                }
            }
            if union_changed {
                pool.observer
                    .subtree_attributes(&pool.doc_root, &pool.union_attrs);
            }
            pool.entries.borrow_mut().push(AncestorEntry {
                id,
                target: target.clone(),
                associated,
                attrs,
                callback,
            });
            true
        });

        ok.then_some(Self { attrs, id })
    }
}

impl Drop for AncestorWatch {
    fn drop(&mut self) {
        let _ = ANCESTOR_POOL.try_with(|slot| {
            let Ok(mut slot) = slot.try_borrow_mut() else {
                return;
            };
            let Some(pool) = slot.as_mut() else {
                return;
            };
            let empty = {
                let Ok(mut entries) = pool.entries.try_borrow_mut() else {
                    return;
                };
                entries.retain(|entry| entry.id != self.id);
                if !entries.is_empty() {
                    let dropped_attr = self
                        .attrs
                        .iter()
                        .any(|attr| !entries.iter().any(|entry| entry.attrs.contains(attr)));
                    if dropped_attr {
                        pool.union_attrs.clear();
                        for entry in entries.iter() {
                            for &attr in entry.attrs {
                                if !pool.union_attrs.contains(&attr) {
                                    pool.union_attrs.push(attr);
                                }
                            }
                        }
                        if !pool.union_attrs.is_empty() {
                            pool.observer
                                .subtree_attributes(&pool.doc_root, &pool.union_attrs);
                        }
                    }
                }
                entries.is_empty()
            };
            if empty {
                *slot = None;
            }
        });
    }
}

/// Calls `getComputedStyle(el)` once so callers can batch multiple property reads.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn computed_style(el: &Element) -> Option<CssStyleDeclaration> {
    window()?.get_computed_style(el).ok().flatten()
}

/// Caches inline style values in Rust so hot animation loops avoid `get_property_value` roundtrips.
#[derive(Default)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct CachedStyle {
    entries: Vec<(&'static str, String)>,
}

impl CachedStyle {
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Returns `true` if `prop` is already cached with `value`.
    pub fn matches(&self, prop: &'static str, value: &str) -> bool {
        self.entries
            .iter()
            .any(|(k, cached)| *k == prop && cached == value)
    }

    /// Pre-populates the cache with an element's known initial inline value without writing.
    pub fn seed(&mut self, prop: &'static str, value: String) {
        if let Some((_, cached)) = self.entries.iter_mut().find(|(k, _)| *k == prop) {
            *cached = value;
        } else {
            self.entries.push((prop, value));
        }
    }

    /// Sets `prop` on `style` (or removes it when `value` is empty) only if it differs from the
    /// cached value. Returns `true` when a DOM write occurred.
    pub fn set(&mut self, style: &CssStyleDeclaration, prop: &'static str, value: &str) -> bool {
        if let Some((_, cached)) = self.entries.iter_mut().find(|(k, _)| *k == prop) {
            if cached == value {
                return false;
            }
            cached.clear();
            cached.push_str(value);
        } else {
            self.entries.push((prop, value.to_owned()));
        }
        let _ = if value.is_empty() {
            style.remove_property(prop).map(|_| ())
        } else {
            style.set_property(prop, value)
        };
        true
    }

    /// Convenience wrapper calling [`Self::set`] on `el.style()`.
    pub fn set_el(&mut self, el: &HtmlElement, prop: &'static str, value: &str) -> bool {
        self.set(&el.style(), prop, value)
    }

    /// Convenience wrapper calling [`Self::set`] on `el.style()`.
    pub fn set_svg(&mut self, el: &web_sys::SvgElement, prop: &'static str, value: &str) -> bool {
        self.set(&el.style(), prop, value)
    }

    /// Clears all cached property values (call after external inline-style mutations).
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

/// Shorthands the engine uses on every element. Failures leave the page as it was.
#[doc(hidden)]
#[allow(missing_docs)]
pub trait ElementExt {
    fn is(&self, selector: &str) -> bool;
    fn within(&self, selector: &str) -> Option<Element>;
    fn attr(&self, name: &str, value: &str);
    fn computed(&self, property: &str) -> String;
    fn ancestors(&self) -> impl Iterator<Item = Element>;
}

impl ElementExt for Element {
    fn is(&self, selector: &str) -> bool {
        self.matches(selector).unwrap_or(false)
    }
    /// The nearest match, counting this element.
    fn within(&self, selector: &str) -> Option<Element> {
        self.closest(selector).ok().flatten()
    }
    fn attr(&self, name: &str, value: &str) {
        if self.get_attribute(name).as_deref() == Some(value) {
            return;
        }
        let _ = self.set_attribute(name, value);
    }
    fn computed(&self, property: &str) -> String {
        window()
            .and_then(|w| w.get_computed_style(self).ok()?)
            .and_then(|s| s.get_property_value(property).ok())
            .unwrap_or_default()
    }
    fn ancestors(&self) -> impl Iterator<Item = Element> {
        std::iter::successors(self.parent_element(), |el| el.parent_element())
    }
}

/// Inline styles, by property name.
#[doc(hidden)]
#[allow(missing_docs)]
pub trait StyleExt {
    fn inline(&self, property: &str) -> String;
    /// Sets the property, or removes it when `value` is empty.
    fn style_to(&self, property: &str, value: &str);
}

fn inline_prop(style: &CssStyleDeclaration, property: &str) -> String {
    style.get_property_value(property).unwrap_or_default()
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn set_style_prop(style: &CssStyleDeclaration, property: &str, value: &str) {
    let _ = if value.is_empty() {
        style.remove_property(property).map(|_| ())
    } else {
        style.set_property(property, value)
    };
}

fn set_style_prop_if_changed(style: &CssStyleDeclaration, property: &str, value: &str) {
    if inline_prop(style, property) == value {
        return;
    }
    set_style_prop(style, property, value);
}

impl StyleExt for HtmlElement {
    fn inline(&self, property: &str) -> String {
        inline_prop(&self.style(), property)
    }
    fn style_to(&self, property: &str, value: &str) {
        set_style_prop_if_changed(&self.style(), property, value);
    }
}

impl StyleExt for web_sys::SvgElement {
    fn inline(&self, property: &str) -> String {
        inline_prop(&self.style(), property)
    }
    fn style_to(&self, property: &str, value: &str) {
        set_style_prop_if_changed(&self.style(), property, value);
    }
}

/// A new SVG element with these attributes.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn svg(tag: &str, attributes: &[(&str, &str)]) -> Option<web_sys::SvgElement> {
    let element = document()?
        .create_element_ns(Some("http://www.w3.org/2000/svg"), tag)
        .ok()?;
    for (name, value) in attributes {
        element.attr(name, value);
    }
    element.dyn_into().ok()
}

/// Guard returned by [`on_fonts_ready_guard`]; dropping it cancels the pending callback.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct FontsReadyGuard(std::rc::Rc<std::cell::Cell<bool>>);

impl Drop for FontsReadyGuard {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

#[derive(Default)]
struct FontWaiters {
    waiters: std::cell::RefCell<Vec<Box<dyn FnOnce()>>>,
    callback: std::cell::OnceCell<Closure<dyn FnMut(JsValue)>>,
    settled: std::cell::Cell<bool>,
}

thread_local! {
    static FONT_WAITERS: FontWaiters = FontWaiters::default();
}

fn drain_font_waiters(_: JsValue) {
    let waiters = FONT_WAITERS.with(|state| {
        state.settled.set(true);
        std::mem::take(&mut *state.waiters.borrow_mut())
    });
    for waiter in waiters {
        waiter();
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn fonts_settled() -> bool {
    FONT_WAITERS.with(|state| state.settled.get())
}

/// Runs `waiter` once `document.fonts.ready` resolves, using one reusable closure so unmounting
/// before fonts settle never drops a pending Promise callback.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn on_fonts_ready(waiter: impl FnOnce() + 'static) {
    let (was_empty, settled) = FONT_WAITERS.with(|state| {
        let mut waiters = state.waiters.borrow_mut();
        let was_empty = waiters.is_empty();
        waiters.push(Box::new(waiter));
        (was_empty, state.settled.get())
    });
    if !was_empty {
        return;
    }
    let promise = if settled {
        js_sys::Promise::resolve(&JsValue::UNDEFINED)
    } else if let Some(promise) = document()
        .and_then(|doc| doc.fonts().ready().ok())
        .map(JsCast::unchecked_into::<js_sys::Promise>)
    {
        promise
    } else {
        FONT_WAITERS.with(|state| state.waiters.borrow_mut().clear());
        return;
    };
    FONT_WAITERS.with(|state| {
        let callback = state
            .callback
            .get_or_init(|| Closure::<dyn FnMut(JsValue)>::new(drain_font_waiters));
        let _ = promise.then(callback);
    });
}

/// Like [`on_fonts_ready`], but cancels `waiter` if the returned guard is dropped first.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn on_fonts_ready_guard(waiter: impl FnOnce() + 'static) -> FontsReadyGuard {
    let alive = std::rc::Rc::new(std::cell::Cell::new(true));
    let flag = std::rc::Rc::clone(&alive);
    on_fonts_ready(move || {
        if flag.get() {
            waiter();
        }
    });
    FontsReadyGuard(alive)
}

#[cfg(test)]
mod tests {
    use super::{same_class_set_except, style_affects_theme};

    #[test]
    fn style_affects_theme_ignores_animation_props_and_detects_theme_tokens() {
        assert!(!style_affects_theme(
            Some("transform: translate3d(0,0,0); opacity: 0.5"),
            Some(
                "transform: translate3d(10px,0,0); opacity: 1; clip-path: polygon(0 0); --assembly-rotation: 4deg; --mfill: red"
            )
        ));
        assert!(style_affects_theme(
            Some("transform: none"),
            Some("transform: none; --v-paper: #111")
        ));
        assert!(style_affects_theme(
            Some("--chart-1: #aaa"),
            Some("--chart-1: #bbb")
        ));
        assert!(style_affects_theme(None, Some("color-scheme: dark")));
    }

    #[test]
    fn same_class_set_except_ignores_only_listed_tokens() {
        assert!(same_class_set_except(
            Some("theme-light"),
            Some("theme-light -doc-hidden"),
            &["-doc-hidden"]
        ));
        assert!(same_class_set_except(
            None,
            Some("-doc-hidden"),
            &["-doc-hidden"]
        ));
        assert!(same_class_set_except(
            Some("a b v-morph-host"),
            Some("b a -doc-hidden v-morph-rel"),
            &["v-morph-host", "v-morph-live", "v-morph-rel", "-doc-hidden"]
        ));
        assert!(!same_class_set_except(
            Some("theme-light"),
            Some("theme-dark -doc-hidden"),
            &["-doc-hidden"]
        ));
    }
}
