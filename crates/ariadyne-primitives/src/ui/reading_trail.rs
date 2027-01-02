//! Scroll-tracking table of contents with spine, bookmark, and overview compositions.
//!
//! Exports [`ReadingTrail`], [`ReadingTrailItem`], [`ReadingTrailPresentation`],
//! [`ReadingTrailSection`], [`ReadingTrailState`], and [`get_reading_trail_state`].

use super::{
    Button, ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger, Icon, icons,
};
use crate::attributes::attributes;
#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{
    dom::{self, ElementExt, StyleExt},
    lane::LiveLane,
};
use crate::{
    attributes::{Slot, merge},
    motion::{BROWSER, use_choreography, use_motion_visibility},
};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use std::{cell::Cell, cell::RefCell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;
use web_sys::HtmlElement;

/// One chapter destination displayed by [`ReadingTrail`].
#[derive(Clone, Debug, PartialEq)]
pub struct ReadingTrailItem {
    /// Element ID of the target section in this document.
    pub id: String,
    /// Readable chapter label rendered inside the link.
    pub label: Element,
    /// Optional chapter preview shown when a `presentation` is selected.
    pub description: Option<Element>,
}

/// Optional visual composition for a [`ReadingTrail`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ReadingTrailPresentation {
    /// Connected vertical spine with a highlighted active row.
    #[default]
    Spine,
    /// Compact bookmark card with previous/next controls and expandable contents.
    Bookmark,
    /// Multi-column chapter overview grid with descriptions.
    Overview,
}

impl ReadingTrailPresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Spine => "spine",
            Self::Bookmark => "bookmark",
            Self::Overview => "overview",
        }
    }
}

/// Measured section geometry passed to [`get_reading_trail_state`].
#[derive(Clone, Debug, PartialEq)]
pub struct ReadingTrailSection {
    /// Element ID of the section.
    pub id: String,
    /// Distance from the top of the scrollable content, in pixels.
    pub top: f64,
}

/// Active section ID and normalized reading progress (`0.0..=1.0`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadingTrailState {
    /// ID of the currently active section, or `None` when no valid sections exist.
    pub active_id: Option<String>,
    /// Reading progress from the first section to the scroll viewport's end.
    pub progress: f64,
}

/// Reading progress runs from the first section to the scroll viewport's end.
pub fn get_reading_trail_state(
    sections: &[ReadingTrailSection],
    scroll_top: f64,
    viewport_height: f64,
    scroll_height: f64,
    offset: f64,
) -> ReadingTrailState {
    let mut ordered: Vec<&ReadingTrailSection> = sections
        .iter()
        .filter(|section| section.top.is_finite())
        .collect();
    ordered.sort_by(|a, b| a.top.total_cmp(&b.top));
    let Some(first) = ordered.first() else {
        return ReadingTrailState {
            active_id: None,
            progress: 0.0,
        };
    };
    let safe = |value: f64| {
        if value.is_finite() {
            value.max(0.0)
        } else {
            0.0
        }
    };
    let end = (safe(scroll_height) - safe(viewport_height)).max(0.0);
    let position = safe(scroll_top).min(end);
    let safe_offset = safe(offset);
    let start = (first.top - safe_offset).max(0.0).min(end);
    let mut active_id = first.id.as_str();
    for section in &ordered {
        if section.top <= position + safe_offset + 1.0 {
            active_id = section.id.as_str();
        }
    }
    if end > 0.0
        && position >= end - 1.0
        && let Some(last) = ordered.last()
    {
        active_id = last.id.as_str();
    }
    let progress = if end <= start {
        1.0
    } else {
        ((position - start) / (end - start)).clamp(0.0, 1.0)
    };
    ReadingTrailState {
        active_id: Some(active_id.to_owned()),
        progress,
    }
}

/// Consolidates duplicate and empty IDs while preserving first-seen order.
fn unique_ids(items: &[ReadingTrailItem]) -> Vec<String> {
    let mut seen = Vec::new();
    for item in items {
        if !item.id.is_empty() && !seen.contains(&item.id) {
            seen.push(item.id.clone());
        }
    }
    seen
}

/// Formats a normalized progress value (`0.0..=1.0`) for `<progress value="...">`.
///
/// Multiplies by `100.0` directly to match IEEE-754 `value={state.progress * 100}`.
fn format_progress_value(progress: f64) -> String {
    format!("{}", progress * 100.0)
}

fn hex_digit(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => '0',
    }
}

/// Matches ECMAScript `encodeURIComponent` for fragment identifiers.
fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z'
            | b'a'..=b'z'
            | b'0'..=b'9'
            | b'-'
            | b'_'
            | b'.'
            | b'!'
            | b'~'
            | b'*'
            | b'\''
            | b'('
            | b')' => out.push(byte as char),
            _ => {
                out.push('%');
                out.push(hex_digit(byte >> 4));
                out.push(hex_digit(byte & 0x0f));
            }
        }
    }
    out
}

fn is_plain_primary_click(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    if event
        .data()
        .downcast::<web_sys::MouseEvent>()
        .is_some_and(|e| e.default_prevented())
    {
        return false;
    }
    if event.data().trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary) {
        return false;
    }
    let modifiers = event.data().modifiers();
    !(modifiers.meta() || modifiers.ctrl() || modifiers.shift() || modifiers.alt())
}

#[derive(Clone, Copy, Hash)]
enum JumpDirection {
    Previous,
    Next,
}

impl JumpDirection {
    fn title(self) -> &'static str {
        match self {
            Self::Previous => "Previous chapter",
            Self::Next => "Next chapter",
        }
    }

    fn icon(self) -> super::IconData {
        match self {
            Self::Previous => icons::ARROW_LEFT,
            Self::Next => icons::ARROW_RIGHT,
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct FocusRestore {
    target: HtmlElement,
    _listener: dom::Listener,
}

#[cfg(target_arch = "wasm32")]
impl Drop for FocusRestore {
    fn drop(&mut self) {
        if self.target.get_attribute("tabindex").as_deref() == Some("-1") {
            let _ = self.target.remove_attribute("tabindex");
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn set_location_hash(fragment: &str) {
    let Some(window) = dom::window() else { return };
    let Ok(location) = js_sys::Reflect::get(&window, &JsValue::from_str("location")) else {
        return;
    };
    let current = js_sys::Reflect::get(&location, &JsValue::from_str("hash"))
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default();
    if current == fragment {
        return;
    }
    let Ok(history) = js_sys::Reflect::get(&window, &JsValue::from_str("history")) else {
        return;
    };
    let state =
        js_sys::Reflect::get(&history, &JsValue::from_str("state")).unwrap_or(JsValue::NULL);
    let Ok(push_state_val) = js_sys::Reflect::get(&history, &JsValue::from_str("pushState")) else {
        return;
    };
    if let Some(push_state) = push_state_val.dyn_ref::<js_sys::Function>() {
        let _ = push_state.call3(
            &history,
            &state,
            &JsValue::from_str(""),
            &JsValue::from_str(fragment),
        );
    }
}

#[cfg(target_arch = "wasm32")]
fn scroll_container_to(container: &HtmlElement, top: f64, behavior: &str) {
    let Ok(func_val) = js_sys::Reflect::get(container, &JsValue::from_str("scrollTo")) else {
        return;
    };
    let Some(func) = func_val.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opts, &JsValue::from_str("top"), &JsValue::from_f64(top));
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("behavior"),
        &JsValue::from_str(behavior),
    );
    let _ = func.call1(container, &opts);
}

#[cfg(target_arch = "wasm32")]
fn scroll_into_view(target: &WebElement, behavior: &str) {
    let Ok(func_val) = js_sys::Reflect::get(target, &JsValue::from_str("scrollIntoView")) else {
        return;
    };
    let Some(func) = func_val.dyn_ref::<js_sys::Function>() else {
        return;
    };
    let opts = js_sys::Object::new();
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("behavior"),
        &JsValue::from_str(behavior),
    );
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("block"),
        &JsValue::from_str("start"),
    );
    let _ = js_sys::Reflect::set(
        &opts,
        &JsValue::from_str("inline"),
        &JsValue::from_str("nearest"),
    );
    let _ = func.call1(target, &opts);
}

#[cfg(target_arch = "wasm32")]
fn focus_prevent_scroll(target: &HtmlElement) {
    let opts = web_sys::FocusOptions::new();
    opts.set_prevent_scroll(true);
    let _ = target.focus_with_options(&opts);
}

#[cfg(target_arch = "wasm32")]
fn parse_css_length_px(value: &str, percent_base: f64) -> f64 {
    let trimmed = value.trim();
    if let Some(num) = trimmed.strip_suffix('%') {
        num.trim().parse::<f64>().unwrap_or(0.0) * (percent_base / 100.0)
    } else if let Some(num) = trimmed.strip_suffix("px") {
        num.trim().parse::<f64>().unwrap_or(0.0)
    } else {
        trimmed.parse::<f64>().unwrap_or(0.0)
    }
}

#[cfg(target_arch = "wasm32")]
fn resolve_scroll_root(id: Option<&str>) -> Option<HtmlElement> {
    let id = id?;
    dom::document()?
        .get_element_by_id(id)?
        .dyn_into::<HtmlElement>()
        .ok()
}

#[cfg(target_arch = "wasm32")]
fn section_targets(ids: &[String], scroll_root: Option<&HtmlElement>) -> Vec<HtmlElement> {
    let Some(doc) = dom::document() else {
        return Vec::new();
    };
    ids.iter()
        .filter_map(|id| {
            let el = doc.get_element_by_id(id)?.dyn_into::<HtmlElement>().ok()?;
            if let Some(root) = scroll_root
                && !root.contains(Some(&el))
            {
                return None;
            }
            Some(el)
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
struct TrailWatcher {
    disposed: Rc<Cell<bool>>,
    frame_id: Rc<Cell<Option<i32>>>,
    _raf_cb: Closure<dyn FnMut(f64)>,
    _fonts: dom::FontsReadyGuard,
    _resize_cb: dom::Listener,
    _hashchange_cb: dom::Listener,
    _visibility_cb: dom::VisibilityChangeGuard,
    _scroller_listener: Rc<RefCell<Option<dom::Listener>>>,
    _resizes: Rc<RefCell<Option<dom::Resizes>>>,
    _observed_targets: Rc<RefCell<Vec<WebElement>>>,
    _child_mutations: Rc<RefCell<Option<dom::Mutations>>>,
    _attr_mutations: Rc<RefCell<Option<dom::Mutations>>>,
}

#[cfg(target_arch = "wasm32")]
fn sync_resize_targets(
    observer: &dom::Resizes,
    tracked: &mut Vec<WebElement>,
    desired: Vec<WebElement>,
) {
    tracked.retain(|el| {
        if desired.contains(el) {
            true
        } else {
            observer.unobserve(el);
            false
        }
    });
    for el in desired {
        if !tracked.contains(&el) {
            observer.observe(&el);
            tracked.push(el);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn collect_resize_targets(
    document: &web_sys::Document,
    root: Option<&HtmlElement>,
    host: Option<&HtmlElement>,
    ids: &[String],
) -> Vec<WebElement> {
    let mut targets = Vec::new();
    if let Some(root_el) = root {
        targets.push(root_el.clone().into());
    } else {
        if let Some(doc_el) = document.document_element() {
            targets.push(doc_el);
        }
        if let Some(body) = document.body() {
            targets.push(body.into());
        }
    }
    if let Some(host_el) = host {
        targets.push(host_el.clone().into());
    }
    for target in section_targets(ids, root) {
        targets.push(target.into());
    }
    targets
}

#[cfg(target_arch = "wasm32")]
impl Drop for TrailWatcher {
    fn drop(&mut self) {
        self.disposed.set(true);
        if let Some(id) = self.frame_id.take()
            && let Some(win) = dom::window()
        {
            let _ = win.cancel_animation_frame(id);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn start_watcher(
    ids: Vec<String>,
    offset: f64,
    scroll_root_id: Option<String>,
    host: Option<HtmlElement>,
    list: Option<HtmlElement>,
    on_measure: Callback<(ReadingTrailState, Option<f64>)>,
) -> Option<TrailWatcher> {
    let window = dom::window()?;
    dom::document()?;
    let disposed = Rc::new(Cell::new(false));
    let frame_id = Rc::new(Cell::new(None::<i32>));
    let scroller_listener = Rc::new(RefCell::new(None::<dom::Listener>));
    let observed_root = Rc::new(RefCell::new(None::<Option<HtmlElement>>));
    let resizes = Rc::new(RefCell::new(None::<dom::Resizes>));
    let observed_targets = Rc::new(RefCell::new(Vec::<WebElement>::new()));
    let child_mutations = Rc::new(RefCell::new(None::<dom::Mutations>));
    let attr_mutations = Rc::new(RefCell::new(None::<dom::Mutations>));

    let measure: Rc<dyn Fn()> = {
        let disposed = disposed.clone();
        let frame_id = frame_id.clone();
        let ids = ids.clone();
        let scroll_root_id = scroll_root_id.clone();
        let list = list.clone();
        Rc::new(move || {
            frame_id.set(None);
            if disposed.get() || dom::hidden() {
                return;
            }
            let Some(window) = dom::window() else { return };
            let Some(document) = dom::document() else {
                return;
            };
            let root = resolve_scroll_root(scroll_root_id.as_deref());
            if scroll_root_id.is_some() && root.is_none() {
                return;
            }
            let (viewport_top, position, viewport_height, scroll_height) = if let Some(root) = &root
            {
                let rect = root.get_bounding_client_rect();
                (
                    rect.top() + f64::from(root.client_top()),
                    f64::from(root.scroll_top()),
                    f64::from(root.client_height()),
                    f64::from(root.scroll_height()),
                )
            } else {
                let scroll_y = window.scroll_y().unwrap_or(0.0);
                let inner_h = window
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                let doc_h = document
                    .document_element()
                    .map_or(0.0, |el| f64::from(el.scroll_height()));
                (0.0, scroll_y, inner_h, doc_h)
            };
            let sections: Vec<ReadingTrailSection> = section_targets(&ids, root.as_ref())
                .into_iter()
                .map(|el| ReadingTrailSection {
                    id: el.id(),
                    top: el.get_bounding_client_rect().top() - viewport_top + position,
                })
                .collect();
            let mut next = get_reading_trail_state(
                &sections,
                position,
                viewport_height,
                scroll_height,
                offset,
            );
            next.progress = (next.progress * 1000.0).round() / 1000.0;

            let marker_y = list
                .as_ref()
                .filter(|el| el.is_connected())
                .and_then(|list_el| {
                    let active_idx = next
                        .active_id
                        .as_deref()
                        .and_then(|active| ids.iter().position(|id| id == active))?;
                    let selector = format!("[data-trail-index=\"{active_idx}\"]");
                    let link = list_el.query_selector(&selector).ok().flatten()?;
                    let link_rect = link.get_bounding_client_rect();
                    let list_rect = list_el.get_bounding_client_rect();
                    Some(link_rect.top() - list_rect.top() + link_rect.height() / 2.0 - 6.0)
                });

            on_measure.call((next, marker_y));
        })
    };

    let raf_cb = Closure::<dyn FnMut(f64)>::new({
        let measure = measure.clone();
        move |_| measure()
    });
    let raf_js = raf_cb.as_ref().clone();

    let schedule: Rc<dyn Fn()> = {
        let disposed = disposed.clone();
        let frame_id = frame_id.clone();
        Rc::new(move || {
            if frame_id.get().is_some() || disposed.get() {
                return;
            }
            if let Some(win) = dom::window() {
                let id = win.request_animation_frame(raf_js.unchecked_ref()).ok();
                frame_id.set(id);
            }
        })
    };

    let observe_targets: Rc<dyn Fn()> = {
        let ids = ids.clone();
        let scroll_root_id = scroll_root_id.clone();
        let host = host.clone();
        let schedule = schedule.clone();
        let resizes = resizes.clone();
        let observed_targets = observed_targets.clone();
        let scroller_listener = scroller_listener.clone();
        let observed_root = observed_root.clone();
        let child_mutations = child_mutations.clone();
        let attr_mutations = attr_mutations.clone();
        Rc::new(move || {
            let Some(document) = dom::document() else {
                return;
            };
            let Some(window) = dom::window() else { return };
            let root = resolve_scroll_root(scroll_root_id.as_deref());

            // Update scroll listener if the resolved root changed.
            let desired: Option<Option<HtmlElement>> = if scroll_root_id.is_some() {
                root.clone().map(Some)
            } else {
                Some(None)
            };
            if *observed_root.borrow() != desired {
                *observed_root.borrow_mut() = desired.clone();
                let new_listener = match desired {
                    Some(Some(ref root_el)) => {
                        let schedule = schedule.clone();
                        Some(dom::listen(root_el, "scroll", move |_: web_sys::Event| {
                            schedule();
                        }))
                    }
                    Some(None) => {
                        let schedule = schedule.clone();
                        Some(dom::listen(&window, "scroll", move |_: web_sys::Event| {
                            schedule();
                        }))
                    }
                    None => None,
                };
                *scroller_listener.borrow_mut() = new_listener;
            }

            // Keep one persistent ResizeObserver and diff only added/removed targets.
            if resizes.borrow().is_none() {
                let schedule_resize = schedule.clone();
                *resizes.borrow_mut() = dom::Resizes::new(move |_| schedule_resize());
            }
            if let Some(ref observer) = *resizes.borrow() {
                let next_targets =
                    collect_resize_targets(&document, root.as_ref(), host.as_ref(), &ids);
                sync_resize_targets(observer, &mut observed_targets.borrow_mut(), next_targets);
            }

            // Keep child-list and attribute mutations observed without watching characterData.
            if child_mutations.borrow().is_none()
                && attr_mutations.borrow().is_none()
                && let Some(target_el) = root.clone().or_else(|| document.body())
            {
                let host_for_mut = host.clone();
                let schedule_mut = schedule.clone();
                let resizes_for_mut = resizes.clone();
                let targets_for_mut = observed_targets.clone();
                let ids_for_mut = ids.clone();
                let root_id_for_mut = scroll_root_id.clone();
                let observer_slot = scroller_listener.clone();
                let obs_root_slot = observed_root.clone();
                let handle_mutation: Rc<dyn Fn(Vec<web_sys::MutationRecord>)> =
                    Rc::new(move |records| {
                        // Our progress text and marker paint must not recursively invalidate geometry.
                        let all_inside_host = records.iter().all(|record| {
                            let Some(target) = record.target() else {
                                return false;
                            };
                            host_for_mut
                                .as_ref()
                                .is_some_and(|h| h.contains(Some(&target)))
                        });
                        if all_inside_host {
                            return;
                        }
                        let Some(document) = dom::document() else {
                            return;
                        };
                        let Some(window) = dom::window() else { return };
                        let root = resolve_scroll_root(root_id_for_mut.as_deref());
                        let desired: Option<Option<HtmlElement>> = if root_id_for_mut.is_some() {
                            root.clone().map(Some)
                        } else {
                            Some(None)
                        };
                        if *obs_root_slot.borrow() != desired {
                            *obs_root_slot.borrow_mut() = desired.clone();
                            let new_listener = match desired {
                                Some(Some(ref root_el)) => {
                                    let schedule = schedule_mut.clone();
                                    Some(dom::listen(
                                        root_el,
                                        "scroll",
                                        move |_: web_sys::Event| {
                                            schedule();
                                        },
                                    ))
                                }
                                Some(None) => {
                                    let schedule = schedule_mut.clone();
                                    Some(dom::listen(
                                        &window,
                                        "scroll",
                                        move |_: web_sys::Event| {
                                            schedule();
                                        },
                                    ))
                                }
                                None => None,
                            };
                            *observer_slot.borrow_mut() = new_listener;
                        }
                        if let Some(ref ro) = *resizes_for_mut.borrow() {
                            let next_targets = collect_resize_targets(
                                &document,
                                root.as_ref(),
                                host_for_mut.as_ref(),
                                &ids_for_mut,
                            );
                            sync_resize_targets(
                                ro,
                                &mut targets_for_mut.borrow_mut(),
                                next_targets,
                            );
                        }
                        schedule_mut();
                    });
                let child_cb = handle_mutation.clone();
                if let Some(list_obs) = dom::Mutations::new(move |records| child_cb(records)) {
                    list_obs.descendant_lists(&target_el);
                    *child_mutations.borrow_mut() = Some(list_obs);
                }
                if let Some(attr_obs) = dom::Mutations::new(move |records| handle_mutation(records))
                {
                    attr_obs.subtree_attributes(&target_el, &["id", "hidden"]);
                    *attr_mutations.borrow_mut() = Some(attr_obs);
                }
            }
        })
    };

    observe_targets();

    let resize_cb = {
        let schedule = schedule.clone();
        dom::listen(&window, "resize", move |_: web_sys::Event| {
            schedule();
        })
    };
    let hashchange_cb = {
        let schedule = schedule.clone();
        dom::listen(&window, "hashchange", move |_: web_sys::Event| {
            schedule();
        })
    };
    let visibility_cb = {
        let schedule = schedule.clone();
        dom::on_visibility_change(move || {
            schedule();
        })
    };

    let fonts = {
        let disposed = disposed.clone();
        let schedule = schedule.clone();
        dom::on_fonts_ready_guard(move || {
            if !disposed.get() {
                schedule();
            }
        })
    };

    measure();

    Some(TrailWatcher {
        disposed,
        frame_id,
        _raf_cb: raf_cb,
        _fonts: fonts,
        _resize_cb: resize_cb,
        _hashchange_cb: hashchange_cb,
        _visibility_cb: visibility_cb,
        _scroller_listener: scroller_listener,
        _resizes: resizes,
        _observed_targets: observed_targets,
        _child_mutations: child_mutations,
        _attr_mutations: attr_mutations,
    })
}

fn mounted_html_element(event: &MountedEvent) -> Option<HtmlElement> {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Element>()
            .and_then(|el| el.clone().dyn_into::<HtmlElement>().ok())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = event;
        None
    }
}

/// Scroll-tracking table of contents that follows reading progress across document sections.
#[component]
pub fn ReadingTrail(
    /// Sections in this document. Duplicate and empty IDs are consolidated.
    items: ReadSignal<Vec<ReadingTrailItem>>,
    /// Accessible heading and landmark name for the trail.
    #[props(into, default = "On this page".to_owned())]
    label: String,
    /// Element ID of a mounted scroll container for a panel. Omit to track the document.
    #[props(default)]
    scroll_root: ReadSignal<Option<String>>,
    /// Activation line below the scroll viewport's top, in pixels.
    #[props(default = 24.0)]
    offset: f64,
    /// Optional visual composition (`spine`, `bookmark`, or `overview`). Omit for the plain TOC.
    presentation: Option<ReadingTrailPresentation>,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
) -> Element {
    let timing = use_choreography();
    let (visibility_mount, stage) = use_motion_visibility();
    let label_id = crate::id::use_instance_id("cojeev-reading-trail");

    let ids = use_memo(move || unique_ids(&items.read()));
    let mut state = use_signal(ReadingTrailState::default);
    let mut marker_y = use_signal(|| 16.0_f64);
    let mut measured = use_signal(|| false);
    let mut contents_open = use_signal(|| false);

    let mut host_el = use_signal(|| None::<HtmlElement>);
    let mut list_el = use_signal(|| None::<HtmlElement>);
    let mut marker_el = use_signal(|| None::<HtmlElement>);
    let mut contents_trigger_el = use_signal(|| None::<HtmlElement>);

    #[cfg(target_arch = "wasm32")]
    let mut watcher = use_hook(|| CopyValue::new(None::<TrailWatcher>));
    #[cfg(target_arch = "wasm32")]
    let mut lane = use_hook(|| CopyValue::new(None::<LiveLane>));
    #[cfg(target_arch = "wasm32")]
    let mut focus_restore = use_hook(|| CopyValue::new(None::<FocusRestore>));

    let bookmark = presentation == Some(ReadingTrailPresentation::Bookmark);
    let current_stage = stage();
    let current_timing = timing();
    let quiet = current_timing.quiet || !current_stage.enabled || !current_stage.in_view;

    let on_measure = use_callback(
        move |(next_state, next_marker_y): (ReadingTrailState, Option<f64>)| {
            if *state.peek() != next_state {
                state.set(next_state);
            }
            if !*measured.peek() {
                measured.set(true);
            }
            if let Some(y) = next_marker_y
                && (*marker_y.peek() - y).abs() > f64::EPSILON
            {
                marker_y.set(y);
            }
        },
    );

    // Observe scroll, resize, mutations, and fonts whenever tracking inputs change.
    use_effect(use_reactive(
        (&offset, &presentation),
        move |(offset, _presentation)| {
            let _ = contents_open();
            let current_ids = ids();
            let current_scroll_root = scroll_root();
            let current_host = host_el();
            let current_list = list_el();
            #[cfg(target_arch = "wasm32")]
            {
                watcher.set(None);
                if BROWSER {
                    watcher.set(start_watcher(
                        current_ids,
                        offset,
                        current_scroll_root,
                        current_host,
                        current_list,
                        on_measure,
                    ));
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (
                    BROWSER,
                    offset,
                    current_ids,
                    current_scroll_root,
                    current_host,
                    current_list,
                    on_measure,
                );
            }
        },
    ));

    // Create/dispose the marker motion lane per mounted marker element.
    use_effect(use_reactive(&bookmark, move |_bookmark| {
        let _ = contents_open();
        let current_marker = marker_el();
        #[cfg(target_arch = "wasm32")]
        {
            lane.set(None);
            if BROWSER
                && let Some(element) = current_marker
                && element.is_connected()
            {
                let initial = *marker_y.peek();
                let painter = LiveLane::new(initial, move |value| {
                    element.style_to("--trail-marker-y", &format!("{value}px"));
                });
                painter.jump(initial);
                lane.set(Some(painter));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = current_marker;
        }
    }));

    // Animate or jump the marker when its measured position or quiet state changes.
    use_effect(move || {
        let y = marker_y();
        let t = timing();
        let s = stage();
        let is_quiet = t.quiet || !s.enabled || !s.in_view;
        #[cfg(target_arch = "wasm32")]
        if let Some(painter) = lane.peek().as_ref() {
            if is_quiet {
                painter.jump(y);
            } else {
                painter.follow(y, t.transition);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (y, is_quiet);
        }
    });

    let follow = use_callback(move |(event, id): (MouseEvent, String)| {
        if !is_plain_primary_click(&event) {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Some(doc) = dom::document() else { return };
            let Some(target) = doc
                .get_element_by_id(&id)
                .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            else {
                return;
            };
            let root = resolve_scroll_root(scroll_root.peek().as_deref());
            if let Some(ref root_el) = root
                && !root_el.contains(Some(&target))
            {
                return;
            }
            event.prevent_default();
            let fragment = format!("#{}", encode_uri_component(&id));
            set_location_hash(&fragment);

            let behavior = if timing.peek().quiet || !stage.peek().enabled || !stage.peek().in_view
            {
                "instant"
            } else {
                "smooth"
            };
            if let Some(root_el) = root {
                let padding = root_el.computed("scroll-padding-top");
                let padding_top = parse_css_length_px(&padding, f64::from(root_el.client_height()));
                let margin = target.computed("scroll-margin-top");
                let margin_top = parse_css_length_px(&margin, 0.0);
                let top = target.get_bounding_client_rect().top()
                    - root_el.get_bounding_client_rect().top()
                    - f64::from(root_el.client_top())
                    + f64::from(root_el.scroll_top())
                    - padding_top
                    - margin_top;
                scroll_container_to(&root_el, top, behavior);
            } else {
                scroll_into_view(&target, behavior);
            }

            focus_restore.set(None);
            if !target.has_attribute("tabindex") {
                let _ = target.set_attribute("tabindex", "-1");
                let target_for_blur = target.clone();
                let mut restore_slot = focus_restore;
                let listener = dom::listen(&target, "blur", move |_: web_sys::Event| {
                    if target_for_blur.get_attribute("tabindex").as_deref() == Some("-1") {
                        let _ = target_for_blur.remove_attribute("tabindex");
                    }
                    restore_slot.set(None);
                });
                focus_restore.set(Some(FocusRestore {
                    target: target.clone(),
                    _listener: listener,
                }));
            }
            focus_prevent_scroll(&target);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (event, id);
        }
    });

    let on_host_mounted = use_callback(move |event: MountedEvent| {
        visibility_mount.call(event.clone());
        host_el.set(mounted_html_element(&event));
    });

    let on_list_mounted = use_callback(move |event: MountedEvent| {
        list_el.set(mounted_html_element(&event));
    });

    let on_marker_mounted = use_callback(move |event: MountedEvent| {
        marker_el.set(mounted_html_element(&event));
    });

    let on_contents_trigger_mounted = use_callback(move |event: MountedEvent| {
        contents_trigger_el.set(mounted_html_element(&event));
    });

    let on_open_change = use_callback(move |open: bool| {
        contents_open.set(open);
    });

    let on_collapsible_keydown = use_callback(move |event: KeyboardEvent| {
        if event.key() == Key::Escape && *contents_open.peek() {
            event.prevent_default();
            contents_open.set(false);
            #[cfg(target_arch = "wasm32")]
            if let Some(trigger) = contents_trigger_el.peek().as_ref() {
                let _ = trigger.focus();
            }
        }
    });

    let current_state = state();
    let current_ids = ids();
    let current_items = items();
    let active_id = if measured() {
        current_state.active_id.clone()
    } else {
        current_ids.first().cloned()
    };
    let active_index = active_id
        .as_deref()
        .and_then(|active| current_ids.iter().position(|id| id == active));
    let current_item = active_id
        .as_deref()
        .and_then(|active| current_items.iter().find(|item| item.id == active));

    let percent = (current_state.progress * 100.0).round() as i64;
    let progress_value = format_progress_value(current_state.progress);
    let progress_label = format!("{label}: reading progress");

    let track = rsx! {
        div { class: "v-reading-trail__track",
            span {
                class: "v-reading-trail__marker",
                "aria-hidden": "true",
                hidden: active_id.is_none(),
                onmounted: on_marker_mounted,
                svg {
                    view_box: "0 0 24 20",
                    path { d: "M2 8C2 3 8 1 13 2C18 2 23 5 22 10C21 15 15 18 9 17C4 17 1 13 2 8Z" }
                }
            }
            ol {
                class: "v-reading-trail__list",
                onmounted: on_list_mounted,
                for (index, id) in current_ids.iter().enumerate() {
                    {
                        let item = current_items.iter().find(|entry| &entry.id == id);
                        let is_current = active_id.as_deref() == Some(id.as_str());
                        let href = format!("#{}", encode_uri_component(id));
                        let click_id = id.clone();
                        let number = format!("{:02}", index + 1);
                        let show_description = presentation.is_some();
                        rsx! {
                            li { key: "{id}",
                                a {
                                    href: href,
                                    "data-stable-hit": "",
                                    "data-trail-index": "{index}",
                                    "aria-current": is_current.then_some("location"),
                                    onclick: move |event| follow.call((event, click_id.clone())),
                                    span { class: "v-reading-trail__number", "aria-hidden": "true", "{number}" }
                                    span { class: "v-reading-trail__chapter",
                                        span {
                                            if let Some(item) = item {
                                                {item.label.clone()}
                                            }
                                        }
                                        if show_description
                                            && let Some(description) = item.and_then(|entry| entry.description.clone())
                                        {
                                            span { class: "v-reading-trail__description",
                                                {description}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };

    let render_jump = |target_index: Option<usize>, direction: JumpDirection| -> Element {
        let title = direction.title();
        let icon = direction.icon();
        let target_id = target_index.and_then(|idx| current_ids.get(idx).cloned());
        match (target_id, active_index) {
            (Some(id), Some(_)) => {
                let href = format!("#{}", encode_uri_component(&id));
                let click_id = id.clone();
                rsx! {
                    Button {
                        variant: ButtonVariant::Outline,
                        "data-morph": "none",
                        class: "v-reading-trail__jump",
                        r#as: move |slot: Slot| {
                            let href = href.clone();
                            let click_id = click_id.clone();
                            let extra = attributes!(a {
                                href: href,
                                aria_label: title,
                                onclick: move |event: MouseEvent| follow.call((event, click_id.clone())),
                            });
                            rsx! {
                                a { ..merge(vec![slot.attributes, extra]),
                                    {slot.children}
                                }
                            }
                        },
                        Icon { icon }
                    }
                }
            }
            _ => rsx! {
                Button {
                    variant: ButtonVariant::Outline,
                    disabled: true,
                    aria_label: title,
                    class: "v-reading-trail__jump",
                    Icon { icon }
                }
            },
        }
    };

    let prev_index = active_index.and_then(|idx| idx.checked_sub(1));
    let next_index = active_index.map(|idx| idx + 1);
    let folio = match active_index {
        Some(idx) => format!("{:02}", idx + 1),
        None => "\u{2014}".to_owned(),
    };
    let is_contents_open = contents_open();
    let contents_label = if is_contents_open {
        "Hide contents"
    } else {
        "Show contents"
    };
    let contents_icon = if is_contents_open {
        icons::CHEVRON_UP
    } else {
        icons::CHEVRON_DOWN
    };

    let base = attributes!(nav {
        class: "v-reading-trail",
        "data-slot": "reading-trail",
        "data-presentation": presentation.map(ReadingTrailPresentation::as_str),
        "data-quiet": if quiet { "true" } else { "false" },
        aria_label: label.clone(),
        onmounted: on_host_mounted,
    });

    rsx! {
        nav { ..merge(vec![base, attributes]),
            div { class: "v-reading-trail__heading",
                span { id: "{label_id}", "{label}" }
                span { "aria-hidden": "true", "{percent}" "%" }
            }
            progress {
                class: "v-reading-trail__progress",
                max: "100",
                value: "{progress_value}",
                aria_label: "{progress_label}",
            }
            if bookmark {
                Collapsible {
                    open: contents_open,
                    on_open_change: on_open_change,
                    attributes: attributes!(div { onkeydown: on_collapsible_keydown }),
                    div { class: "v-reading-trail__bookmark",
                        span { class: "v-reading-trail__folio", "aria-hidden": "true", "{folio}" }
                        div { class: "v-reading-trail__current",
                            span { "Currently reading" }
                            strong {
                                if let Some(item) = current_item {
                                    {item.label.clone()}
                                } else {
                                    "Choose a chapter"
                                }
                            }
                        }
                        div { class: "v-reading-trail__arrows",
                            {render_jump(prev_index, JumpDirection::Previous)}
                            {render_jump(next_index, JumpDirection::Next)}
                        }
                    }
                    CollapsibleTrigger {
                        r#as: move |slot: Slot| {
                            let extra = attributes!(button {
                                class: "v-reading-trail__contents",
                                "data-morph": "none",
                                "data-flow": "off",
                                onmounted: on_contents_trigger_mounted,
                            });
                            rsx! {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    attributes: merge(vec![slot.attributes, extra]),
                                    {slot.children}
                                }
                            }
                        },
                        span { "{contents_label}" }
                        Icon { icon: contents_icon }
                    }
                    CollapsibleContent { {track} }
                }
            } else {
                {track}
            }
            if current_ids.is_empty() {
                p { class: "v-reading-trail__empty", "No sections to follow." }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<ReadingTrailSection> {
        vec![
            ReadingTrailSection {
                id: "start".to_owned(),
                top: 100.0,
            },
            ReadingTrailSection {
                id: "middle".to_owned(),
                top: 800.0,
            },
            ReadingTrailSection {
                id: "end".to_owned(),
                top: 1500.0,
            },
        ]
    }

    #[test]
    fn reading_progress_starts_at_the_article_and_follows_the_scrollable_range() {
        let sections = fixture();
        assert_eq!(
            get_reading_trail_state(&sections, 0.0, 600.0, 2200.0, 0.0),
            ReadingTrailState {
                active_id: Some("start".to_owned()),
                progress: 0.0,
            }
        );
        assert_eq!(
            get_reading_trail_state(&sections, 850.0, 600.0, 2200.0, 0.0),
            ReadingTrailState {
                active_id: Some("middle".to_owned()),
                progress: 0.5,
            }
        );
        assert_eq!(
            get_reading_trail_state(&sections, 2000.0, 600.0, 2200.0, 0.0),
            ReadingTrailState {
                active_id: Some("end".to_owned()),
                progress: 1.0,
            }
        );
    }

    #[test]
    fn the_last_section_becomes_current_at_the_bottom_even_when_it_cannot_reach_the_top() {
        let sections = fixture();
        assert_eq!(
            get_reading_trail_state(&sections, 1400.0, 800.0, 2200.0, 0.0),
            ReadingTrailState {
                active_id: Some("end".to_owned()),
                progress: 1.0,
            }
        );
    }

    #[test]
    fn geometry_uses_document_order_offsets_and_safe_values_for_missing_targets() {
        let mut reversed = fixture();
        reversed.reverse();
        assert_eq!(
            get_reading_trail_state(&reversed, 780.0, 600.0, 2200.0, 24.0).active_id,
            Some("middle".to_owned())
        );
        assert_eq!(
            get_reading_trail_state(&[], 200.0, 600.0, 2200.0, 24.0),
            ReadingTrailState {
                active_id: None,
                progress: 0.0,
            }
        );
        assert_eq!(
            get_reading_trail_state(
                &[ReadingTrailSection {
                    id: "bad".to_owned(),
                    top: f64::NAN,
                }],
                0.0,
                600.0,
                2200.0,
                24.0,
            ),
            ReadingTrailState {
                active_id: None,
                progress: 0.0,
            }
        );
        assert_eq!(
            get_reading_trail_state(
                &[ReadingTrailSection {
                    id: "short".to_owned(),
                    top: 0.0,
                }],
                0.0,
                800.0,
                400.0,
                24.0,
            ),
            ReadingTrailState {
                active_id: Some("short".to_owned()),
                progress: 1.0,
            }
        );
        assert_eq!(
            get_reading_trail_state(&fixture(), f64::NAN, 600.0, 2200.0, 24.0).progress,
            0.0
        );
    }
}
