//! Small owned wrappers over listeners, observers and element styles.

use js_sys::Array;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, convert::FromWasmAbi};
use web_sys::{
    AddEventListenerOptions, Document, Element, EventTarget, HtmlElement, IntersectionObserver,
    IntersectionObserverEntry, IntersectionObserverInit, MediaQueryList, MutationObserver,
    MutationObserverInit, MutationRecord, PointerEvent, ResizeObserver, ResizeObserverEntry,
    Window,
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

const THEME_ANCESTOR_ATTRS: &[&str] = &[
    "class",
    "data-mode",
    "data-theme",
    "data-palette",
    "data-contrast",
];

type ThemeCallback = std::rc::Rc<dyn Fn()>;

type ThemeAlive = std::rc::Rc<std::cell::Cell<bool>>;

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
    entries: std::rc::Rc<std::cell::RefCell<Vec<ThemeEntry>>>,
}

thread_local! {
    static THEME_POOL: std::cell::RefCell<Option<ThemePool>> = const { std::cell::RefCell::new(None) };
}

impl ThemePool {
    fn new() -> Self {
        let doc_root = root();
        let entries: std::rc::Rc<std::cell::RefCell<Vec<ThemeEntry>>> = std::rc::Rc::default();

        let subtree_observer = doc_root.as_ref().and_then(|doc_root| {
            let entries_cb = std::rc::Rc::clone(&entries);
            let observer = Mutations::new(move |records| {
                let mut changed: Vec<Element> = Vec::new();
                for record in records {
                    let Some(node) = record.target().and_then(|t| t.dyn_into::<Element>().ok())
                    else {
                        continue;
                    };
                    if !changed.contains(&node) {
                        changed.push(node);
                    }
                }
                if changed.is_empty() {
                    return;
                }
                let callbacks = {
                    let list = entries_cb.borrow();
                    list.iter()
                        .filter(|entry| {
                            changed
                                .iter()
                                .any(|t| *t == entry.host || t.contains(Some(&entry.host)))
                        })
                        .map(|entry| {
                            (
                                std::rc::Rc::clone(&entry.alive),
                                std::rc::Rc::clone(&entry.callback),
                            )
                        })
                        .collect()
                };
                dispatch_theme(callbacks);
            })?;
            observer.subtree_attributes(doc_root, THEME_ANCESTOR_ATTRS);
            Some(observer)
        });

        let style_observer = Mutations::new({
            let entries_cb = std::rc::Rc::clone(&entries);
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
                        if !revealing {
                            root_style_changed = true;
                        }
                    } else if !changed_hosts.contains(&node) {
                        changed_hosts.push(node);
                    }
                }
                if !root_style_changed && changed_hosts.is_empty() {
                    return;
                }
                let callbacks = {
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
                        .map(|entry| {
                            (
                                std::rc::Rc::clone(&entry.alive),
                                std::rc::Rc::clone(&entry.callback),
                            )
                        })
                        .collect()
                };
                dispatch_theme(callbacks);
            }
        });
        if let (Some(observer), Some(doc_root)) = (&style_observer, &doc_root) {
            observer.attributes(doc_root, &["style"]);
        }

        let event = window().map(|win| {
            let entries_cb = std::rc::Rc::clone(&entries);
            listen::<web_sys::Event>(&win, "cojeev:appearancechange", move |_| {
                let callbacks = {
                    let list = entries_cb.borrow();
                    list.iter()
                        .map(|entry| {
                            (
                                std::rc::Rc::clone(&entry.alive),
                                std::rc::Rc::clone(&entry.callback),
                            )
                        })
                        .collect()
                };
                dispatch_theme(callbacks);
            })
        });

        Self {
            doc_root,
            _subtree_observer: subtree_observer,
            style_observer,
            _event: event,
            entries,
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
/// tearing them down automatically when the last subscriber drops.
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
        let alive = std::rc::Rc::new(std::cell::Cell::new(true));
        let callback: ThemeCallback = std::rc::Rc::new(f);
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
                alive: std::rc::Rc::clone(&alive),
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
                if !entries.is_empty() && !host_still_watched {
                    state.sync_style_targets(&entries);
                }
                entries.is_empty()
            };
            if empty {
                *slot = None;
            }
        });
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

thread_local! {
    // The query stays live when the OS preference changes.
    static REDUCED_QUERY: Option<MediaQueryList> = media(REDUCED);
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

    /// Watches the named attributes of `target`.
    pub fn attributes(&self, target: &Element, names: &[&str]) {
        let options = MutationObserverInit::new();
        options.set_attributes(true);
        options.set_attribute_old_value(true);
        options.set_attribute_filter(
            &names
                .iter()
                .map(|n| JsValue::from_str(n))
                .collect::<Array>(),
        );
        let _ = self.observer.observe_with_options(target, &options);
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
        let options = MutationObserverInit::new();
        options.set_attributes(true);
        options.set_attribute_old_value(true);
        options.set_subtree(true);
        options.set_attribute_filter(
            &names
                .iter()
                .map(|n| JsValue::from_str(n))
                .collect::<Array>(),
        );
        let _ = self.observer.observe_with_options(target, &options);
    }

    /// Watches both direct children and the named attributes of `target`.
    pub fn attributes_and_children(&self, target: &Element, names: &[&str]) {
        let options = MutationObserverInit::new();
        options.set_attributes(true);
        options.set_attribute_old_value(true);
        options.set_attribute_filter(
            &names
                .iter()
                .map(|n| JsValue::from_str(n))
                .collect::<Array>(),
        );
        options.set_child_list(true);
        let _ = self.observer.observe_with_options(target, &options);
    }

    /// Watches everything inside `target`, and the named attributes on it and its descendants.
    pub fn subtree(&self, target: &Element, names: &[&str]) {
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        options.set_character_data(true);
        options.set_subtree(true);
        options.set_attributes(true);
        options.set_attribute_old_value(true);
        options.set_attribute_filter(
            &names
                .iter()
                .map(|n| JsValue::from_str(n))
                .collect::<Array>(),
        );
        let _ = self.observer.observe_with_options(target, &options);
    }
}

impl Drop for Mutations {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Reports size changes of its targets until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Resizes {
    observer: ResizeObserver,
    _closure: Closure<dyn FnMut(Array)>,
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

impl Resizes {
    /// `f` gets each target's content width and height.
    pub fn new(mut f: impl FnMut(Vec<(f64, f64)>) + 'static) -> Option<Self> {
        let closure = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
            let sizes = entries
                .iter()
                .filter_map(|e| e.dyn_into::<web_sys::ResizeObserverEntry>().ok());
            f(sizes
                .map(|e| (e.content_rect().width(), e.content_rect().height()))
                .collect());
        });
        let observer = ResizeObserver::new(closure.as_ref().unchecked_ref()).ok()?;
        Some(Self {
            observer,
            _closure: closure,
        })
    }

    /// `f` gets each target, its untransformed border-box width and its height.
    pub fn tracked(mut f: impl FnMut(Vec<(Element, f64, f64)>) + 'static) -> Option<Self> {
        let closure = Closure::<dyn FnMut(Array)>::new(move |entries: Array| {
            let sizes = entries
                .iter()
                .filter_map(|e| e.dyn_into::<web_sys::ResizeObserverEntry>().ok())
                .map(|e| {
                    let (width, height) = border_box_size(&e);
                    (e.target(), width, height)
                })
                .collect();
            f(sizes);
        });
        let observer = ResizeObserver::new(closure.as_ref().unchecked_ref()).ok()?;
        Some(Self {
            observer,
            _closure: closure,
        })
    }

    pub fn observe(&self, target: &Element) {
        self.observer.observe(target);
    }

    pub fn unobserve(&self, target: &Element) {
        self.observer.unobserve(target);
    }
}

impl Drop for Resizes {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

/// Reports whether an element is on screen until dropped.
///
/// Shares one `IntersectionObserver` per threshold across all active elements so pages with many
/// cards or icons do not allocate hundreds of independent browser observers.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Visibility {
    threshold_bits: u64,
    id: u64,
    target: Element,
}

type VisibilityCallback = std::rc::Rc<std::cell::RefCell<Box<dyn FnMut(bool)>>>;

struct VisibilityPoolEntry {
    observer: IntersectionObserver,
    _closure: Closure<dyn FnMut(Array)>,
    targets: std::rc::Rc<std::cell::RefCell<Vec<(u64, Element, VisibilityCallback)>>>,
}

impl Drop for VisibilityPoolEntry {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

thread_local! {
    static NEXT_WATCH_ID: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
    static VISIBILITY_POOL: std::cell::RefCell<Vec<(u64, VisibilityPoolEntry)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static ANCESTOR_POOL: std::cell::RefCell<Vec<(&'static [&'static str], AncestorPoolEntry)>> =
        const { std::cell::RefCell::new(Vec::new()) };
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
        let threshold_bits = threshold.to_bits();
        let id = next_watch_id();
        let cb: VisibilityCallback = std::rc::Rc::new(std::cell::RefCell::new(Box::new(f)));

        let ok = VISIBILITY_POOL.with(|pool| {
            let mut pool = pool.borrow_mut();
            let entry = if let Some((_, existing)) =
                pool.iter_mut().find(|(bits, _)| *bits == threshold_bits)
            {
                existing
            } else {
                let targets: std::rc::Rc<
                    std::cell::RefCell<Vec<(u64, Element, VisibilityCallback)>>,
                > = std::rc::Rc::default();
                let targets_cb = std::rc::Rc::clone(&targets);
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
                                    .map(move |(_, _, cb)| (std::rc::Rc::clone(cb), intersecting))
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
                let Ok(observer) = IntersectionObserver::new_with_options(
                    closure.as_ref().unchecked_ref(),
                    &options,
                ) else {
                    return false;
                };
                pool.push((
                    threshold_bits,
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
            threshold_bits,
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
            let Some(pos) = pool
                .iter()
                .position(|(bits, _)| *bits == self.threshold_bits)
            else {
                return;
            };
            let empty = {
                let entry = &pool[pos].1;
                let mut targets = entry.targets.borrow_mut();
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

type AncestorCallback = std::rc::Rc<std::cell::RefCell<Box<dyn FnMut()>>>;
type AncestorEntry = (u64, Element, Option<Element>, AncestorCallback);

struct AncestorPoolEntry {
    _observer: Mutations,
    entries: std::rc::Rc<std::cell::RefCell<Vec<AncestorEntry>>>,
}

/// Watches a set of attributes on `target`, its ancestors, and an optional associated element via
/// one shared document-level `MutationObserver` per attribute set.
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
        let cb: AncestorCallback = std::rc::Rc::new(std::cell::RefCell::new(Box::new(f)));
        let associated = associated.filter(|a| *a != *target);

        let ok = ANCESTOR_POOL.with(|pool| {
            let mut pool = pool.borrow_mut();
            let entry = if let Some((_, existing)) = pool.iter_mut().find(|(a, _)| *a == attrs) {
                existing
            } else {
                let entries: std::rc::Rc<std::cell::RefCell<Vec<AncestorEntry>>> =
                    std::rc::Rc::default();
                let entries_cb = std::rc::Rc::clone(&entries);
                let Some(observer) = Mutations::new(move |records| {
                    let mut changed: Vec<Element> = Vec::new();
                    for record in records {
                        let Some(node) = record.target().and_then(|t| t.dyn_into::<Element>().ok())
                        else {
                            continue;
                        };
                        if !changed.contains(&node) {
                            changed.push(node);
                        }
                    }
                    if changed.is_empty() {
                        return;
                    }
                    let callbacks: Vec<AncestorCallback> = {
                        let list = entries_cb.borrow();
                        list.iter()
                            .filter(|(_, el, assoc, _)| {
                                changed.iter().any(|t| {
                                    *t == *el
                                        || t.contains(Some(el))
                                        || assoc
                                            .as_ref()
                                            .is_some_and(|a| *t == *a || t.contains(Some(a)))
                                })
                            })
                            .map(|(_, _, _, cb)| std::rc::Rc::clone(cb))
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
                observer.subtree_attributes(&doc_root, attrs);
                pool.push((
                    attrs,
                    AncestorPoolEntry {
                        _observer: observer,
                        entries,
                    },
                ));
                let Some((_, created)) = pool.last_mut() else {
                    return false;
                };
                created
            };
            entry
                .entries
                .borrow_mut()
                .push((id, target.clone(), associated, cb));
            true
        });

        ok.then_some(Self { attrs, id })
    }
}

impl Drop for AncestorWatch {
    fn drop(&mut self) {
        let _ = ANCESTOR_POOL.try_with(|pool| {
            let Ok(mut pool) = pool.try_borrow_mut() else {
                return;
            };
            let Some(pos) = pool.iter().position(|(a, _)| *a == self.attrs) else {
                return;
            };
            let empty = {
                let mut entries = pool[pos].1.entries.borrow_mut();
                entries.retain(|(id, _, _, _)| *id != self.id);
                entries.is_empty()
            };
            if empty {
                pool.remove(pos);
            }
        });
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

impl StyleExt for HtmlElement {
    fn inline(&self, property: &str) -> String {
        self.style()
            .get_property_value(property)
            .unwrap_or_default()
    }
    fn style_to(&self, property: &str, value: &str) {
        let style = self.style();
        if style.get_property_value(property).unwrap_or_default() == value {
            return;
        }
        let _ = if value.is_empty() {
            style.remove_property(property).map(|_| ())
        } else {
            style.set_property(property, value)
        };
    }
}

impl StyleExt for web_sys::SvgElement {
    fn inline(&self, property: &str) -> String {
        self.style()
            .get_property_value(property)
            .unwrap_or_default()
    }
    fn style_to(&self, property: &str, value: &str) {
        let style = self.style();
        if style.get_property_value(property).unwrap_or_default() == value {
            return;
        }
        let _ = if value.is_empty() {
            style.remove_property(property).map(|_| ())
        } else {
            style.set_property(property, value)
        };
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
    let Some(promise) = document()
        .and_then(|doc| doc.fonts().ready().ok())
        .map(JsCast::unchecked_into::<js_sys::Promise>)
    else {
        return;
    };
    FONT_WAITERS.with(|state| {
        let mut waiters = state.waiters.borrow_mut();
        let was_empty = waiters.is_empty();
        waiters.push(Box::new(waiter));
        drop(waiters);
        if was_empty {
            let callback = state
                .callback
                .get_or_init(|| Closure::<dyn FnMut(JsValue)>::new(drain_font_waiters));
            let _ = promise.then(callback);
        }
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
