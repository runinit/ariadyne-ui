//! Draggable and keyboard-accessible card reordering with layout animation.
//!
//! Exports [`Swapy`], [`SwapyItem`], and [`SwapyVariant`], plus `pub(crate)` swap reconciliation
//! helpers ported from `upstream/registry/cojeev/lib/reference-layouts.ts`.

#[cfg(target_arch = "wasm32")]
use crate::motion::{
    animation::Transition,
    browser::{
        dom::{self, Listener, StyleExt},
        lane::LiveLane,
    },
};
use crate::{attributes::merge, motion::use_motion_visibility};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    collections::{HashMap, HashSet},
    sync::atomic::{AtomicUsize, Ordering},
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

static NEXT_SWAPY_ID: AtomicUsize = AtomicUsize::new(1);

/// Cubic Bézier curve matching upstream's `motion.li` layout transition (`[0.22, 1, 0.36, 1]`).
#[cfg(target_arch = "wasm32")]
const LAYOUT_EASE: [f64; 4] = [0.22, 1.0, 0.36, 1.0];
#[cfg(target_arch = "wasm32")]
const LAYOUT_DURATION: f64 = 0.3;

/// One card displayed by [`Swapy`].
#[derive(Clone, PartialEq)]
pub struct SwapyItem {
    /// Stable identifier used for ordering, reconciliation, and `data-swap-id`.
    pub id: String,
    /// Card heading and accessible move-control label.
    pub label: String,
    /// Body content rendered inside the card.
    pub content: Element,
}

/// Layout mode of [`Swapy`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwapyVariant {
    /// Responsive two-column card grid (single column below `480px`).
    #[default]
    Grid,
    /// Single-column stacked list.
    List,
}

impl SwapyVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::List => "list",
        }
    }
}

/// Retains caller identities exactly once while reconciling additions and removals.
pub(crate) fn reconcile_swap_order(order: &[String], ids: &[String]) -> Vec<String> {
    let valid: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let mut seen: HashSet<&str> = HashSet::with_capacity(ids.len());
    let mut out = Vec::with_capacity(ids.len());
    for id in order {
        if valid.contains(id.as_str()) && seen.insert(id.as_str()) {
            out.push(id.clone());
        }
    }
    for id in ids {
        if seen.insert(id.as_str()) {
            out.push(id.clone());
        }
    }
    out
}

/// Returns a new order with `first` and `second` swapped, or an unchanged copy if either is
/// missing or equal.
pub(crate) fn swap_layout_items(order: &[String], first: &str, second: &str) -> Vec<String> {
    let mut next = order.to_vec();
    let a = next.iter().position(|id| id == first);
    let b = next.iter().position(|id| id == second);
    if let (Some(a), Some(b)) = (a, b)
        && a != b
    {
        next.swap(a, b);
    }
    next
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug)]
struct ActiveDrag {
    id: String,
    pointer: i32,
    target: Option<String>,
}

#[cfg(target_arch = "wasm32")]
struct HandleEntry {
    el: HtmlElement,
    _lost_capture: Listener,
}

#[cfg(target_arch = "wasm32")]
struct FlipLane(#[expect(dead_code, reason = "keeps LiveLane running until drop")] LiveLane);

#[cfg(target_arch = "wasm32")]
fn measure_relative(host: &HtmlElement, el: &HtmlElement) -> (f64, f64) {
    let host_rect = host.get_bounding_client_rect();
    let rect = el.get_bounding_client_rect();
    (rect.left() - host_rect.left(), rect.top() - host_rect.top())
}

#[cfg(target_arch = "wasm32")]
fn clear_transform(el: &HtmlElement) {
    el.style_to("transform", "");
    if el
        .get_attribute("style")
        .is_some_and(|s| s.trim().is_empty())
    {
        let _ = el.remove_attribute("style");
    }
}

#[cfg(target_arch = "wasm32")]
fn capture_focus_target(host: Option<&HtmlElement>) -> Option<(String, &'static str)> {
    let host = host?;
    let active = dom::document()?.active_element()?;
    if !host.contains(Some(&active)) {
        return None;
    }
    let item = active.closest("[data-swap-id]").ok().flatten()?;
    let id = item.get_attribute("data-swap-id")?;
    let selector = if active.matches(".v-swapy__handle").unwrap_or(false) {
        ".v-swapy__handle"
    } else if active
        .get_attribute("aria-label")
        .is_some_and(|label| label.ends_with(" earlier"))
    {
        ".v-swapy__controls button:first-of-type"
    } else if active
        .get_attribute("aria-label")
        .is_some_and(|label| label.ends_with(" later"))
    {
        ".v-swapy__controls button:last-of-type"
    } else {
        return None;
    };
    Some((id, selector))
}

#[cfg(target_arch = "wasm32")]
fn restore_focus_target(host: Option<&HtmlElement>, target: (String, &'static str)) {
    let Some(host) = host else { return };
    let (focus_id, selector) = target;
    let escaped = focus_id.replace('\\', "\\\\").replace('"', "\\\"");
    let query = format!("[data-swap-id=\"{escaped}\"] {selector}");
    if let Ok(Some(el)) = host.query_selector(&query)
        && let Ok(html) = el.dyn_into::<HtmlElement>()
        && !html.matches(":disabled").unwrap_or(false)
    {
        let _ = html.focus();
    }
}

#[cfg(target_arch = "wasm32")]
fn run_flip(
    ids: &[String],
    host: Option<&HtmlElement>,
    item_els: &HashMap<String, HtmlElement>,
    prev_rects: &mut CopyValue<HashMap<String, (f64, f64)>>,
    lanes: &mut CopyValue<Vec<FlipLane>>,
    animate: bool,
) {
    let Some(host) = host else { return };
    let had_running = !lanes.peek().is_empty();
    let mut from_rects = prev_rects.peek().clone();
    // Preserve live visual offsets before stopping active lanes so mid-flight redirects don't jump.
    if had_running {
        for id in ids {
            if let Some(el) = item_els.get(id) {
                from_rects.insert(id.clone(), measure_relative(host, el));
            }
        }
    }
    lanes.write().clear();
    for id in ids {
        if let Some(el) = item_els.get(id) {
            clear_transform(el);
        }
    }
    let mut next_rects = HashMap::with_capacity(ids.len());
    for id in ids {
        if let Some(el) = item_els.get(id) {
            next_rects.insert(id.clone(), measure_relative(host, el));
        }
    }
    let should_animate = animate && !from_rects.is_empty();
    let mut next_lanes = Vec::new();
    if should_animate {
        let transition = Transition::tween(LAYOUT_DURATION, LAYOUT_EASE);
        for id in ids {
            let (Some(&(px, py)), Some(&(nx, ny)), Some(el)) =
                (from_rects.get(id), next_rects.get(id), item_els.get(id))
            else {
                continue;
            };
            let dx = px - nx;
            let dy = py - ny;
            if dx.abs() <= 0.5 && dy.abs() <= 0.5 {
                continue;
            }
            el.style_to("transform", &format!("translate({dx:.2}px, {dy:.2}px)"));
            let el_anim = el.clone();
            let el_done = el.clone();
            let lane = LiveLane::new(0.0, move |t| {
                let x = dx * (1.0 - t);
                let y = dy * (1.0 - t);
                el_anim.style_to("transform", &format!("translate({x:.2}px, {y:.2}px)"));
            });
            lane.to(1.0, transition, move || {
                clear_transform(&el_done);
            });
            next_lanes.push(FlipLane(lane));
        }
    }
    prev_rects.set(next_rects);
    lanes.set(next_lanes);
}

/// Cards that swap positions through drag handles, arrow keys, or earlier/later buttons.
#[component]
pub fn Swapy(
    /// Cards available to arrange.
    items: Vec<SwapyItem>,
    /// Controlled order of item ids (reconciled with `items`).
    order: ReadSignal<Option<Vec<String>>>,
    /// Initial order when uncontrolled.
    #[props(default)]
    default_order: Vec<String>,
    /// Called with the new full order after a swap.
    #[props(default)]
    on_order_change: Callback<Vec<String>>,
    /// Responsive grid or single-column list layout.
    #[props(default)]
    variant: SwapyVariant,
    /// Disables dragging and reorder buttons.
    #[props(default)]
    disabled: bool,
    /// Extra attributes forwarded to the root `<div>`.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage) = use_motion_visibility();
    #[cfg(not(target_arch = "wasm32"))]
    let _ = stage;
    let (raw_order, set_raw_order) = use_controlled(order, default_order, on_order_change);
    let mut dragged = use_signal(|| None::<String>);
    let mut target = use_signal(|| None::<String>);
    let mut announcement = use_signal(String::new);
    let instructions_id = use_hook(|| {
        format!(
            "cojeev-swapy-instructions-{}",
            NEXT_SWAPY_ID.fetch_add(1, Ordering::Relaxed)
        )
    });

    #[cfg(target_arch = "wasm32")]
    let mut host_el = use_hook(|| CopyValue::new(None::<HtmlElement>));
    #[cfg(target_arch = "wasm32")]
    let mut drag = use_hook(|| CopyValue::new(None::<ActiveDrag>));
    #[cfg(target_arch = "wasm32")]
    let mut item_els = use_hook(|| CopyValue::new(HashMap::<String, HtmlElement>::new()));
    #[cfg(target_arch = "wasm32")]
    let mut handle_entries = use_hook(|| CopyValue::new(HashMap::<String, HandleEntry>::new()));
    #[cfg(target_arch = "wasm32")]
    let mut prev_rects = use_hook(|| CopyValue::new(HashMap::<String, (f64, f64)>::new()));
    #[cfg(target_arch = "wasm32")]
    let mut flip_lanes = use_hook(|| CopyValue::new(Vec::<FlipLane>::new()));
    #[cfg(target_arch = "wasm32")]
    let mut pending_focus = use_hook(|| CopyValue::new(None::<(String, &'static str)>));
    let mut latest_ids = use_hook(|| CopyValue::new(Vec::<String>::new()));
    let mut latest_labels = use_hook(|| CopyValue::new(HashMap::<String, String>::new()));

    let item_ids: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
    let ids = reconcile_swap_order(&raw_order(), &item_ids);
    let item_map: HashMap<&str, &SwapyItem> =
        items.iter().map(|item| (item.id.as_str(), item)).collect();
    let label_map: HashMap<String, String> = items
        .iter()
        .map(|item| (item.id.clone(), item.label.clone()))
        .collect();
    latest_ids.set(ids.clone());
    latest_labels.set(label_map);

    let end_drag = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        drag.set(None);
        if dragged.peek().is_some() {
            dragged.set(None);
        }
        if target.peek().is_some() {
            target.set(None);
        }
    });

    let perform_swap = use_callback(move |(first, second): (String, String)| {
        if disabled || first == second {
            return;
        }
        let ids = latest_ids.peek().clone();
        let next = swap_layout_items(&ids, &first, &second);
        if !next.iter().any(|id| id == &first) || !next.iter().any(|id| id == &second) {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        pending_focus.set(capture_focus_target(host_el.peek().as_ref()));
        set_raw_order.call(next.clone());
        let position = next.iter().position(|id| id == &first).map_or(1, |i| i + 1);
        let labels = latest_labels.peek();
        let label = labels.get(&first).map_or(first.as_str(), String::as_str);
        announcement.set(format!(
            "{label} moved to position {position} of {}.",
            next.len()
        ));
    });

    #[cfg(target_arch = "wasm32")]
    {
        let ids_for_flip = ids.clone();
        let variant_key = variant;
        use_effect(use_reactive(
            (&ids_for_flip, &variant_key),
            move |(ids_now, _)| {
                item_els
                    .write()
                    .retain(|id, _| ids_now.iter().any(|k| k == id));
                handle_entries
                    .write()
                    .retain(|id, _| ids_now.iter().any(|k| k == id));
                let animate = stage.peek().enabled && stage.peek().in_view;
                run_flip(
                    &ids_now,
                    host_el.peek().as_ref(),
                    &item_els.peek(),
                    &mut prev_rects,
                    &mut flip_lanes,
                    animate,
                );
                if let Some(target) = pending_focus.take() {
                    restore_focus_target(host_el.peek().as_ref(), target);
                }
            },
        ));

        use_effect(move || {
            let s = stage();
            if !(s.enabled && s.in_view) {
                flip_lanes.write().clear();
                for el in item_els.peek().values() {
                    clear_transform(el);
                }
            }
        });
    }

    let on_root_mounted = use_callback(move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        if let Some(el) = event.data().downcast::<web_sys::Element>().cloned() {
            host_el.set(Some(el.unchecked_into()));
        }
        watch.call(event);
    });

    let base = attributes!(div {
        class: "v-swapy",
        "data-slot": "swapy",
        "data-variant": variant.as_str(),
        "data-disabled": if disabled { "true" } else { "false" },
        onmounted: on_root_mounted,
    });

    let status_text = {
        let msg = announcement();
        if msg.is_empty() {
            let noun = if ids.len() == 1 { "card" } else { "cards" };
            format!("{} {noun} ready to arrange.", ids.len())
        } else {
            msg
        }
    };
    let count = ids.len();
    let current_dragged = dragged();
    let current_target = target();

    rsx! {
        div { ..merge(vec![base, attributes]),
            p { id: "{instructions_id}", class: "v-swapy__instructions",
                "Drag a handle onto another card, or use its arrow buttons to swap positions."
            }
            ol { class: "v-swapy__grid",
                for (index, id, item) in ids
                    .iter()
                    .enumerate()
                    .filter_map(|(i, id)| item_map.get(id.as_str()).map(|item| (i, id, *item)))
                {
                    {
                        let id_key = id.clone();
                        let id_item_mount = id.clone();
                        let id_handle_mount = id.clone();
                        let id_key_nav = id.clone();
                        let id_down = id.clone();
                        let id_earlier = id.clone();
                        let id_later = id.clone();
                        let prev_id = index.checked_sub(1).map(|i| ids[i].clone());
                        let next_id = (index + 1 < count).then(|| ids[index + 1].clone());
                        let is_dragged = current_dragged.as_deref() == Some(id.as_str());
                        let is_drop_target = current_target.as_deref() == Some(id.as_str())
                            && current_dragged.as_deref() != Some(id.as_str());
                        let label = item.label.clone();
                        let content = item.content.clone();
                        let index_label = format!("{:02}", index + 1);
                        let move_label = format!("Move {label}");
                        let earlier_label = format!("Move {label} earlier");
                        let later_label = format!("Move {label} later");
                        let on_item_mounted = move |event: MountedEvent| {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(el) = event.data().downcast::<web_sys::Element>().cloned() {
                                let html: HtmlElement = el.unchecked_into();
                                if let Some(host) = host_el.peek().as_ref() {
                                    let rect = measure_relative(host, &html);
                                    prev_rects
                                        .write()
                                        .entry(id_item_mount.clone())
                                        .or_insert(rect);
                                }
                                item_els.write().insert(id_item_mount.clone(), html);
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            let _ = (&event, &id_item_mount);
                        };
                        let on_handle_mounted = move |event: MountedEvent| {
                            #[cfg(target_arch = "wasm32")]
                            if let Some(el) = event.data().downcast::<web_sys::Element>().cloned() {
                                let html: HtmlElement = el.unchecked_into();
                                let lost_capture = dom::listen(
                                    &html,
                                    "lostpointercapture",
                                    move |_: web_sys::Event| end_drag.call(()),
                                );
                                handle_entries.write().insert(
                                    id_handle_mount.clone(),
                                    HandleEntry {
                                        el: html,
                                        _lost_capture: lost_capture,
                                    },
                                );
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            let _ = (&event, &id_handle_mount);
                        };
                        rsx! {
                            li {
                                key: "{id_key}",
                                class: "v-swapy__item",
                                "data-swap-id": "{id_key}",
                                "data-dragged": if is_dragged { "true" } else { "false" },
                                "data-drop-target": if is_drop_target { "true" } else { "false" },
                                onmounted: on_item_mounted,
                                div { class: "v-swapy__header",
                                    strong { "{label}" }
                                    button {
                                        r#type: "button",
                                        disabled: disabled || count < 2,
                                        class: "v-swapy__handle",
                                        aria_label: "{move_label}",
                                        aria_describedby: "{instructions_id}",
                                        onmounted: on_handle_mounted,
                                        onkeydown: move |event: KeyboardEvent| {
                                            let ids_nav = latest_ids.peek().clone();
                                            let Some(current) = ids_nav
                                                .iter()
                                                .position(|item_id| item_id == &id_key_nav)
                                            else {
                                                return;
                                            };
                                            let next_index = match event.key() {
                                                Key::ArrowLeft | Key::ArrowUp => {
                                                    current.saturating_sub(1)
                                                }
                                                Key::ArrowRight | Key::ArrowDown => {
                                                    (current + 1).min(ids_nav.len() - 1)
                                                }
                                                Key::Home => 0,
                                                Key::End => ids_nav.len() - 1,
                                                Key::Escape => {
                                                    end_drag.call(());
                                                    event.prevent_default();
                                                    return;
                                                }
                                                _ => return,
                                            };
                                            event.prevent_default();
                                            perform_swap.call((
                                                id_key_nav.clone(),
                                                ids_nav[next_index].clone(),
                                            ));
                                        },
                                        onpointerdown: move |event: PointerEvent| {
                                            if disabled
                                                || event.data().trigger_button()
                                                    != Some(dioxus::html::input_data::MouseButton::Primary)
                                            {
                                                return;
                                            }
                                            event.prevent_default();
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(pe) =
                                                event.data().downcast::<web_sys::PointerEvent>()
                                            {
                                                if pe.button() != 0 {
                                                    return;
                                                }
                                                if let Some(entry) =
                                                    handle_entries.peek().get(&id_down)
                                                {
                                                    let _ = entry.el.focus();
                                                    let _ = entry
                                                        .el
                                                        .set_pointer_capture(pe.pointer_id());
                                                }
                                                drag.set(Some(ActiveDrag {
                                                    id: id_down.clone(),
                                                    pointer: pe.pointer_id(),
                                                    target: None,
                                                }));
                                                dragged.set(Some(id_down.clone()));
                                            }
                                            #[cfg(not(target_arch = "wasm32"))]
                                            let _ = &id_down;
                                        },
                                        onpointermove: move |event: PointerEvent| {
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(pe) =
                                                event.data().downcast::<web_sys::PointerEvent>()
                                            {
                                                let Some(mut active) = drag.peek().clone() else {
                                                    return;
                                                };
                                                if active.pointer != pe.pointer_id() {
                                                    return;
                                                }
                                                let (x, y) = dom::position(pe);
                                                let next = dom::document()
                                                    .and_then(|d| {
                                                        d.element_from_point(x as f32, y as f32)
                                                    })
                                                    .and_then(|el| {
                                                        el.closest("[data-swap-id]").ok().flatten()
                                                    })
                                                    .and_then(|hit| {
                                                        let contains = host_el
                                                            .peek()
                                                            .as_ref()
                                                            .is_some_and(|h| {
                                                                h.contains(Some(&hit))
                                                            });
                                                        contains
                                                            .then(|| {
                                                                hit.get_attribute("data-swap-id")
                                                            })
                                                            .flatten()
                                                    });
                                                active.target = next.clone();
                                                drag.set(Some(active));
                                                if *target.peek() != next {
                                                    target.set(next);
                                                }
                                            }
                                            #[cfg(not(target_arch = "wasm32"))]
                                            let _ = event;
                                        },
                                        onpointerup: move |event: PointerEvent| {
                                            #[cfg(target_arch = "wasm32")]
                                            if let Some(pe) =
                                                event.data().downcast::<web_sys::PointerEvent>()
                                            {
                                                let Some(active) = drag.peek().clone() else {
                                                    return;
                                                };
                                                if active.pointer != pe.pointer_id() {
                                                    return;
                                                }
                                                if let Some(target_id) = active.target.clone() {
                                                    perform_swap.call((
                                                        active.id.clone(),
                                                        target_id,
                                                    ));
                                                }
                                                if let Some(entry) =
                                                    handle_entries.peek().get(&active.id)
                                                    && entry
                                                        .el
                                                        .has_pointer_capture(pe.pointer_id())
                                                {
                                                    let _ = entry
                                                        .el
                                                        .release_pointer_capture(pe.pointer_id());
                                                }
                                                end_drag.call(());
                                            }
                                            #[cfg(not(target_arch = "wasm32"))]
                                            let _ = event;
                                        },
                                        onpointercancel: move |_| end_drag.call(()),
                                        "⠿"
                                    }
                                }
                                div { class: "v-swapy__content", {content} }
                                div { class: "v-swapy__controls",
                                    button {
                                        r#type: "button",
                                        aria_label: "{earlier_label}",
                                        disabled: disabled || index == 0,
                                        onclick: move |_| {
                                            if let Some(prev) = &prev_id {
                                                perform_swap
                                                    .call((id_earlier.clone(), prev.clone()));
                                            }
                                        },
                                        "←"
                                    }
                                    span { aria_hidden: "true", "{index_label}" }
                                    button {
                                        r#type: "button",
                                        aria_label: "{later_label}",
                                        disabled: disabled || index + 1 == count,
                                        onclick: move |_| {
                                            if let Some(next) = &next_id {
                                                perform_swap
                                                    .call((id_later.clone(), next.clone()));
                                            }
                                        },
                                        "→"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if ids.is_empty() {
                p { "No cards to arrange." }
            }
            p { role: "status", class: "v-swapy__status", "{status_text}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{reconcile_swap_order, swap_layout_items};

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|&item| item.to_string()).collect()
    }

    /// Ported from `upstream/tests/reference-layouts.test.ts`.
    #[test]
    fn swap_preserves_every_identity_and_does_not_mutate_caller_order() {
        let source = s(&["a", "b", "c"]);
        assert_eq!(swap_layout_items(&source, "a", "c"), s(&["c", "b", "a"]));
        assert_eq!(source, s(&["a", "b", "c"]));
        assert_eq!(swap_layout_items(&source, "missing", "c"), source);
        assert_eq!(swap_layout_items(&source, "a", "a"), source);
    }

    /// Ported from `upstream/tests/reference-layouts.test.ts`.
    #[test]
    fn new_and_removed_caller_items_reconcile_without_losing_saved_ordering() {
        assert_eq!(
            reconcile_swap_order(&s(&["c", "a", "b"]), &s(&["a", "c", "d"])),
            s(&["c", "a", "d"])
        );
        assert_eq!(
            reconcile_swap_order(&s(&["a", "a", "ghost"]), &s(&["a", "b", "b"])),
            s(&["a", "b"])
        );
    }
}
