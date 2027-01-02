//! Morphing outlines. A host keeps its own box; the engine puts an SVG behind its content and
//! redraws the outline as the pointer, a press or focus bends it.
//!
//! The SVG is the host's first child and is unknown to Dioxus, which only ever addresses nodes it
//! created itself. A changed `class` attribute replaces the engine's marker classes, so a mutation
//! observer puts them back before the next paint. See decision D10 in `docs/PLAN.md`.

use super::{
    category::{self, Resolved},
    dom::{self, ElementExt, Listener, Mutations, Resizes},
    frame::wake_outlines,
    morph_paint::{self, Overlays, Rgb},
    store::{self, Subscription},
};
use crate::motion::{
    body::{AWAY, Body, Bounds, padding},
    geometry::{fixed, js_round, rim, write_path},
    settings::{
        MorphCategory, MorphConfig, MorphProfile, MotionMode, MotionSettings, Settings, Tier,
        TierName,
    },
    shapes,
};
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Element, Event, HtmlElement, KeyboardEvent, PointerEvent, SvgElement};

const MORPH_ISOLATE_SELECTOR: &str = r#"[data-morph-isolate]:not([data-morph-isolate="false"])"#;
const MORPH_DIAG: &str = "__ariadyneMorphDiag";

/// Classes the engine adds to a host.
pub(super) const MARKERS: [&str; 3] = ["v-morph-host", "v-morph-live", "v-morph-rel"];
const IGNORED_CLASSES: [&str; 4] = [MARKERS[0], MARKERS[1], MARKERS[2], "-doc-hidden"];
/// Attributes that change what a host looks like.
const STATE: [&str; 11] = [
    "aria-selected",
    "aria-current",
    "aria-pressed",
    "aria-checked",
    "aria-expanded",
    "disabled",
    "aria-disabled",
    "aria-busy",
    "data-state",
    "data-highlighted",
    "data-appearance",
];
/// Attributes that tune one host.
const TUNING: [&str; 14] = [
    "data-motion",
    "data-tier",
    "data-reach",
    "data-inside",
    "data-amp",
    "data-lobes",
    "data-depth",
    "data-asym",
    "data-spread",
    "data-r",
    "data-shape",
    "data-sw",
    "data-dash",
    "data-colors",
];

enum MutationScope<T> {
    Document,
    Isolated(T),
}

struct StructuralRecord<T> {
    scope: MutationScope<T>,
    added: u32,
    removed: u32,
}

#[derive(Debug, PartialEq, Eq)]
enum StructureInvalidation<T> {
    None,
    Document,
    Scoped(Vec<T>),
}

/// A move may remove and insert in different containers in the same observer delivery.
fn classify_structural_mutations<T: PartialEq>(
    records: impl IntoIterator<Item = StructuralRecord<T>>,
) -> StructureInvalidation<T> {
    let mut any_added = false;
    let mut any_removed = false;
    let mut document = false;
    let mut containers = Vec::new();
    for record in records {
        if record.added == 0 && record.removed == 0 {
            continue;
        }
        any_added |= record.added != 0;
        any_removed |= record.removed != 0;
        match record.scope {
            MutationScope::Document => document = true,
            MutationScope::Isolated(container) => {
                if !document && !containers.contains(&container) {
                    containers.push(container);
                }
            }
        }
        if document && any_added && any_removed {
            return StructureInvalidation::Document;
        }
    }
    if any_added && any_removed {
        StructureInvalidation::Scoped(containers)
    } else {
        StructureInvalidation::None
    }
}

struct Engine {
    hosts: RefCell<Vec<Weak<Host>>>,
    live_host_count: Cell<usize>,
    pressed_hosts: RefCell<Vec<Weak<Host>>>,
    pending_rebuilds: RefCell<Vec<Weak<Host>>>,
    rebuild_scheduled: Cell<bool>,
    rebuild_closure: OnceCell<Closure<dyn FnMut(JsValue)>>,
    refresh_pending: Cell<bool>,
    refresh_closure: OnceCell<Closure<dyn FnMut(JsValue)>>,
    pointer: Cell<(f64, f64)>,
    scroll_height_dirty: Cell<bool>,
    last_scroll_height: Cell<i32>,
    layout_epoch: Cell<u64>,
    scoped_invalidations: Cell<u64>,
    previous: Cell<Option<f64>>,
    environment: RefCell<Option<Environment>>,
}

fn should_compact_hosts(vec_len: usize, live_count: usize) -> bool {
    vec_len > 64 && vec_len >= live_count.saturating_mul(2)
}

impl Engine {
    fn compact_hosts(&self) {
        let mut hosts = self.hosts.borrow_mut();
        if should_compact_hosts(hosts.len(), self.live_host_count.get()) {
            hosts.retain(|host| host.strong_count() > 0);
        }
    }

    fn bump_document_layout_epoch(&self) {
        self.increment_layout_counter(&self.layout_epoch, "layoutEpoch");
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_document_layout_invalidation();
    }

    fn record_scoped_invalidation(&self) {
        self.increment_layout_counter(&self.scoped_invalidations, "scopedInvalidations");
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_scoped_layout_invalidation();
    }

    fn increment_layout_counter(&self, counter: &Cell<u64>, key: &str) {
        let next = counter.get() + 1;
        counter.set(next);
        if let Ok(environment) = self.environment.try_borrow()
            && let Some(env) = environment.as_ref()
        {
            set_diag_counter(&env.diag, key, next);
        }
    }
}

fn set_diag_counter(diag: &js_sys::Object, key: &str, value: u64) {
    let _ = js_sys::Reflect::set(diag, &key.into(), &JsValue::from_f64(value as f64));
}

struct Environment {
    diag: js_sys::Object,
    _listeners: Vec<Listener>,
    _root: Option<Mutations>,
    _structure: Option<Mutations>,
    _ancestors: Option<Mutations>,
    _reduced: dom::ReducedGuard,
    _visibility: dom::VisibilityChangeGuard,
    _settings: Option<Subscription>,
}

impl Drop for Environment {
    fn drop(&mut self) {
        if let Some(window) = dom::window() {
            let _ = js_sys::Reflect::delete_property(&window, &MORPH_DIAG.into());
        }
    }
}

thread_local! {
    static ENGINE: Engine = const {
        Engine {
            hosts: RefCell::new(Vec::new()),
            live_host_count: Cell::new(0),
            pressed_hosts: RefCell::new(Vec::new()),
            pending_rebuilds: RefCell::new(Vec::new()),
            rebuild_scheduled: Cell::new(false),
            rebuild_closure: OnceCell::new(),
            refresh_pending: Cell::new(false),
            refresh_closure: OnceCell::new(),
            pointer: Cell::new(AWAY),
            scroll_height_dirty: Cell::new(false),
            last_scroll_height: Cell::new(0),
            layout_epoch: Cell::new(0),
            scoped_invalidations: Cell::new(0),
            previous: Cell::new(None),
            environment: RefCell::new(None),
        }
    };
}

fn schedule_refresh() {
    ENGINE.with(|engine| {
        if engine.refresh_pending.replace(true) {
            return;
        }
        let cb = engine
            .refresh_closure
            .get_or_init(|| Closure::new(|_: JsValue| flush_refresh()));
        let _ = js_sys::Promise::resolve(&JsValue::UNDEFINED).then(cb);
    });
}

fn flush_refresh() {
    let active = ENGINE.with(|engine| {
        engine.refresh_pending.set(false);
        engine.environment.borrow().is_some()
    });
    if !active {
        return;
    }
    store::clear_root_token_cache();
    let list = hosts();
    sync_hosts(list.clone());
    let items: Vec<_> = list
        .into_iter()
        .filter(|host| !host.rebuild_queued.get())
        .filter_map(|host| {
            let live = host.live.borrow().clone()?;
            live.dirty.set(true);
            Some((host, live))
        })
        .collect();
    if !items.is_empty() {
        Live::repaint_batch(items);
    }
    wake_outlines();
}

/// Batches ancestor-triggered host rebuilds (e.g. removing `data-motion="off"` across multiple
/// settling parts) into one microtask pass: detach old decorations, read all computed styles and
/// boxes in a single layout pass, then write all SVGs and paths with zero interleaved reflows.
fn schedule_rebuild(host: &Rc<Host>) {
    if host.inactive() || host.rebuild_queued.replace(true) {
        return;
    }
    ENGINE.with(|engine| {
        engine
            .pending_rebuilds
            .borrow_mut()
            .push(Rc::downgrade(host));
        if engine.rebuild_scheduled.replace(true) {
            return;
        }
        let cb = engine
            .rebuild_closure
            .get_or_init(|| Closure::new(|_: JsValue| flush_rebuilds()));
        let _ = js_sys::Promise::resolve(&JsValue::UNDEFINED).then(cb);
    });
}

fn flush_rebuilds() {
    loop {
        let batch: Vec<Rc<Host>> = ENGINE.with(|engine| {
            let mut pending = engine.pending_rebuilds.borrow_mut();
            let hosts: Vec<_> = pending
                .drain(..)
                .filter_map(|w| w.upgrade())
                .filter(|host| host.rebuild_queued.replace(false))
                .collect();
            if hosts.is_empty() {
                engine.rebuild_scheduled.set(false);
            }
            hosts
        });
        if batch.is_empty() {
            return;
        }
        let prepared: Vec<_> = batch
            .into_iter()
            .filter_map(|host| {
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_host_rebuild();
                if host.live.borrow().is_some() || host.painted.borrow().is_some() {
                    host.detach_for_attach();
                }
                let Some(resolved) = host.resolve_for_attach() else {
                    host.finish_rebuild(None);
                    return None;
                };
                let saved_transition = freeze_transition_for_paint(&host.el);
                Some((host, resolved, saved_transition))
            })
            .collect();
        if prepared.is_empty() {
            continue;
        }
        let time = dom::now();
        let (pointer, layout_epoch) =
            ENGINE.with(|engine| (engine.pointer.get(), engine.layout_epoch.get()));
        let vp = viewport();
        let hidden = dom::hidden();
        let mut bg_cache: Vec<(Element, Option<String>)> = Vec::new();
        let prepared: Vec<_> = prepared
            .into_iter()
            .map(|(host, resolved, saved_transition)| {
                let prep = host.read_initial_for_attach(resolved, &mut bg_cache);
                (host, saved_transition, prep)
            })
            .collect();
        for (host, saved_transition, prep) in prepared {
            let corner = host.commit_attach(prep, time, pointer, layout_epoch, vp, hidden);
            restore_transition_after_paint(&host.el, saved_transition);
            host.finish_rebuild(corner);
        }
    }
}

fn hosts() -> Vec<Rc<Host>> {
    ENGINE.with(|engine| {
        engine.compact_hosts();
        engine
            .hosts
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .collect()
    })
}

fn release_pressed_hosts() {
    ENGINE.with(|engine| {
        let mut pressed = engine.pressed_hosts.borrow_mut();
        if pressed.is_empty() {
            return;
        }
        let mut released = false;
        for host in pressed.drain(..).filter_map(|weak| weak.upgrade()) {
            host.press_registered.set(false);
            if let Some(live) = host.live.borrow().as_ref() {
                released |= live.release(&host);
            } else if let Some(body) = host.body.borrow_mut().as_mut() {
                // A decoration disabled mid-press may reuse this body when enabled again.
                body.press.to = 0.0;
            }
        }
        drop(pressed);
        if released {
            wake_outlines();
        }
    });
}

/// Counts mounted hosts and those with a live decoration, for the opt-in metrics snapshot.
#[cfg(feature = "morph-metrics")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn host_counts() -> (usize, usize) {
    ENGINE.with(|engine| {
        let hosts = engine.hosts.borrow();
        let mut mounted = 0;
        let mut live = 0;
        for host in hosts.iter().filter_map(Weak::upgrade) {
            mounted += 1;
            if host.live.borrow().is_some() {
                live += 1;
            }
        }
        (mounted, live)
    })
}

/// Every host reads before any writes, so a frame costs one layout at most.
pub(super) fn tick(time: f64) -> bool {
    #[cfg(feature = "morph-metrics")]
    crate::motion::metrics::begin_tick();
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    let collect_start = dom::now();
    let live: Vec<_> = hosts()
        .into_iter()
        .filter_map(|host| {
            let live = host.live.borrow().clone()?;
            #[cfg(not(all(feature = "morph-metrics", target_arch = "wasm32")))]
            let connected = host.el.is_connected();
            #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
            let connected = false;
            Some((host, live, connected))
        })
        .collect();
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    let (live, collect_ms, connectivity_ms) = {
        // Split the fused collection pass only for profiling, keeping clocks out of the loop.
        let connectivity_start = dom::now();
        let mut live = live;
        for (host, _, connected) in &mut live {
            *connected = host.el.is_connected();
        }
        let connectivity_ms = dom::now() - connectivity_start;
        (live, connectivity_start - collect_start, connectivity_ms)
    };
    #[cfg(feature = "morph-metrics")]
    {
        crate::motion::metrics::add_live_visits(live.len());
        crate::motion::metrics::record_peak_live_hosts(live.len());
    }
    if live.is_empty() {
        // Match upstream `useMorph`: never advance `previous` while no live morph bodies exist,
        // otherwise the first frame of a later interaction jumps by a clamped 50ms.
        ENGINE.with(|engine| engine.previous.set(None));
        #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
        crate::motion::metrics::record_stages(collect_ms, connectivity_ms, 0.0, 0.0, 0.0);
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::finish_tick(false);
        return false;
    }
    let dt = ENGINE.with(|engine| {
        engine.previous.replace(Some(time)).map_or(0.0, |previous| {
            ((time - previous) / 1000.0).clamp(0.0, 0.05)
        })
    });
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    let filter_start = dom::now();
    let dirty: Vec<_> = live
        .iter()
        .filter(|(_, l, connected)| *connected && l.repaint_dirty.replace(false))
        .map(|(host, l, _)| (host.clone(), l.clone()))
        .collect();
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    let filter_ms = dom::now() - filter_start;
    if !dirty.is_empty() {
        Live::repaint_batch(dirty);
    }
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    let measure_start = dom::now();
    let (pointer, layout_epoch) = ENGINE.with(|engine| {
        if engine.scroll_height_dirty.replace(false) {
            let scroll_height = dom::root().map_or(0, |r| r.scroll_height());
            let prev = engine.last_scroll_height.replace(scroll_height);
            if prev != 0 && prev != scroll_height {
                engine.bump_document_layout_epoch();
            }
        }
        (engine.pointer.get(), engine.layout_epoch.get())
    });
    for (host, live, connected) in &live {
        if *connected {
            live.measure(host, time, pointer, layout_epoch);
        } else {
            host.radius.set(None);
            live.measured.set(None);
        }
    }
    let viewport = viewport();
    let hidden = dom::hidden();
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    let draw_start = dom::now();
    let active = live.iter().fold(false, |active, (host, live, connected)| {
        if *connected {
            live.draw(host, time, dt, pointer, viewport, hidden) || active
        } else {
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_host_frame(false, false);
            active
        }
    });
    #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
    crate::motion::metrics::record_stages(
        collect_ms,
        connectivity_ms,
        filter_ms,
        draw_start - measure_start,
        dom::now() - draw_start,
    );
    #[cfg(feature = "morph-metrics")]
    crate::motion::metrics::finish_tick(active);
    active
}

/// Follows the pointer, the viewport and the theme while any host is mounted.
fn watch_page() -> Option<Environment> {
    let (window, document, root) = (dom::window()?, dom::document()?, dom::root()?);
    let sync = || sync_hosts(hosts());
    let layout = |_: Event| {
        ENGINE.with(|engine| engine.scroll_height_dirty.set(true));
        for live in hosts().iter().filter_map(|host| host.live.borrow().clone()) {
            live.invalidate_size();
        }
        wake_outlines();
    };
    let scroll = |e: Event| {
        let scope = e
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|el| el.within(MORPH_ISOLATE_SELECTOR));
        let mut invalidated = false;
        for host in hosts() {
            if scope.as_ref().is_none_or(|c| c.contains(Some(&host.el)))
                && let Some(live) = host.live.borrow().clone()
            {
                live.invalidate_scroll();
                invalidated = true;
            }
        }
        if scope.is_none() || invalidated {
            wake_outlines();
        }
    };
    // The travelling surface keeps its timing on the root's style, which no outline depends on.
    let probe: HtmlElement = document.create_element("span").ok()?.dyn_into().ok()?;
    let without_flow = move |text: Option<String>| {
        let style = probe.style();
        style.set_css_text(&text.unwrap_or_default());
        let names: Vec<_> = (0..style.length())
            .map(|i| style.item(i))
            .filter(|name| name.starts_with("--flow-") || name.starts_with("--v-theme-"))
            .collect();
        for name in names {
            let _ = style.remove_property(&name);
        }
        style.css_text()
    };
    let observed = root.clone();
    let mutations = Mutations::new(move |records| {
        let (styles, others): (Vec<_>, Vec<_>) = records
            .iter()
            .partition(|r| r.attribute_name().as_deref() == Some("style"));
        if !styles.is_empty() && !observed.has_attribute("data-theme-reveal") {
            let next = without_flow(observed.get_attribute("style"));
            if styles
                .iter()
                .any(|record| without_flow(record.old_value()) != next)
            {
                sync();
            }
        }
        if !others.is_empty() {
            schedule_refresh();
        }
    });
    if let Some(mutations) = &mutations {
        mutations.attributes(&root, &["data-mode", "data-skin", "style"]);
    }
    // Reordering equal-size siblings can move a resting host without a resize,
    // scroll or change in document height. A move removes and inserts nodes in
    // the same delivery. Invalidate once for the next read pass, without waking
    // an idle clock or polling every distant host on every pointer move.
    let structure = Mutations::new(|records| {
        let saw_change = Cell::new(false);
        let records = records.into_iter().filter_map(|r| {
            let target = r
                .target()
                .and_then(|node| match node.dyn_into::<Element>() {
                    Ok(el) => Some(el),
                    Err(node) => node.parent_element(),
                })?;
            // Detached targets (e.g. a removed row's `Live::drop` removing its `svg.v-morph`)
            // cannot resolve `[data-morph-isolate]` ancestors or move any connected host.
            if !target.is_connected() {
                return None;
            }
            let added = r.added_nodes().length();
            let removed = r.removed_nodes().length();
            if added > 0 || removed > 0 {
                saw_change.set(true);
            }
            let scope = target
                .within(MORPH_ISOLATE_SELECTOR)
                .map_or(MutationScope::Document, MutationScope::Isolated);
            Some(StructuralRecord {
                scope,
                added,
                removed,
            })
        });
        let invalidation = classify_structural_mutations(records);
        if saw_change.get() {
            ENGINE.with(|engine| engine.scroll_height_dirty.set(true));
        }
        match invalidation {
            StructureInvalidation::None => {}
            StructureInvalidation::Document => ENGINE.with(Engine::bump_document_layout_epoch),
            StructureInvalidation::Scoped(containers) => {
                ENGINE.with(Engine::record_scoped_invalidation);
                for host in hosts() {
                    if containers.iter().any(|c| c.contains(Some(&host.el)))
                        && let Some(live) = host.live.borrow().clone()
                    {
                        live.invalidate_scoped_layout();
                    }
                }
            }
        }
    });
    if let Some(observer) = &structure {
        observer.descendant_lists(&root);
    }
    // Single document-level observer for ancestor `data-motion`, `hidden`, `data-morph`,
    // `data-appearance`, and non-marker `class` changes so inactive hosts do not register
    // thousands of per-ancestor MutationObservers.
    let ancestors = Mutations::new(|records| {
        let mut rebuild_targets: Vec<Element> = Vec::new();
        let mut morph_targets: Vec<Element> = Vec::new();
        let mut sync_targets: Vec<Element> = Vec::new();
        for record in &records {
            let Some(target) = record.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                continue;
            };
            let attr = record.attribute_name();
            if attr.as_deref() != Some("data-morph") && target.child_element_count() == 0 {
                continue;
            }
            match attr.as_deref() {
                Some("data-morph") => {
                    if record.old_value() != target.get_attribute("data-morph")
                        && !morph_targets.contains(&target)
                    {
                        morph_targets.push(target);
                    }
                }
                Some("data-motion" | "hidden") => {
                    if !rebuild_targets.contains(&target) {
                        rebuild_targets.push(target);
                    }
                }
                Some("data-appearance") => {
                    if !sync_targets.contains(&target) {
                        sync_targets.push(target);
                    }
                }
                Some("class") => {
                    let old = record.old_value();
                    let new = target.get_attribute("class");
                    if !same_class_set_except_markers(old.as_deref(), new.as_deref())
                        && !sync_targets.contains(&target)
                    {
                        sync_targets.push(target);
                    }
                }
                _ => {}
            }
        }
        if rebuild_targets.is_empty() && morph_targets.is_empty() && sync_targets.is_empty() {
            return;
        }
        let mut to_sync = Vec::new();
        for host in hosts() {
            let host_el: &Element = host.el.as_ref();
            if morph_targets.iter().any(|t| {
                (*t == *host_el && host.live.borrow().is_none())
                    || (*t != *host_el && t.contains(Some(host_el)))
            }) || rebuild_targets
                .iter()
                .any(|t| *t != *host_el && t.contains(Some(host_el)))
            {
                schedule_rebuild(&host);
            } else if sync_targets
                .iter()
                .any(|t| *t != *host_el && t.contains(Some(host_el)))
            {
                to_sync.push(host);
            }
        }
        if !to_sync.is_empty() {
            sync_hosts(to_sync);
        }
    });
    if let Some(observer) = &ancestors {
        observer.subtree_attributes(
            &root,
            &[
                "data-motion",
                "hidden",
                "class",
                "data-appearance",
                "data-morph",
            ],
        );
    }
    let reduced = dom::on_reduced_shared(move || {
        for host in hosts() {
            schedule_rebuild(&host);
        }
    });
    let visibility = dom::on_visibility_change(|| {
        if !dom::hidden() {
            ENGINE.with(|engine| engine.previous.set(Some(dom::now())));
            wake_outlines();
        }
    });
    let settings = Some(store::subscribe(retune_hosts));
    let point = |at: (f64, f64)| {
        ENGINE.with(|engine| {
            engine.pointer.set(at);
        });
        wake_outlines();
    };
    let listeners = vec![
        dom::listen(&window, "v-theme", move |_: Event| schedule_refresh()),
        dom::listen(&window, "v-palette", move |_: Event| schedule_refresh()),
        dom::listen(&window, "load", move |_: Event| schedule_refresh()),
        dom::capture(&document, "load", move |e: Event| {
            if e.target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .is_some_and(|el| el.tag_name().eq_ignore_ascii_case("LINK"))
            {
                schedule_refresh();
            }
        }),
        dom::listen(&document, "pointermove", move |e: PointerEvent| {
            point(dom::position(&e))
        }),
        dom::listen(&document, "pointerleave", move |_: Event| point(AWAY)),
        dom::listen(&document, "pointerup", |_: Event| release_pressed_hosts()),
        dom::listen(&window, "resize", layout),
        dom::capture(&window, "scroll", scroll),
    ];
    let diag = js_sys::Object::new();
    ENGINE.with(|engine| {
        set_diag_counter(&diag, "layoutEpoch", engine.layout_epoch.get());
        set_diag_counter(
            &diag,
            "scopedInvalidations",
            engine.scoped_invalidations.get(),
        );
    });
    let _ = js_sys::Reflect::set(&window, &MORPH_DIAG.into(), &diag);
    Some(Environment {
        diag,
        _listeners: listeners,
        _root: mutations,
        _structure: structure,
        _ancestors: ancestors,
        _reduced: reduced,
        _visibility: visibility,
        _settings: settings,
    })
}

/// Repeatable outlines when the document has `data-seed`; otherwise every body is its own.
fn seed(el: &Element) -> f64 {
    let Some(root) = dom::root() else { return 0.0 };
    let Some(seed) = root
        .dataset()
        .get("seed")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
    else {
        return js_sys::Math::random() * 100.0;
    };
    let mut key = String::new();
    let mut node = Some(el.clone());
    while let Some(current) = node.filter(|node| **node != **root) {
        let index = std::iter::successors(
            current.previous_element_sibling(),
            Element::previous_element_sibling,
        )
        .filter(|sibling| {
            !sibling.is("svg.v-morph,#v-morph-defs,.v-glide__pill,.v-glide__hover,.v-glide__trail")
        })
        .count();
        key = format!("{}{index}/{key}", current.tag_name());
        node = current.parent_element();
    }
    let hash = format!("{key}#{seed}")
        .bytes()
        .fold(2_166_136_261_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(16_777_619)
        });
    f64::from(hash % 100_000) / 1000.0
}

fn clear(color: &str) -> bool {
    let trimmed = color.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("transparent")
        || trimmed.eq_ignore_ascii_case("none")
    {
        return true;
    }
    crate::motion::parse_css_alpha(trimmed).is_some_and(|a| a <= 0.0)
}

/// Temporarily disables CSS transitions while sampling a host's authored background endpoint so
/// state/variant swaps (e.g. `ButtonVariant::Default` <-> `Secondary`) never freeze an in-flight
/// transition color into `--mfill`. Sidebar width/padding transitions are preserved.
fn freeze_transition_for_paint(el: &HtmlElement) -> Option<(String, String)> {
    if el.get_attribute("data-slot").as_deref() == Some("sidebar") {
        return None;
    }
    let style = el.style();
    let saved = if style.length() == 0 {
        (String::new(), String::new())
    } else {
        (
            style
                .get_property_value("transition-property")
                .unwrap_or_default(),
            style.get_property_priority("transition-property"),
        )
    };
    #[cfg(feature = "morph-metrics")]
    if saved.0 != "none" || saved.1 != "important" {
        crate::motion::metrics::record_layout_write();
    }
    let _ = style.set_property_with_priority("transition-property", "none", "important");
    Some(saved)
}

fn restore_transition_after_paint(el: &HtmlElement, saved: Option<(String, String)>) {
    let Some((transition, priority)) = saved else {
        return;
    };
    let style = el.style();
    #[cfg(feature = "morph-metrics")]
    crate::motion::metrics::record_layout_write();
    if transition.is_empty() {
        let _ = style.remove_property("transition-property");
    } else {
        let _ = style.set_property_with_priority("transition-property", &transition, &priority);
    }
}

fn computed_style(el: &HtmlElement) -> Option<web_sys::CssStyleDeclaration> {
    #[cfg(feature = "morph-metrics")]
    crate::motion::metrics::record_style_or_box_read();
    dom::computed_style(el.as_ref())
}

fn property(style: Option<&web_sys::CssStyleDeclaration>, name: &str) -> String {
    style
        .and_then(|style| style.get_property_value(name).ok())
        .unwrap_or_default()
}

fn scrollable(style: Option<&web_sys::CssStyleDeclaration>) -> bool {
    ["overflow-x", "overflow-y"].into_iter().any(|axis| {
        let overflow = property(style, axis);
        overflow.contains("auto") || overflow.contains("scroll")
    })
}

fn viewport() -> (f64, f64) {
    dom::window().map_or((f64::INFINITY, f64::INFINITY), |window| {
        let width = window
            .inner_width()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(f64::INFINITY);
        let height = window
            .inner_height()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(f64::INFINITY);
        (width, height)
    })
}

fn is_relevant_style_property(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let animation = [
        "--glide-",
        "--trail-",
        "--hov-",
        "--flow-",
        "--presence-",
        "--radix-",
    ]
    .iter()
    .any(|prefix| lower.starts_with(prefix));
    let animated = [
        "--mpad",
        "--select-anchor-width",
        "opacity",
        "scale",
        "translate",
        "transform",
        "transform-origin",
        "will-change",
        "transition-property",
        "pointer-events",
        "outline",
    ]
    .contains(&lower.as_str());
    !animation && !animated
}

/// Inline style properties that can change a host's signature or painted colours, ignoring
/// properties the motion engine animates itself.
fn relevant_style_text(el: &HtmlElement) -> String {
    let raw = el.get_attribute("style");
    dom::parse_style_declarations(raw.as_deref())
        .into_iter()
        .filter(|(name, _)| is_relevant_style_property(name))
        .map(|(name, value)| format!("{name}:{value};"))
        .collect()
}

/// Whether two class attributes carry the same classes once morph marker classes and
/// `-doc-hidden` are ignored.
pub(super) fn same_class_set_except_markers(old: Option<&str>, new: Option<&str>) -> bool {
    dom::same_class_set_except(old, new, &IGNORED_CLASSES)
}

fn surface_fill_from_color(background: &str) -> &'static str {
    let channels: Vec<f64> = background
        .strip_prefix("rgb")
        .map(|rest| {
            rest.trim_start_matches(['a', '('])
                .split([',', ' ', ')'])
                .filter_map(|n| n.parse().ok())
                .take(3)
                .collect()
        })
        .unwrap_or_default();
    let [r, g, b] = <[f64; 3]>::try_from(channels)
        .unwrap_or([255.0; 3])
        .map(|n| {
            let v = n / 255.0;
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        });
    if 0.2126 * r + 0.7152 * g + 0.0722 * b < 0.18 {
        "rgba(251,244,230,.14)"
    } else {
        "var(--v-beige)"
    }
}

/// A quiet fill for a host that has none, chosen by the brightness of what lies behind it.
fn surface_fill_cached(el: &Element, cache: &mut Vec<(Element, Option<String>)>) -> &'static str {
    let mut background = String::new();
    for parent in el.ancestors() {
        let cached = cache
            .iter()
            .find(|(known, _)| *known == parent)
            .map(|(_, color)| color.clone());
        let color = match cached {
            Some(color) => color,
            None => {
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_style_or_box_read();
                let raw = dom::computed_style(&parent)
                    .and_then(|s| s.get_property_value("background-color").ok())
                    .unwrap_or_default();
                let stored = (!clear(&raw)).then_some(raw);
                cache.push((parent, stored.clone()));
                stored
            }
        };
        if let Some(color) = color {
            background = color;
            break;
        }
    }
    surface_fill_from_color(&background)
}

/// A host's own silhouette, or `None` if there is no shape of that name.
fn shape(name: &str, w: f64, h: f64, step: f64) -> Option<crate::motion::geometry::Rim> {
    let shape = shapes::find(name)?;
    let raw = shape.points().or_else(|| {
        let path: web_sys::SvgPathElement =
            dom::svg("path", &[("d", &shape.path())])?.dyn_into().ok()?;
        let length = f64::from(path.get_total_length());
        let at = |i: usize| {
            path.get_point_at_length((length * i as f64 / shapes::RAW as f64) as f32)
                .ok()
        };
        (0..shapes::RAW)
            .map(|i| at(i).map(|p| (f64::from(p.x()), f64::from(p.y()))))
            .collect()
    })?;
    Some(shapes::fit(&raw, w, h, step))
}

fn signature_with_paint(
    el: &HtmlElement,
    mut structural: Vec<Option<String>>,
    paint: [&str; 2],
) -> String {
    structural.extend(STATE.iter().map(|name| el.get_attribute(name)));
    structural.extend(paint.into_iter().map(|value| Some(value.to_string())));
    format!("{structural:?}")
}

fn signature(el: &HtmlElement, structural: Vec<Option<String>>) -> String {
    let style = el.style();
    if style.length() == 0 {
        return signature_with_paint(el, structural, ["", ""]);
    }
    let fill = style.get_property_value("--mfill").unwrap_or_default();
    let stroke = style.get_property_value("--mstroke").unwrap_or_default();
    signature_with_paint(el, structural, [&fill, &stroke])
}

/// Switches off everything that moves by itself.
fn at_rest(mut cfg: MorphConfig, still: bool) -> MorphConfig {
    if still {
        (
            cfg.rest,
            cfg.reach,
            cfg.merge,
            cfg.hold,
            cfg.jiggle_on,
            cfg.press,
        ) = (false, false, false, false, false, false);
    }
    cfg
}

/// Values read once on attach before mutating the DOM so mount/rebuild does not force a
/// synchronous layout reflow after inserting `svg.v-morph`.
struct InitialStyle {
    corner: String,
    static_position: bool,
    mfill: String,
    fill: Option<(String, String)>,
    fallback_fill: Option<&'static str>,
    bounds: Bounds,
    offset_w: i32,
    offset_h: i32,
}

struct PreparedAttach {
    resolved: Resolved,
    settings: Rc<Settings>,
    initial: InitialStyle,
    active: Option<HtmlElement>,
}

/// A mounted element that may morph. Dropping it restores the element.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Host {
    el: HtmlElement,
    category: MorphCategory,
    live: RefCell<Option<Rc<Live>>>,
    press_registered: Cell<bool>,
    rebuild_queued: Cell<bool>,
    /// Kept across rebuilds, so a class change does not restart the motion.
    body: RefCell<Option<Body>>,
    signature: RefCell<String>,
    /// Structural signature without state attributes or paint overrides for in-place repaints.
    structural_sig: RefCell<String>,
    /// Last inline style observed by the host observers, ignoring animated properties.
    relevant_style: RefCell<String>,
    /// The fill and stroke last painted, to notice when the component sets its own.
    painted: RefCell<Option<[String; 2]>>,
    /// The corner found when an automatic host was first decorated. It holds while the box shrinks.
    radius: Cell<Option<f64>>,
    corner: RefCell<String>,
    settings: RefCell<Rc<Settings>>,
    guards: RefCell<Guards>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WatchMode {
    DormantLight,
    DormantShadow,
    Full,
}

#[derive(Default)]
struct Guards {
    attributes: Option<Mutations>,
    watch_mode: Option<WatchMode>,
}

/// Lets an element morph for as long as the host is kept.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(el: HtmlElement, category: MorphCategory) -> Rc<Host> {
    let host = Rc::new(Host {
        el,
        category,
        live: RefCell::default(),
        press_registered: Cell::new(false),
        rebuild_queued: Cell::new(false),
        body: RefCell::default(),
        signature: RefCell::default(),
        structural_sig: RefCell::default(),
        relevant_style: RefCell::default(),
        painted: RefCell::default(),
        radius: Cell::default(),
        corner: RefCell::default(),
        settings: RefCell::new(store::settings()),
        guards: RefCell::default(),
    });
    ENGINE.with(|engine| {
        engine.compact_hosts();
        engine.live_host_count.set(engine.live_host_count.get() + 1);
        engine.hosts.borrow_mut().push(Rc::downgrade(&host));
        if engine.environment.borrow().is_none() {
            engine.environment.replace(watch_page());
        }
    });
    schedule_rebuild(&host);
    host.update_watch();
    host
}

enum SyncAction {
    Repair(Rc<Host>),
    Repaint {
        host: Rc<Host>,
        live: Rc<Live>,
        signature: String,
    },
    Rebuild(Rc<Host>),
}

/// Read-then-write sync across one or more hosts so ancestor/page notifications never interleave
/// computed-style reads with SVG/class repairs.
fn sync_hosts(list: Vec<Rc<Host>>) {
    let mut actions = Vec::with_capacity(list.len());
    for host in list {
        if !host.update_watch() {
            continue;
        }
        host.relevant_style.replace(relevant_style_text(&host.el));
        let (corner, style) = if host.live.borrow().is_some() {
            let style = computed_style(&host.el);
            let corner = property(style.as_ref(), "border-top-left-radius");
            (corner, style)
        } else {
            (host.corner.borrow().clone(), None)
        };
        let next_sig = host.sign_with_corner(&corner);
        if next_sig == *host.signature.borrow() {
            actions.push(SyncAction::Repair(host));
            continue;
        }
        let existing_live = host.live.borrow().clone();
        if let Some(live) = existing_live {
            let auto = (!live.resolved.explicit).then_some(live.resolved.mode);
            let next_structural = format!("{:?}", host.structural_inputs(&corner));
            let settings = store::settings();
            let same_motion = settings.motion == host.settings.borrow().motion;
            if next_structural == *host.structural_sig.borrow()
                && same_motion
                && category::candidate(&host.el, host.category, &settings.motion, auto)
                    == Some(live.resolved)
                && !scrollable(style.as_ref())
            {
                actions.push(SyncAction::Repaint {
                    host,
                    live,
                    signature: next_sig,
                });
                continue;
            }
        }
        actions.push(SyncAction::Rebuild(host));
    }
    for action in actions {
        match action {
            SyncAction::Repair(host) => host.repair(),
            SyncAction::Repaint {
                host,
                live,
                signature,
            } => {
                live.repair(&host);
                live.schedule_repaint();
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_host_in_place_repaint();
                host.signature.replace(signature);
            }
            SyncAction::Rebuild(host) => schedule_rebuild(&host),
        }
    }
}

/// Batches profile/motion setting updates across all mounted hosts: schedules rebuilds for hosts
/// whose mode/category flipped, and runs one Read→Write pass for live retuned hosts.
fn retune_hosts() {
    let next = store::settings();
    let switched = |category: MorphCategory, a: &MotionSettings, b: &MotionSettings| {
        a.mode != b.mode || a.category(category) != b.category(category)
    };
    let mut retuned = Vec::new();
    for host in hosts() {
        let previous = host.settings.replace(next.clone());
        if previous.motion == next.motion && previous.profile == next.profile {
            continue;
        }
        if switched(host.category, &previous.motion, &next.motion) {
            schedule_rebuild(&host);
        } else {
            let live = host.live.borrow().clone();
            if let Some(live) = live {
                if live.retune_prepare(&host, &next.profile) {
                    retuned.push((host, live));
                } else {
                    host.finish_rebuild(None);
                }
            } else {
                schedule_rebuild(&host);
            }
        }
    }
    if retuned.is_empty() {
        return;
    }
    let time = dom::now();
    let (pointer, layout_epoch) =
        ENGINE.with(|engine| (engine.pointer.get(), engine.layout_epoch.get()));
    let connected: Vec<_> = retuned
        .into_iter()
        .filter_map(|(host, live)| {
            if host.el.is_connected() {
                live.measure(&host, time, pointer, layout_epoch);
                Some((host, live))
            } else {
                host.radius.set(None);
                live.measured.set(None);
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_host_frame(false, false);
                host.finish_rebuild(None);
                None
            }
        })
        .collect();
    if connected.is_empty() {
        return;
    }
    let vp = viewport();
    let hidden = dom::hidden();
    let mut active = false;
    for (host, live) in &connected {
        active = live.draw(host, time, 0.0, pointer, vp, hidden) || active;
    }
    for (host, _) in &connected {
        host.finish_rebuild(None);
    }
    if active {
        wake_outlines();
    }
}

impl Host {
    fn make_attributes_observer(self: &Rc<Self>) -> Option<Mutations> {
        let attributes_host = Rc::downgrade(self);
        Mutations::new(move |records| {
            let Some(host) = attributes_host.upgrade() else {
                return;
            };
            let mut saw_child_list = false;
            let mut saw_non_style_attr = false;
            let mut saw_style_attr = false;
            for record in &records {
                if record.type_() == "childList" {
                    saw_child_list = true;
                } else if record.attribute_name().as_deref() == Some("style") {
                    saw_style_attr = true;
                } else {
                    saw_non_style_attr = true;
                }
            }
            let style_changed =
                saw_style_attr && relevant_style_text(&host.el) != *host.relevant_style.borrow();
            if style_changed && let Some(live) = host.live.borrow().as_ref() {
                live.host_style.borrow_mut().clear();
            }
            if saw_non_style_attr || style_changed {
                host.sync();
            } else if saw_child_list {
                host.repair();
            }
        })
    }

    // Dormant light-DOM hosts piggyback on `watch_page()`'s document `data-morph` observer so
    // inactive controls allocate zero per-host MutationObservers.
    fn update_watch(self: &Rc<Self>) -> bool {
        let full = !self.inactive();
        let mode = if full {
            WatchMode::Full
        } else if dom::root().is_some_and(|root| root.contains(Some(self.el.as_ref()))) {
            WatchMode::DormantLight
        } else {
            WatchMode::DormantShadow
        };
        let mut guards = self.guards.borrow_mut();
        if guards.watch_mode.replace(mode) != Some(mode) {
            match mode {
                WatchMode::DormantLight => {
                    guards.attributes = None;
                }
                WatchMode::DormantShadow => {
                    if guards.attributes.is_none() {
                        guards.attributes = self.make_attributes_observer();
                    }
                    if let Some(attributes) = &guards.attributes {
                        attributes.attributes(&self.el, &["data-morph"]);
                    }
                }
                WatchMode::Full => {
                    if guards.attributes.is_none() {
                        guards.attributes = self.make_attributes_observer();
                    }
                    if let Some(attributes) = &guards.attributes {
                        let names: Vec<_> = ["class", "style", "data-morph"]
                            .into_iter()
                            .chain(TUNING)
                            .chain(STATE)
                            .collect();
                        attributes.attributes_and_children(&self.el, &names);
                    }
                }
            }
        }
        full
    }

    /// Excludes state and paint so a changed selection can repaint the existing outline.
    fn structural_inputs(&self, corner: &str) -> Vec<Option<String>> {
        let mut parts = Vec::with_capacity(TUNING.len() + STATE.len() + 5);
        parts.push(Some(corner.to_string()));
        parts.push(Some(
            self.el
                .class_name()
                .split_ascii_whitespace()
                .filter(|c| !MARKERS.contains(c))
                .collect::<Vec<_>>()
                .join(" "),
        ));
        parts.extend(TUNING.iter().map(|name| self.el.get_attribute(name)));
        let live = self.live.borrow();
        let auto = live
            .as_ref()
            .filter(|live| !live.resolved.explicit)
            .map(|live| live.resolved.mode);
        parts.push(
            self.el
                .get_attribute("data-morph")
                .filter(|mode| Some(mode.as_str()) != auto),
        );
        parts
    }

    fn sign_with_corner(&self, corner: &str) -> String {
        signature(&self.el, self.structural_inputs(corner))
    }

    /// Keep watching for explicit requests and settings changes without building a signature.
    fn inactive(&self) -> bool {
        let settings = store::settings();
        self.live.borrow().is_none()
            && (settings.motion.mode == MotionMode::Off || !settings.motion.category(self.category))
            && self.el.get_attribute("data-morph").is_none()
    }

    /// Rebuilds the body if the element looks different, repaints in place on state-only changes,
    /// and otherwise only restores the markers.
    fn sync(self: &Rc<Self>) {
        sync_hosts(vec![Rc::clone(self)]);
    }

    fn repair(self: &Rc<Self>) {
        if let Some(live) = self.live.borrow().clone() {
            live.repair(self);
        }
    }

    fn finish_rebuild(self: &Rc<Self>, corner: Option<String>) {
        self.relevant_style.replace(relevant_style_text(&self.el));
        let corner = corner.unwrap_or_else(|| self.corner.borrow().clone());
        let parts = self.structural_inputs(&corner);
        self.structural_sig.replace(format!("{parts:?}"));
        let sig = if self.live.borrow().is_some()
            && let Some([fill, stroke]) = self.painted.borrow().as_ref()
        {
            signature_with_paint(&self.el, parts, [fill.as_str(), stroke.as_str()])
        } else {
            signature(&self.el, parts)
        };
        self.signature.replace(sig);
        self.update_watch();
    }

    fn detach_for_attach(&self) {
        let el = &self.el;
        // Values the component wrote over ours survive the rebuild.
        let style = el.style();
        let empty = style.length() == 0;
        let paint = ["--mfill", "--mstroke"].map(|name| {
            let value = if empty {
                String::new()
            } else {
                style.get_property_value(name).unwrap_or_default()
            };
            (name, value)
        });
        let painted = self.painted.take();
        drop(self.live.take());
        if let Some(painted) = painted {
            for ((name, value), painted) in paint.iter().zip(painted) {
                if *value != painted {
                    dom::set_style_prop(&style, name, value);
                }
            }
        }
    }

    fn resolve_for_attach(&self) -> Option<Resolved> {
        let settings = store::settings();
        let resolved = category::candidate(&self.el, self.category, &settings.motion, None);
        self.settings.replace(settings);
        if resolved.is_none() {
            self.radius.set(None);
        }
        resolved
    }

    fn read_initial_for_attach(
        &self,
        resolved: Resolved,
        bg_cache: &mut Vec<(Element, Option<String>)>,
    ) -> Option<PreparedAttach> {
        let el = &self.el;
        let style = computed_style(el);
        if scrollable(style.as_ref()) {
            self.radius.set(None);
            return None;
        }
        let corner = property(style.as_ref(), "border-top-left-radius");
        if self.corner.replace(corner.clone()) != corner {
            self.radius.set(None);
        }
        let connected = el.is_connected();
        let (bounds, offset_w, offset_h) = if connected {
            #[cfg(feature = "morph-metrics")]
            {
                crate::motion::metrics::record_rect_read();
                crate::motion::metrics::record_style_or_box_read();
                crate::motion::metrics::record_style_or_box_read();
            }
            let rect = el.get_bounding_client_rect();
            (
                Bounds {
                    left: rect.left(),
                    top: rect.top(),
                    width: rect.width(),
                    height: rect.height(),
                },
                el.offset_width(),
                el.offset_height(),
            )
        } else {
            (Bounds::default(), 0, 0)
        };
        let mfill = if resolved.mode != "stroke" {
            property(style.as_ref(), "--mfill")
        } else {
            String::new()
        };
        let fill = (!resolved.explicit && resolved.mode != "stroke")
            .then(|| (property(style.as_ref(), "background-color"), mfill.clone()));
        let fallback_fill = if let Some((background, sheet)) = &fill
            && clear(background)
            && {
                let inline = el.style();
                inline.length() == 0
                    || inline
                        .get_property_value("--mfill")
                        .unwrap_or_default()
                        .is_empty()
            }
            && sheet.trim().is_empty()
        {
            Some(surface_fill_cached(el.as_ref(), bg_cache))
        } else {
            None
        };
        let initial = InitialStyle {
            corner,
            static_position: property(style.as_ref(), "position") == "static",
            fill,
            fallback_fill,
            mfill,
            bounds,
            offset_w,
            offset_h,
        };
        let active = dom::document()
            .and_then(|d| d.active_element())
            .and_then(|a| a.dyn_into::<HtmlElement>().ok())
            .filter(|active| el.contains(Some(active)));
        Some(PreparedAttach {
            resolved,
            settings: self.settings.borrow().clone(),
            initial,
            active,
        })
    }

    fn commit_attach(
        self: &Rc<Self>,
        prepared: Option<PreparedAttach>,
        time: f64,
        pointer: (f64, f64),
        layout_epoch: u64,
        vp: (f64, f64),
        hidden: bool,
    ) -> Option<String> {
        let PreparedAttach {
            resolved,
            settings,
            initial,
            active,
        } = prepared?;
        let corner = initial.corner.clone();
        let live = Live::new(self, resolved, &settings, &initial);
        if let Some(live) = live {
            self.live.replace(Some(live.clone()));
            if let Some(active) = active
                && dom::document().and_then(|d| d.active_element()).as_ref() != Some(&*active)
            {
                let options = web_sys::FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = active.focus_with_options(&options);
            }
            live.repaint_initial(self, &initial);
            live.draw_initial(self, &initial, time, pointer, layout_epoch, vp, hidden);
        }
        Some(corner)
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        self.press_registered.set(false);
        self.live.take();
        let _ = ENGINE.try_with(|engine| {
            let remaining = engine.live_host_count.get().saturating_sub(1);
            engine.live_host_count.set(remaining);
            if remaining == 0 {
                engine.hosts.borrow_mut().clear();
                engine.pending_rebuilds.borrow_mut().clear();
                engine.pressed_hosts.borrow_mut().clear();
                engine.rebuild_scheduled.set(false);
                engine.refresh_pending.set(false);
                engine.scroll_height_dirty.set(false);
                engine.previous.set(None);
                engine.environment.take();
            }
        });
    }
}

struct PendingResize {
    bounds: Bounds,
    offset_w: i32,
    offset_h: i32,
    corner: String,
}

struct RepaintPrepared {
    host: Rc<Host>,
    live: Rc<Live>,
    need_fill: bool,
    transition: Option<(String, String)>,
}

struct RepaintRead {
    prepared: RepaintPrepared,
    corner: String,
    background: String,
    sheet: String,
    fallback_fill: Option<&'static str>,
}

/// The decoration of a host between two rebuilds.
struct Live {
    host: Weak<Host>,
    el: HtmlElement,
    resolved: Resolved,
    cfg: Cell<MorphConfig>,
    /// Drawn once and left alone: motion is off, or a group's travelling surface moves instead.
    still: bool,
    svg: SvgElement,
    path: SvgElement,
    echo: SvgElement,
    dots: SvgElement,
    overlays: Option<Overlays>,
    colors: Vec<Rgb>,
    /// The host had no positioning of its own for the SVG to anchor to.
    relative: bool,
    /// Inline values to put back.
    original: [(&'static str, String); 4],
    host_style: RefCell<dom::CachedStyle>,
    svg_style: RefCell<dom::CachedStyle>,
    last_fill: RefCell<String>,
    fast_shape_rendering: Cell<bool>,
    echo_visible: Cell<bool>,
    dots_visible: Cell<bool>,
    painted: Cell<bool>,
    measured: Cell<Option<f64>>,
    scrolled: Cell<bool>,
    layout_epoch: Cell<u64>,
    scoped_layout_dirty: Cell<bool>,
    size_dirty: Cell<bool>,
    pending_resize: RefCell<Option<PendingResize>>,
    rect_fresh: Cell<bool>,
    corner: RefCell<String>,
    corner_fresh: Cell<bool>,
    repaint_dirty: Cell<bool>,
    dirty: Cell<bool>,
    drawn: RefCell<String>,
    echo_points: RefCell<Vec<(f64, f64)>>,
    echo_d: RefCell<String>,
    guards: RefCell<(Vec<Listener>, Option<Resizes>)>,
}

/// Keeps subpixel outline precision while settled, and lets the browser choose the faster
/// renderer while an outline is actively deforming.
fn desired_shape_rendering(still: bool, active: bool) -> &'static str {
    if !still && active {
        "auto"
    } else {
        "geometricPrecision"
    }
}

/// Still hosts ignore pointer proximity and active motion, so only structural layout changes,
/// presses or a cleared measurement can force a box read.
fn should_remeasure(
    already_measured: bool,
    elapsed_ms: f64,
    still: bool,
    pressing: bool,
    near: bool,
    active: bool,
    layout_changed: bool,
) -> bool {
    if !already_measured || pressing || layout_changed {
        return true;
    }
    if still {
        return false;
    }
    if near {
        elapsed_ms >= 120.0
    } else if active {
        elapsed_ms >= 250.0
    } else {
        false
    }
}

/// Uses the element's untransformed CSS border-box size when available so morph SVGs inside
/// CSS-scaled ancestors (e.g. opening popovers) stay in the same coordinate space as
/// `ResizeObserver` `borderBoxSize` instead of locking to a transiently scaled rect.
fn resolve_morph_size(offset_w: i32, offset_h: i32, bounds_w: f64, bounds_h: f64) -> (f64, f64) {
    if offset_w > 0 && offset_h > 0 {
        (f64::from(offset_w), f64::from(offset_h))
    } else {
        (js_round(bounds_w), js_round(bounds_h))
    }
}

fn should_mark_painted(
    resolved: Resolved,
    fill: &str,
    animated_colors: bool,
    preserve_css_paint: bool,
) -> bool {
    if resolved.mode == "stroke" || preserve_css_paint {
        return false;
    }
    animated_colors || !clear(fill)
}

fn preserves_css_paint(el: &HtmlElement, resolved: Resolved) -> bool {
    !resolved.explicit
        && resolved.mode == "fill"
        && el.is(
            r#".v-btn:is(:disabled,[aria-disabled="true"]:not([aria-busy="true"])),.v-badge.-live,.v-bubble.-tail,.v-card.-featured,.v-input"#,
        )
}

impl Live {
    fn new(
        host: &Rc<Host>,
        resolved: Resolved,
        settings: &Settings,
        initial: &InitialStyle,
    ) -> Option<Rc<Self>> {
        let el = &host.el;
        let stroke = |name: &str, class: &str, value: &str, fallback: &str| {
            let authored = el.dataset().get(name).filter(|v| !v.is_empty());
            authored.unwrap_or_else(|| if el.is(class) { value } else { fallback }.to_string())
        };
        // A selection group has one travelling body; its controls and container stay still.
        let grouped = el.within("[data-flow-owned].v-glide").is_some_and(|group| {
            group.get_attribute("data-flow-kind").as_deref() != Some("fill")
                && group.is(r#".v-tabs,.v-seg,.v-pager,.v-iradios,.v-bottom-nav,.v-block-stepper,[role="tablist"],[data-slot="toggle-group"]"#)
        });
        let still = dom::reduced() || settings.motion.mode == MotionMode::Off || grouped;
        let tier = category::tier(el, resolved.tier, &settings.profile);
        let active = dom::document().and_then(|d| d.active_element());
        {
            let mut slot = host.body.borrow_mut();
            let body = slot.get_or_insert_with(|| Body::new(tier, resolved.tier, seed(el)));
            (body.tier, body.tier_name, body.w, body.h) = (tier, resolved.tier, 0.0, 0.0);
            if still {
                body.rewind();
            }
            body.focus = active
                .as_ref()
                .is_some_and(|active| el.contains(Some(active)));
        }

        let svg = dom::svg(
            "svg",
            &[
                ("class", "v-morph"),
                ("aria-hidden", "true"),
                ("shape-rendering", "geometricPrecision"),
            ],
        )?;
        // An unmeasured SVG would be 300px wide.
        svg.attr(
            "style",
            "position:absolute;width:0;height:0;pointer-events:none",
        );
        let fill = if resolved.mode == "stroke" {
            "none"
        } else {
            "var(--mfill,var(--v-beige))"
        };
        let path = dom::svg("path", &[("data-morph-body", ""), ("fill", fill)])?;
        if resolved.mode != "fill" {
            path.attr("stroke", "var(--mstroke,transparent)");
            path.attr("stroke-width", &stroke("sw", ".v-badge.-test", "1.5", "1"));
            path.attr("stroke-linejoin", "round");
            let dash = stroke("dash", ".v-badge.-dashed", "3 3", "");
            if !dash.is_empty() {
                path.attr("stroke-dasharray", &dash);
            }
        }
        let echo = dom::svg(
            "path",
            &[
                ("data-morph-echo", ""),
                ("fill", "none"),
                ("stroke", "var(--mstroke,var(--mfill,transparent))"),
                ("stroke-width", "1.5"),
                ("vector-effect", "non-scaling-stroke"),
            ],
        )?;
        let dots = dom::svg("g", &[("fill", "var(--mfill,transparent)")])?;
        dom::set_style_prop(&echo.style(), "display", "none");
        dom::set_style_prop(&dots.style(), "display", "none");
        let _ = svg.append_with_node_3(&path, &echo, &dots);
        let overlays = if el.is(".v-alive,.combo") {
            Overlays::new(&svg)
        } else {
            None
        };
        let colors: Vec<_> = el
            .dataset()
            .get("colors")
            .iter()
            .flat_map(|c| c.split(','))
            .filter_map(morph_paint::parse)
            .collect();
        if !colors.is_empty() && !still {
            path.attr("data-morph-colors", "");
        }

        let el_style = el.style();
        let original = if el_style.length() == 0 {
            ["--mfill", "--mstroke", "--mpad", "transform"].map(|name| (name, String::new()))
        } else {
            ["--mfill", "--mstroke", "--mpad", "transform"]
                .map(|name| (name, el_style.get_property_value(name).unwrap_or_default()))
        };
        let mut host_style = dom::CachedStyle::new();
        for (name, value) in &original {
            host_style.seed(name, value.clone());
        }
        let mut svg_style = dom::CachedStyle::new();
        svg_style.seed("transform", String::new());
        let layout_epoch = Cell::new(ENGINE.with(|engine| engine.layout_epoch.get()));
        let live = Rc::new(Self {
            host: Rc::downgrade(host),
            el: el.clone(),
            resolved,
            cfg: Cell::new(at_rest(settings.profile.cfg, still)),
            still,
            svg,
            path,
            echo,
            dots,
            overlays,
            colors,
            relative: initial.static_position,
            original,
            host_style: RefCell::new(host_style),
            svg_style: RefCell::new(svg_style),
            last_fill: RefCell::default(),
            fast_shape_rendering: Cell::new(false),
            echo_visible: Cell::new(false),
            dots_visible: Cell::new(false),
            painted: Cell::new(false),
            measured: Cell::new(None),
            scrolled: Cell::new(false),
            layout_epoch,
            scoped_layout_dirty: Cell::new(false),
            size_dirty: Cell::new(true),
            pending_resize: RefCell::new(None),
            rect_fresh: Cell::new(false),
            corner: RefCell::new(initial.corner.clone()),
            corner_fresh: Cell::new(true),
            repaint_dirty: Cell::new(false),
            dirty: Cell::new(true),
            drawn: RefCell::default(),
            echo_points: RefCell::default(),
            echo_d: RefCell::default(),
            guards: RefCell::default(),
        });
        if !resolved.explicit {
            el.attr("data-morph", resolved.mode);
            el.attr("data-auto-morph", host.category.as_str());
        }
        live.mark();
        let _ = el.prepend_with_node_1(&live.svg);
        live.listen(host);
        Some(live)
    }

    fn mark(&self) {
        let classes = self.el.class_list();
        for name in &MARKERS[..if self.relative { 3 } else { 2 }] {
            // Adding a present class still counts as a mutation, which would call us again.
            if !classes.contains(name) {
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_layout_write();
                let _ = classes.add_1(name);
            }
        }
    }

    fn set_painted(&self, el: &HtmlElement, painted: bool) {
        if self.painted.replace(painted) == painted {
            return;
        }
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_layout_write();
        if painted {
            el.attr("data-morph-painted", "true");
        } else {
            let _ = el.remove_attribute("data-morph-painted");
        }
    }

    fn suspend_painted(&self, el: &HtmlElement) {
        self.set_painted(el, false);
    }

    fn repair(&self, host: &Host) {
        if self.svg.parent_node().as_ref() != Some(&**host.el) {
            let _ = host.el.prepend_with_node_1(&self.svg);
            self.dirty.set(true);
            wake_outlines();
        }
        self.mark();
        if !self.resolved.explicit && host.el.get_attribute("data-morph").is_none() {
            host.el.attr("data-morph", self.resolved.mode);
        }
        if self.painted.get()
            && host.el.get_attribute("data-morph-painted").as_deref() != Some("true")
        {
            host.el.attr("data-morph-painted", "true");
        }
    }

    fn listen(self: &Rc<Self>, host: &Rc<Host>) {
        let el = &host.el;
        let with = |f: fn(&Self, &Rc<Host>)| {
            let (live, host) = (Rc::downgrade(self), Rc::downgrade(host));
            move || {
                if let (Some(live), Some(host)) = (live.upgrade(), host.upgrade()) {
                    f(&live, &host);
                    wake_outlines();
                }
            }
        };
        let press = with(|live, host| {
            if live.cfg.get().press && !host.el.is(r#":disabled,[aria-disabled="true"]"#) {
                live.body(host, |body| (body.press.to, body.press.k) = (1.0, 260.0));
                if !host.press_registered.replace(true) {
                    ENGINE
                        .with(|engine| engine.pressed_hosts.borrow_mut().push(Rc::downgrade(host)));
                }
            }
        });
        let release = with(|live, host| {
            live.release(host);
        });
        let focus = with(|live, host| {
            live.body(host, |body| body.focus = true);
            live.schedule_repaint();
        });
        let blur = with(|live, host| {
            live.body(host, |body| body.focus = false);
            live.release(host);
            live.schedule_repaint();
        });
        let enter = with(|live, host| {
            host.el.attr("data-hover", "");
            live.invalidate_rect();
            live.schedule_repaint();
        });
        let leave = with(|live, host| {
            let _ = host.el.remove_attribute("data-hover");
            live.schedule_repaint();
        });
        let resize = with(|live, _| live.invalidate_size());
        let mut listeners = vec![
            dom::listen(el, "focusin", move |_: Event| focus()),
            dom::listen(el, "focusout", move |_: Event| blur()),
            dom::listen(el, "pointerenter", move |_: Event| enter()),
            dom::listen(el, "pointerleave", move |_: Event| leave()),
        ];
        let (press_key, release_key) = (press.clone(), release.clone());
        listeners.extend([
            dom::listen(el, "pointerdown", move |_: Event| press()),
            dom::listen(el, "pointercancel", move |_: Event| release()),
            dom::listen(el, "keydown", move |e: KeyboardEvent| {
                if [" ", "Enter"].contains(&e.key().as_str()) {
                    press_key();
                }
            }),
            dom::listen(el, "keyup", move |_: Event| release_key()),
        ]);

        let weak = Rc::downgrade(host);
        let resizes = Resizes::tracked(move |sizes| {
            let Some(host) = weak.upgrade() else { return };
            let (w, h) = host
                .body
                .borrow()
                .as_ref()
                .map_or((0.0, 0.0), |body| (body.w, body.h));
            if sizes.iter().any(|(_, width, height)| {
                (js_round(*width) - w).abs() >= 1.0 || (js_round(*height) - h).abs() >= 1.0
            }) {
                resize();
            }
        });
        if let Some(resizes) = &resizes {
            resizes.observe(el);
        }
        self.guards.replace((listeners, resizes));
    }

    fn body<R>(&self, host: &Host, f: impl FnOnce(&mut Body) -> R) -> Option<R> {
        host.body.borrow_mut().as_mut().map(f)
    }

    fn release(&self, host: &Host) -> bool {
        // Local releases may be followed by more key presses without a document pointerup.
        if host.press_registered.replace(false) {
            let _ = ENGINE.try_with(|engine| {
                if let Ok(mut pressed) = engine.pressed_hosts.try_borrow_mut() {
                    pressed.retain(|weak| !weak.ptr_eq(&self.host));
                }
            });
        }
        self.body(host, |body| {
            if body.press.to == 0.0 {
                return false;
            }
            (body.press.to, body.ripple) = (0.0, 1.0);
            true
        })
        .unwrap_or(false)
    }

    fn invalidate_scroll(&self) {
        self.measured.set(None);
        // A scroll must never downgrade a pending resize, entry or repaint.
        self.scrolled.set(true);
    }

    fn invalidate_scoped_layout(&self) {
        self.scoped_layout_dirty.set(true);
    }

    fn invalidate_rect(&self) {
        self.measured.set(None);
        self.dirty.set(true);
    }

    fn invalidate_size(&self) {
        self.size_dirty.set(true);
        self.invalidate_rect();
    }

    fn paint_stroke(&self, el: &HtmlElement) -> String {
        if self.resolved.explicit || self.resolved.mode == "fill" {
            return self.original[1].1.clone();
        }
        let [_, (_, stroke), ..] = &self.original;
        let fallback = if el.is(".v-badge.-test") {
            "var(--v-ink)"
        } else if el.is(".v-badge.-dashed") {
            "var(--v-text-2)"
        } else if el.is(".v-select:disabled") {
            "var(--v-disabled-edge)"
        } else if el.is(".v-select") {
            "var(--v-edge)"
        } else {
            "var(--v-border)"
        };
        let value = if stroke.is_empty() {
            fallback
        } else {
            stroke.as_str()
        };
        let wrote = self.host_style.borrow_mut().set_el(el, "--mstroke", value);
        #[cfg(feature = "morph-metrics")]
        if wrote {
            crate::motion::metrics::record_layout_write();
        }
        #[cfg(not(feature = "morph-metrics"))]
        let _ = wrote;
        value.to_string()
    }

    fn choose_fill(
        &self,
        background: String,
        sheet: String,
        fallback_fill: Option<&'static str>,
    ) -> String {
        let [(_, fill), ..] = &self.original;
        if !clear(&background) {
            background
        } else if !fill.is_empty() {
            fill.clone()
        } else if !sheet.trim().is_empty() {
            sheet.trim().to_string()
        } else {
            fallback_fill.unwrap_or("var(--v-beige)").to_string()
        }
    }

    fn repaint_initial(&self, host: &Host, initial: &InitialStyle) {
        let el = &host.el;
        let painted_stroke = self.paint_stroke(el);
        let painted_fill = if let Some((background, sheet)) = &initial.fill {
            let next = self.choose_fill(background.clone(), sheet.clone(), initial.fallback_fill);
            let wrote = self.host_style.borrow_mut().set_el(el, "--mfill", &next);
            #[cfg(feature = "morph-metrics")]
            if wrote {
                crate::motion::metrics::record_layout_write();
            }
            #[cfg(not(feature = "morph-metrics"))]
            let _ = wrote;
            let painted = should_mark_painted(
                self.resolved,
                &next,
                !self.colors.is_empty() && !self.still,
                preserves_css_paint(el, self.resolved),
            );
            self.set_painted(el, painted);
            next
        } else if self.resolved.mode != "stroke" {
            let painted = should_mark_painted(
                self.resolved,
                &initial.mfill,
                !self.colors.is_empty() && !self.still,
                false,
            );
            self.set_painted(el, painted);
            self.original[0].1.clone()
        } else {
            self.set_painted(el, false);
            self.original[0].1.clone()
        };
        host.painted.replace(Some([painted_fill, painted_stroke]));
        // finish_rebuild snapshots the host once after restoring its transition.
    }

    fn schedule_repaint(&self) {
        self.repaint_dirty.set(true);
        wake_outlines();
    }

    fn prepare_repaint(host: &Rc<Host>, live: &Rc<Self>) -> RepaintPrepared {
        live.repaint_dirty.set(false);
        let el = &host.el;
        let need_fill = !live.resolved.explicit && live.resolved.mode != "stroke";
        let transition = if need_fill {
            // The stylesheet hides a host's background while it has a `svg.v-morph`, so take that
            // class off to read it, with transitions off to read where the colour is heading.
            // Keep sidebar width/padding transitions running when its collapsed state toggles.
            let saved = freeze_transition_for_paint(el);
            #[cfg(feature = "morph-metrics")]
            if live.svg.class_list().contains("v-morph") {
                crate::motion::metrics::record_layout_write();
            }
            let _ = live.svg.class_list().remove_1("v-morph");
            live.suspend_painted(el);
            if live.original[0].1.is_empty() {
                let wrote = live.host_style.borrow_mut().set_el(el, "--mfill", "");
                #[cfg(feature = "morph-metrics")]
                if wrote {
                    crate::motion::metrics::record_layout_write();
                }
                #[cfg(not(feature = "morph-metrics"))]
                let _ = wrote;
            }
            saved
        } else {
            None
        };
        RepaintPrepared {
            host: Rc::clone(host),
            live: Rc::clone(live),
            need_fill,
            transition,
        }
    }

    fn read_repaint(
        prepared: RepaintPrepared,
        bg_cache: &mut Vec<(Element, Option<String>)>,
    ) -> RepaintRead {
        let style = computed_style(&prepared.host.el);
        let corner = property(style.as_ref(), "border-top-left-radius");
        let background = if prepared.need_fill {
            property(style.as_ref(), "background-color")
        } else {
            String::new()
        };
        let sheet = if prepared.live.resolved.mode != "stroke" {
            property(style.as_ref(), "--mfill")
        } else {
            String::new()
        };
        let fallback_fill = if prepared.need_fill
            && clear(&background)
            && prepared.live.original[0].1.is_empty()
            && sheet.trim().is_empty()
        {
            Some(surface_fill_cached(prepared.host.el.as_ref(), bg_cache))
        } else {
            None
        };
        RepaintRead {
            prepared,
            corner,
            background,
            sheet,
            fallback_fill,
        }
    }

    fn finish_repaint(read: RepaintRead) {
        let RepaintRead {
            prepared:
                RepaintPrepared {
                    host,
                    live,
                    need_fill,
                    transition,
                },
            corner,
            background,
            sheet,
            fallback_fill,
        } = read;
        let el = &host.el;
        let structural = host.structural_inputs(&corner);
        let prev_sig = host.signature.borrow().clone();
        let pending_state = if prev_sig.is_empty() {
            false
        } else {
            let prev_paint = host.painted.borrow();
            let [prev_fill, prev_stroke] = prev_paint
                .as_ref()
                .map_or(["", ""], |[fill, stroke]| [fill.as_str(), stroke.as_str()]);
            signature_with_paint(el, structural.clone(), [prev_fill, prev_stroke]) != prev_sig
        };
        live.corner.replace(corner);
        live.corner_fresh.set(true);
        let painted_stroke = live.paint_stroke(el);
        let painted_fill = if need_fill {
            let next = live.choose_fill(background, sheet, fallback_fill);
            #[cfg(feature = "morph-metrics")]
            if !live.svg.class_list().contains("v-morph") {
                crate::motion::metrics::record_layout_write();
            }
            let _ = live.svg.class_list().add_1("v-morph");
            let wrote = live.host_style.borrow_mut().set_el(el, "--mfill", &next);
            #[cfg(feature = "morph-metrics")]
            if wrote {
                crate::motion::metrics::record_layout_write();
            }
            #[cfg(not(feature = "morph-metrics"))]
            let _ = wrote;
            let painted = should_mark_painted(
                live.resolved,
                &next,
                !live.colors.is_empty() && !live.still,
                preserves_css_paint(el, live.resolved),
            );
            live.set_painted(el, painted);
            next
        } else if live.resolved.mode != "stroke" {
            let painted = should_mark_painted(
                live.resolved,
                &sheet,
                !live.colors.is_empty() && !live.still,
                false,
            );
            live.set_painted(el, painted);
            live.original[0].1.clone()
        } else {
            live.set_painted(el, false);
            live.original[0].1.clone()
        };
        restore_transition_after_paint(el, transition);
        let next_sig = (!pending_state)
            .then(|| signature_with_paint(el, structural, [&painted_fill, &painted_stroke]));
        host.painted.replace(Some([painted_fill, painted_stroke]));
        host.relevant_style.replace(relevant_style_text(el));
        if let Some(next_sig) = next_sig {
            host.signature.replace(next_sig);
        }
    }

    fn repaint_batch(items: Vec<(Rc<Host>, Rc<Self>)>) {
        let prepared: Vec<_> = items
            .into_iter()
            .map(|(h, l)| Self::prepare_repaint(&h, &l))
            .collect();
        let mut bg_cache: Vec<(Element, Option<String>)> = Vec::new();
        let reads: Vec<_> = prepared
            .into_iter()
            .map(|p| Self::read_repaint(p, &mut bg_cache))
            .collect();
        for read in reads {
            Self::finish_repaint(read);
        }
    }

    /// Measures and draws now, before the browser paints.
    #[allow(clippy::too_many_arguments)]
    fn draw_initial(
        &self,
        host: &Host,
        initial: &InitialStyle,
        time: f64,
        pointer: (f64, f64),
        layout_epoch: u64,
        vp: (f64, f64),
        hidden: bool,
    ) {
        if !host.el.is_connected() {
            host.radius.set(None);
            self.measured.set(None);
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_host_frame(false, false);
            return;
        }
        self.measured.set(Some(time));
        self.layout_epoch.set(layout_epoch);
        self.scoped_layout_dirty.set(false);
        self.size_dirty.set(false);
        self.pending_resize.borrow_mut().take();
        self.rect_fresh.set(false);
        self.corner_fresh.set(false);
        self.body(host, |body| {
            body.bounds = initial.bounds;
            (body.w, body.h) = (0.0, 0.0);
            self.apply_resize(
                host,
                body,
                PendingResize {
                    bounds: initial.bounds,
                    offset_w: initial.offset_w,
                    offset_h: initial.offset_h,
                    corner: initial.corner.clone(),
                },
            );
        });
        if self.draw(host, time, 0.0, pointer, vp, hidden) {
            wake_outlines();
        }
    }

    fn set_html_transform(&self, el: &HtmlElement, value: &str) {
        if self.host_style.borrow().matches("transform", value) {
            return;
        }
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_transform_attempt();
        let wrote = self.host_style.borrow_mut().set_el(el, "transform", value);
        #[cfg(feature = "morph-metrics")]
        if wrote {
            crate::motion::metrics::record_transform_write();
        }
        #[cfg(not(feature = "morph-metrics"))]
        let _ = wrote;
    }

    fn set_svg_transform(&self, value: &str) {
        if self.svg_style.borrow().matches("transform", value) {
            return;
        }
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_transform_attempt();
        let wrote = self
            .svg_style
            .borrow_mut()
            .set_svg(&self.svg, "transform", value);
        #[cfg(feature = "morph-metrics")]
        if wrote {
            crate::motion::metrics::record_transform_write();
            crate::motion::metrics::record_aux_write();
        }
        #[cfg(not(feature = "morph-metrics"))]
        let _ = wrote;
    }

    fn retune_prepare(&self, host: &Host, profile: &MorphProfile) -> bool {
        let tier = category::tier(&host.el, self.resolved.tier, profile);
        let cfg = at_rest(profile.cfg, self.still);
        let before = self.cfg.replace(cfg);
        let changed = self.body(host, |body| {
            let old = std::mem::replace(&mut body.tier, tier);
            let room = |cfg: &MorphConfig, tier: &Tier| {
                (
                    cfg.quality,
                    cfg.echo,
                    cfg.echo_off,
                    cfg.echo_scale,
                    cfg.dots,
                    tier.reach,
                    tier.press,
                    tier.depth,
                )
            };
            if room(&before, &old) != room(&cfg, &tier) {
                (body.w, body.h) = (0.0, 0.0);
            }
            before != cfg || old != tier
        });
        if changed == Some(true) {
            self.dirty.set(true);
            true
        } else {
            false
        }
    }

    /// Reads the host's box (and pending resize geometry/radius) before any frame writes run.
    fn measure(&self, host: &Host, time: f64, pointer: (f64, f64), layout_epoch: u64) {
        self.rect_fresh.set(false);
        self.body(host, |body| {
            let near = !self.still
                && pointer.0 > -1e3
                && body.bounds.near(pointer, body.tier.range + 40.0);
            let active = body.lobe.x > 0.02 || body.jiggle > 0.0 || body.ripple > 0.0 || body.focus;
            let layout_changed =
                layout_epoch != self.layout_epoch.get() || self.scoped_layout_dirty.get();
            let already = self.measured.get();
            let elapsed = already.map_or(0.0, |at| time - at);
            let read = should_remeasure(
                already.is_some(),
                elapsed,
                self.still,
                body.press.to != 0.0,
                near,
                active,
                layout_changed,
            );
            if read {
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_rect_read();
                let rect = host.el.get_bounding_client_rect();
                body.bounds = Bounds {
                    left: rect.left(),
                    top: rect.top(),
                    width: rect.width(),
                    height: rect.height(),
                };
                self.measured.set(Some(time));
                self.layout_epoch.set(layout_epoch);
                self.scoped_layout_dirty.set(false);
                self.rect_fresh.set(true);
            }
            let size_dirty = self.size_dirty.replace(false);
            if body.w == 0.0 || size_dirty {
                let pending = self.read_resize_box(host, body);
                self.pending_resize.replace(Some(pending));
            }
        });
    }

    /// Reads the element's box and corner radius during the measure phase so `draw` only writes.
    fn read_resize_box(&self, host: &Host, body: &mut Body) -> PendingResize {
        let el = &host.el;
        let bounds = if self.rect_fresh.replace(false) {
            body.bounds
        } else {
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_rect_read();
            let rect = el.get_bounding_client_rect();
            let bounds = Bounds {
                left: rect.left(),
                top: rect.top(),
                width: rect.width(),
                height: rect.height(),
            };
            body.bounds = bounds;
            bounds
        };
        #[cfg(feature = "morph-metrics")]
        {
            crate::motion::metrics::record_style_or_box_read();
            crate::motion::metrics::record_style_or_box_read();
        }
        let (offset_w, offset_h) = (el.offset_width(), el.offset_height());
        let (w, h) = resolve_morph_size(offset_w, offset_h, bounds.width, bounds.height);
        let corner = if w > 0.0 && h > 0.0 && (w != body.w || h != body.h) {
            if self.corner_fresh.replace(false) {
                self.corner.borrow().clone()
            } else {
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_style_or_box_read();
                let corner = el.computed("border-top-left-radius");
                self.corner.replace(corner.clone());
                corner
            }
        } else {
            self.corner_fresh.set(false);
            String::new()
        };
        PendingResize {
            bounds,
            offset_w,
            offset_h,
            corner,
        }
    }

    /// Builds the outline at rest from geometry already sampled in the measure phase.
    fn apply_resize(&self, host: &Host, body: &mut Body, pending: PendingResize) {
        let PendingResize {
            bounds,
            offset_w,
            offset_h,
            corner,
        } = pending;
        let (el, cfg) = (&host.el, self.cfg.get());
        body.reshape();
        self.dirty.set(true);
        self.drawn.borrow_mut().clear();
        let (w, h) = resolve_morph_size(offset_w, offset_h, bounds.width, bounds.height);
        if w == 0.0 || h == 0.0 || (w == body.w && h == body.h) {
            return;
        }
        (body.w, body.h) = (w, h);
        let capsule = w.min(h) / 2.0;
        let number = |text: &str| {
            text.trim_end_matches(|c: char| !c.is_ascii_digit())
                .parse::<f64>()
                .ok()
        };
        let first = corner.split_ascii_whitespace().next().unwrap_or_default();
        let original = number(first);
        let radius = match el.dataset().get("r").filter(|r| !r.is_empty()).as_deref() {
            Some("css") => original.map_or(capsule, |r| {
                capsule.min(if first.ends_with('%') {
                    w.min(h) * r / 100.0
                } else {
                    r
                })
            }),
            Some(authored) => authored.parse().unwrap_or(capsule),
            None if self.resolved.explicit => capsule,
            None => original.filter(|r| *r < 200.0).map_or(capsule, |r| {
                let radius = host
                    .radius
                    .get()
                    .unwrap_or_else(|| r.min(f64::from(offset_w.min(offset_h)) / 2.0));
                host.radius.set(Some(radius));
                radius
            }),
        };
        let quality = cfg.quality.max(1.0);
        let named = el
            .dataset()
            .get("shape")
            .and_then(|name| shape(&name, w, h, quality * 0.7));
        body.base = named.unwrap_or_else(|| rim(w, h, radius, quality));
        let pad = padding(&body.tier, &cfg, w, h);
        let (width, height) = (w + 2.0 * pad, h + 2.0 * pad);
        let view_box = format!("{} {} {width} {height}", -pad, -pad);
        #[cfg(feature = "morph-metrics")]
        if self.svg.get_attribute("viewBox").as_deref() != Some(view_box.as_str()) {
            crate::motion::metrics::record_layout_write();
        }
        self.svg.attr("viewBox", &view_box);
        let svg_style = format!(
            "position:absolute;left:{}px;top:{}px;width:{width}px;height:{height}px;pointer-events:none;overflow:visible;z-index:-1",
            -pad, -pad
        );
        #[cfg(feature = "morph-metrics")]
        if self.svg.get_attribute("style").as_deref() != Some(svg_style.as_str()) {
            crate::motion::metrics::record_layout_write();
        }
        self.svg.attr("style", &svg_style);
        let mpad = format!("{pad}px");
        let wrote = self.host_style.borrow_mut().set_el(el, "--mpad", &mpad);
        #[cfg(feature = "morph-metrics")]
        if wrote {
            crate::motion::metrics::record_layout_write();
        }
        #[cfg(not(feature = "morph-metrics"))]
        let _ = wrote;
    }

    /// Advances and paints one frame. Returns whether another is needed.
    fn draw(
        &self,
        host: &Host,
        time: f64,
        dt: f64,
        pointer: (f64, f64),
        viewport: (f64, f64),
        hidden: bool,
    ) -> bool {
        let (el, cfg) = (&host.el, self.cfg.get());
        let mut slot = host.body.borrow_mut();
        let Some(body) = slot.as_mut() else {
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_host_frame(false, false);
            return false;
        };
        if let Some(pending) = self.pending_resize.take() {
            self.apply_resize(host, body, pending);
        }
        if body.w == 0.0 || body.h == 0.0 || body.bounds.width == 0.0 || body.bounds.height == 0.0 {
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_host_frame(false, false);
            return false;
        }
        let (vw, vh) = viewport;
        let in_view = !hidden
            && body.bounds.right() > 0.0
            && body.bounds.left < vw
            && body.bounds.bottom() > 0.0
            && body.bounds.top < vh;
        let spins = self.resolved.tier == TierName::Spinner;
        let seconds = time / 1000.0;
        let scrolled = self.scrolled.replace(false);
        let throttle = !self.dirty.get()
            && self.colors.is_empty()
            && !spins
            && (!scrolled || body.can_throttle_scroll(&cfg, self.still));
        let reused = body.step_in_place(
            pointer,
            dt,
            if self.still { 0.0 } else { seconds },
            &cfg,
            self.still,
            throttle,
            !in_view,
        );
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_body_step(reused);
        let (out_press, out_active) = if let Some(out) = body.last_frame() {
            if !reused {
                let mut drawn = self.drawn.borrow_mut();
                if *drawn != out.d {
                    #[cfg(feature = "morph-metrics")]
                    crate::motion::metrics::record_path_change();
                    let _ = self.path.set_attribute("d", &out.d);
                    drawn.clear();
                    drawn.push_str(&out.d);
                }
                drop(drawn);
                self.draw_echo(body, &cfg, &out.points);
                self.draw_dots(body, &cfg, &out.points);
                if let Some(overlays) = &self.overlays {
                    overlays.paint(&out.points, body, &cfg);
                    #[cfg(feature = "morph-metrics")]
                    crate::motion::metrics::record_aux_write();
                }
            }
            (out.press, if reused { false } else { out.active })
        } else {
            (0.0, false)
        };
        let fast = !self.still && out_active;
        if self.fast_shape_rendering.replace(fast) != fast {
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_aux_write();
            self.svg.attr(
                "shape-rendering",
                desired_shape_rendering(self.still, out_active),
            );
        }
        if !self.colors.is_empty() && !self.still {
            let fill = morph_paint::cycle(&self.colors, seconds);
            let mut last = self.last_fill.borrow_mut();
            if *last != fill {
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_aux_write();
                self.path.attr("fill", &fill);
                last.clear();
                last.push_str(&fill);
            }
        }
        if spins {
            let turn = if self.still {
                String::new()
            } else {
                format!("rotate({}deg)", (seconds * 40.0) % 360.0)
            };
            self.set_svg_transform(&turn);
        }
        let squeeze = (out_press > 0.004 && !self.still).then(|| {
            format!(
                "scale({}, {})",
                1.0 - out_press * 0.03,
                1.0 - out_press * 0.015
            )
        });
        let (_, resting) = &self.original[3];
        if let Some(squeeze) = squeeze.as_deref() {
            // A host with a stable hit area squeezes only its outline.
            if el.has_attribute("data-stable-hit") {
                self.set_html_transform(el, resting);
                if !spins {
                    self.set_svg_transform(squeeze);
                }
            } else {
                self.set_html_transform(el, squeeze);
            }
        } else {
            self.set_html_transform(el, resting);
            if !spins {
                self.set_svg_transform("");
            }
        }
        let wanders = body.tier.depth != 0.0
            && body.tier.lobes != 0.0
            && cfg.drift != 0.0
            && (body.near || body.inside);
        self.dirty.set(false);
        let active = out_active
            || (!self.still && (wanders || (in_view && (!self.colors.is_empty() || spins))));
        #[cfg(feature = "morph-metrics")]
        crate::motion::metrics::record_host_frame(active, in_view);
        active
    }

    fn draw_echo(&self, body: &Body, cfg: &MorphConfig, points: &[(f64, f64)]) {
        if !cfg.echo && !self.echo_visible.get() {
            return;
        }
        if self.echo_visible.replace(cfg.echo) != cfg.echo {
            let display = if cfg.echo { "" } else { "none" };
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_aux_write();
            dom::set_style_prop(&self.echo.style(), "display", display);
        }
        if cfg.echo {
            let offset = (
                cfg.echo_off * body.seed.cos(),
                cfg.echo_off * body.seed.sin(),
            );
            let grow = |v: f64, size: f64, offset: f64| {
                size / 2.0 + (v - size / 2.0) * cfg.echo_scale + offset
            };
            let mut echo_points = self.echo_points.borrow_mut();
            echo_points.clear();
            echo_points.extend(
                points
                    .iter()
                    .map(|(x, y)| (grow(*x, body.w, offset.0), grow(*y, body.h, offset.1))),
            );
            let mut echo_d = self.echo_d.borrow_mut();
            echo_d.clear();
            write_path(&mut echo_d, &echo_points, body.base.poly);
            #[cfg(feature = "morph-metrics")]
            if self.echo.get_attribute("d").as_deref() != Some(echo_d.as_str()) {
                crate::motion::metrics::record_aux_write();
            }
            self.echo.attr("d", &echo_d);
        }
    }

    fn draw_dots(&self, body: &Body, cfg: &MorphConfig, points: &[(f64, f64)]) {
        let count = cfg.dots.max(0.0) as u32;
        if count == 0 && !self.dots_visible.get() {
            return;
        }
        let show = count > 0;
        if self.dots_visible.replace(show) != show {
            let display = if show { "" } else { "none" };
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_aux_write();
            dom::set_style_prop(&self.dots.style(), "display", display);
        }
        while self.dots.child_element_count() > count {
            let Some(last) = self.dots.last_element_child() else {
                break;
            };
            last.remove();
            #[cfg(feature = "morph-metrics")]
            crate::motion::metrics::record_aux_write();
        }
        for i in 0..count {
            let Some(dot) = self.dots.children().item(i).or_else(|| {
                let dot = dom::svg(
                    "circle",
                    &[("r", &fixed(2.0 + (f64::from(i) * 7.0 + body.seed) % 3.0, 1))],
                )?;
                #[cfg(feature = "morph-metrics")]
                crate::motion::metrics::record_aux_write();
                let _ = self.dots.append_child(&dot);
                Some(dot.into())
            }) else {
                return;
            };
            let samples = body.base.samples.len();
            let at = (f64::from(i) / cfg.dots * samples as f64 + body.seed * 3.0).floor() as usize
                % samples;
            let (sample, out) = (&body.base.samples[at], 8.0 + f64::from(i) * 3.0);
            let cx = fixed(points[at].0 + sample.nx * out, 2);
            #[cfg(feature = "morph-metrics")]
            if dot.get_attribute("cx").as_deref() != Some(cx.as_str()) {
                crate::motion::metrics::record_aux_write();
            }
            dot.attr("cx", &cx);
            let cy = fixed(points[at].1 + sample.ny * out, 2);
            #[cfg(feature = "morph-metrics")]
            if dot.get_attribute("cy").as_deref() != Some(cy.as_str()) {
                crate::motion::metrics::record_aux_write();
            }
            dot.attr("cy", &cy);
        }
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        if let Some(host) = self.host.upgrade() {
            host.press_registered.set(false);
        }
        self.guards.take();
        self.svg.remove();
        let el = &self.el;
        let classes = el.class_list();
        let _ = classes.remove_2(MARKERS[0], MARKERS[1]);
        if self.relative {
            let _ = classes.remove_1(MARKERS[2]);
        }
        let _ = el.remove_attribute("data-hover");
        let _ = el.remove_attribute("data-morph-painted");
        if !self.resolved.explicit {
            if el.get_attribute("data-morph").as_deref() == Some(self.resolved.mode) {
                let _ = el.remove_attribute("data-morph");
            }
            let _ = el.remove_attribute("data-auto-morph");
        }
        let style = el.style();
        let empty = style.length() == 0;
        for (name, value) in &self.original {
            if !(value.is_empty() && empty) {
                dom::set_style_prop(&style, name, value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MutationScope::{Document, Isolated};
    use StructureInvalidation::Scoped;

    #[test]
    fn compaction_requires_a_large_registry_with_at_least_half_dead_hosts() {
        assert!(!should_compact_hosts(64, 0));
        assert!(should_compact_hosts(65, 32));
        assert!(!should_compact_hosts(65, 33));
        assert!(should_compact_hosts(66, 33));
        assert!(!should_compact_hosts(100, usize::MAX));
    }

    #[test]
    fn idle_and_expired_presses_do_not_wake_the_browser_clock() {
        release_pressed_hosts();
        ENGINE.with(|engine| engine.pressed_hosts.borrow_mut().push(Weak::new()));
        release_pressed_hosts();
        ENGINE.with(|engine| assert!(engine.pressed_hosts.borrow().is_empty()));
    }

    fn record(scope: MutationScope<char>, added: u32, removed: u32) -> StructuralRecord<char> {
        StructuralRecord {
            scope,
            added,
            removed,
        }
    }

    #[test]
    fn empty_delivery_leaves_layout_valid() {
        assert_eq!(
            classify_structural_mutations::<char>([]),
            StructureInvalidation::None
        );
    }

    #[test]
    fn additions_alone_leave_layout_valid() {
        let records = [record(Document, 2, 0), record(Isolated('A'), 1, 0)];
        assert_eq!(
            classify_structural_mutations(records),
            StructureInvalidation::None
        );
    }

    #[test]
    fn removals_alone_leave_layout_valid() {
        let records = [record(Isolated('A'), 0, 1), record(Document, 0, 2)];
        assert_eq!(
            classify_structural_mutations(records),
            StructureInvalidation::None
        );
    }

    #[test]
    fn no_op_records_leave_layout_valid() {
        let records = [record(Document, 0, 0), record(Isolated('A'), 0, 0)];
        assert_eq!(
            classify_structural_mutations(records),
            StructureInvalidation::None
        );
    }

    #[test]
    fn isolated_replacement_invalidates_its_container() {
        let records = [record(Isolated('A'), 2, 1)];
        assert_eq!(classify_structural_mutations(records), Scoped(vec!['A']));
    }

    #[test]
    fn isolated_containers_are_deduplicated_in_first_seen_order() {
        let records = [
            record(Isolated('B'), 0, 2),
            record(Isolated('A'), 1, 1),
            record(Isolated('B'), 2, 0),
            record(Isolated('C'), 0, 0),
            record(Isolated('A'), 1, 0),
        ];
        assert_eq!(
            classify_structural_mutations(records),
            Scoped(vec!['B', 'A'])
        );
    }

    #[test]
    fn move_between_isolated_containers_invalidates_both() {
        let records = [record(Isolated('A'), 0, 1), record(Isolated('B'), 1, 0)];
        assert_eq!(
            classify_structural_mutations(records),
            Scoped(vec!['A', 'B'])
        );
    }

    #[test]
    fn active_document_record_widens_an_isolated_move() {
        let records = [record(Isolated('A'), 1, 1), record(Document, 1, 0)];
        assert_eq!(
            classify_structural_mutations(records),
            StructureInvalidation::Document
        );
    }

    #[test]
    fn unisolated_swap_invalidates_the_document() {
        let records = [record(Document, 0, 1), record(Document, 1, 0)];
        assert_eq!(
            classify_structural_mutations(records),
            StructureInvalidation::Document
        );
    }

    #[test]
    fn no_op_document_record_does_not_widen_an_isolated_move() {
        let records = [
            record(Isolated('A'), 0, 1),
            record(Document, 0, 0),
            record(Isolated('A'), 1, 0),
        ];
        assert_eq!(classify_structural_mutations(records), Scoped(vec!['A']));
    }

    #[test]
    fn layout_counters_advance_while_the_environment_is_borrowed() {
        ENGINE.with(|engine| {
            let _guard = engine.environment.borrow_mut();
            let epoch = engine.layout_epoch.get();
            let scoped = engine.scoped_invalidations.get();
            engine.record_scoped_invalidation();
            assert_eq!(engine.layout_epoch.get(), epoch);
            assert_eq!(engine.scoped_invalidations.get(), scoped + 1);
            engine.bump_document_layout_epoch();
            assert_eq!(engine.layout_epoch.get(), epoch + 1);
            assert_eq!(engine.scoped_invalidations.get(), scoped + 1);
        });
    }

    #[test]
    fn class_comparison_ignores_only_marker_classes_and_doc_hidden() {
        assert!(same_class_set_except_markers(
            Some("v-btn v-morph-host"),
            Some("v-morph-live v-btn v-morph-rel -doc-hidden")
        ));
        assert!(same_class_set_except_markers(
            Some("a b v-morph-host"),
            Some("b a b -doc-hidden")
        ));
        assert!(same_class_set_except_markers(None, Some("v-morph-host")));
        assert!(!same_class_set_except_markers(
            Some("v-btn v-morph-host"),
            Some("v-btn -ghost v-morph-host")
        ));
        assert!(!same_class_set_except_markers(
            Some("v-btn"),
            Some("v-select")
        ));
    }

    #[test]
    fn shape_rendering_uses_precision_at_rest_and_auto_while_active() {
        assert_eq!(desired_shape_rendering(false, false), "geometricPrecision");
        assert_eq!(desired_shape_rendering(false, true), "auto");
        assert_eq!(desired_shape_rendering(true, false), "geometricPrecision");
        assert_eq!(desired_shape_rendering(true, true), "geometricPrecision");
    }

    #[test]
    fn should_remeasure_initial_press_and_layout_changes() {
        assert!(should_remeasure(
            false, 0.0, false, false, false, false, false
        ));
        assert!(should_remeasure(
            false, 0.0, true, false, false, false, false
        ));
        assert!(should_remeasure(
            true, 1.0, false, true, false, false, false
        ));
        assert!(should_remeasure(
            true, 1.0, false, false, false, false, true
        ));
        assert!(should_remeasure(true, 1.0, true, false, false, false, true));
    }

    #[test]
    fn should_remeasure_still_host_skips_polling() {
        assert!(!should_remeasure(
            true, 200.0, true, false, true, false, false
        ));
        assert!(!should_remeasure(
            true, 200.0, true, false, false, true, false
        ));
        assert!(!should_remeasure(
            true, 2000.0, true, false, true, true, false
        ));
    }

    #[test]
    fn should_remeasure_polls_near_at_120ms_and_active_at_250ms() {
        assert!(!should_remeasure(
            true, 100.0, false, false, true, false, false
        ));
        assert!(should_remeasure(
            true, 120.0, false, false, true, false, false
        ));
        assert!(!should_remeasure(
            true, 200.0, false, false, false, true, false
        ));
        assert!(should_remeasure(
            true, 250.0, false, false, false, true, false
        ));
    }

    #[test]
    fn should_remeasure_resting_host_does_not_poll() {
        assert!(!should_remeasure(
            true, 1000.0, false, false, false, false, false
        ));
    }

    #[test]
    fn clear_recognizes_modern_zero_alpha_color_functions() {
        assert!(clear(""));
        assert!(clear("transparent"));
        assert!(clear("none"));
        assert!(clear("NONE"));
        assert!(clear("rgba(0, 0, 0, 0)"));
        assert!(clear("oklab(0 0 0 / 0)"));
        assert!(clear("oklch(0 0 0 / 0%)"));
        assert!(clear("oklch(0.5 0.1 120 / 0)"));
        assert!(clear("color(srgb 0 0 0 / 0)"));
        assert!(clear("color(srgb 1 0 0 / 0.0)"));
        assert!(clear("hsla(0, 0%, 0%, 0)"));
        assert!(!clear("rgb(240, 164, 204)"));
        assert!(!clear("oklab(0.360425 -0.00021 -0.00764)"));
        assert!(!clear("oklab(0.966 -0.001 0 / 0.1)"));
        assert!(!clear("rgba(0, 0, 0, 0.2)"));
    }

    #[test]
    fn should_mark_painted_handles_fill_mode_preservation_and_animated_colors() {
        let fill = Resolved {
            mode: "fill",
            tier: TierName::Pill,
            explicit: false,
        };
        let both = Resolved {
            mode: "both",
            tier: TierName::Pill,
            explicit: true,
        };
        let stroke = Resolved {
            mode: "stroke",
            tier: TierName::Pill,
            explicit: false,
        };
        assert!(should_mark_painted(
            fill,
            "rgb(240, 164, 204)",
            false,
            false
        ));
        assert!(should_mark_painted(both, "var(--v-pink)", false, false));
        assert!(!should_mark_painted(fill, "transparent", false, false));
        assert!(!should_mark_painted(fill, "oklab(0 0 0 / 0)", false, false));
        assert!(!should_mark_painted(
            stroke,
            "rgb(240, 164, 204)",
            true,
            false
        ));
        assert!(!should_mark_painted(fill, "rgb(240, 164, 204)", true, true));
        assert!(should_mark_painted(fill, "transparent", true, false));
        assert!(should_mark_painted(both, "oklab(0 0 0 / 0)", true, false));
    }

    #[test]
    fn morph_size_prefers_untransformed_layout_box_over_scaled_rect() {
        // Inside an opening popover at scale(0.96), a 24x24 checkbox has bounds 23.04x23.04.
        assert_eq!(resolve_morph_size(24, 24, 23.04, 23.04), (24.0, 24.0));
        // Fallback to rounded bounding rect if offset dimensions are unavailable.
        assert_eq!(resolve_morph_size(0, 0, 23.6, 18.2), (24.0, 18.0));
        assert_eq!(resolve_morph_size(0, 0, 0.0, 0.0), (0.0, 0.0));
    }
}
