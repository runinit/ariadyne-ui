//! Vertically cycling spiral image gallery with pause, direction, and direct selection controls.
//!
//! Ported from `upstream/registry/cojeev/ui/infinite-spiral.tsx` and
//! `upstream/registry/cojeev/styles/infinite-spiral.css`.

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, frame};
#[cfg(target_arch = "wasm32")]
use crate::ui::reference_gallery::{gallery_offset, spiral_placement};
use crate::{
    attributes::merge, motion::use_motion_visibility, ui::reference_gallery::gallery_index,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as WebElement;

/// One image card displayed along the [`InfiniteSpiral`] path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InfiniteSpiralItem {
    /// Stable identity across reordering and replacement.
    pub id: String,
    /// Image source URL.
    pub src: String,
    /// Alternative text shown in the caption.
    pub alt: String,
    /// Optional heading shown above the caption text.
    pub title: Option<String>,
    /// Optional destination of the "Explore this study ↗" link.
    pub href: Option<String>,
}

/// Direction in which the spiral cycles its cards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfiniteSpiralDirection {
    /// Advance cards upward through depth.
    #[default]
    Up,
    /// Advance cards downward through depth.
    Down,
}

#[cfg(target_arch = "wasm32")]
fn collect_cards(root: &WebElement) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all("[data-spiral-card]") else {
        return Vec::new();
    };
    let mut cards = Vec::with_capacity(list.length() as usize);
    for index in 0..list.length() {
        if let Some(node) = list.item(index)
            && let Ok(card) = node.dyn_into::<web_sys::HtmlElement>()
        {
            cards.push(card);
        }
    }
    cards
}

#[cfg(target_arch = "wasm32")]
fn paint_cards(cards: &[web_sys::HtmlElement], width: f64, position: f64, count: usize) {
    for (index, card) in cards.iter().enumerate() {
        let p = spiral_placement(gallery_offset(index as f64, position, count), count, width);
        let style = card.style();
        let _ = style.set_property(
            "transform",
            &format!(
                "translate(-50%,-50%) translate({}px,{}px) scale({})",
                p.x, p.y, p.scale
            ),
        );
        let _ = style.set_property("opacity", &p.opacity.to_string());
        let _ = style.set_property(
            "z-index",
            &(((p.depth + 1.0) * 100.0).round() as i32).to_string(),
        );
    }
}

/// Cycles a ring of image cards along a vertical depth spiral with accessible controls.
#[component]
pub fn InfiniteSpiral(
    /// Cards in display order.
    items: ReadSignal<Vec<InfiniteSpiralItem>>,
    /// Externally pauses spiral motion when `true`.
    #[props(default)]
    paused: bool,
    /// Cycle speed in items per second, clamped to `[0.1, 2.0]`.
    #[props(default = 0.35)]
    speed: f64,
    /// Direction of travel along the spiral.
    #[props(default)]
    direction: InfiniteSpiralDirection,
    /// Forwarded `mouseenter` handler.
    onmouseenter: Option<EventHandler<MouseEvent>>,
    /// Forwarded `mouseleave` handler.
    onmouseleave: Option<EventHandler<MouseEvent>>,
    /// Forwarded `focusin` handler.
    onfocusin: Option<EventHandler<FocusEvent>>,
    /// Forwarded `focusout` handler.
    onfocusout: Option<EventHandler<FocusEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (mount, stage) = use_motion_visibility();
    let mut selected = use_signal(|| 0usize);
    let mut local_paused = use_signal(|| false);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut position = use_hook(|| CopyValue::new(0.0f64));
    #[cfg(target_arch = "wasm32")]
    let mut host_el = use_hook(|| CopyValue::new(None::<WebElement>));
    #[cfg(target_arch = "wasm32")]
    let mut stage_el = use_signal(|| None::<WebElement>);

    let current_items = items.read();
    let count = current_items.len();
    let mut latest_count = use_hook(|| CopyValue::new(0usize));
    latest_count.set(count);

    let visibility = stage();
    let enabled = visibility.enabled;
    let running = enabled
        && visibility.in_view
        && !paused
        && !local_paused()
        && !hovered()
        && !focused()
        && count > 1;
    let rate = if speed.is_finite() {
        speed.clamp(0.1, 2.0)
    } else {
        0.35
    };
    let dir_sign = match direction {
        InfiniteSpiralDirection::Up => 1.0f64,
        InfiniteSpiralDirection::Down => -1.0f64,
    };
    let selected_val = selected();
    let active_idx = gallery_index(selected_val as f64, count);
    let active = (active_idx >= 0).then_some(active_idx as usize);
    let active_item = active.and_then(|idx| current_items.get(idx));
    let item_key = current_items
        .iter()
        .map(|item| item.id.as_str())
        .collect::<Vec<_>>()
        .join("\u{0}");

    #[cfg(target_arch = "wasm32")]
    let cached_cards =
        use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(Vec::<web_sys::HtmlElement>::new())));
    #[cfg(target_arch = "wasm32")]
    let cached_width = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(0.0_f64)));

    #[cfg(target_arch = "wasm32")]
    {
        let mut ticker = use_hook(|| CopyValue::new(None::<frame::Ticker>));
        let mut resize_observer = use_hook(|| CopyValue::new(None::<dom::Resizes>));
        let cards_for_measure = cached_cards.clone();
        let width_for_measure = cached_width.clone();
        use_effect(use_reactive((&count, &item_key), move |(cnt, _key)| {
            resize_observer.set(None);
            let Some(root) = stage_el() else {
                return;
            };
            *cards_for_measure.borrow_mut() = collect_cards(&root);
            width_for_measure.set(f64::from(root.client_width()));
            let root_for_resize = root.clone();
            let cards_for_resize = cards_for_measure.clone();
            let width_for_resize = width_for_measure.clone();
            let pos_for_resize = position;
            if let Some(observer) = dom::Resizes::new(move |_| {
                let w = f64::from(root_for_resize.client_width());
                width_for_resize.set(w);
                let cur = pos_for_resize.try_read().map_or(0.0, |p| *p);
                paint_cards(&cards_for_resize.borrow(), w, cur, cnt);
            }) {
                observer.observe(&root);
                resize_observer.set(Some(observer));
            }
            let initial_pos = position.try_read().map_or(0.0, |p| *p);
            paint_cards(
                &cards_for_measure.borrow(),
                width_for_measure.get(),
                initial_pos,
                cnt,
            );
        }));
        let cards_for_eff = cached_cards.clone();
        let width_for_eff = cached_width.clone();
        use_effect(use_reactive(
            (&running, &rate, &dir_sign, &count),
            move |(is_running, r, ds, cnt)| {
                ticker.set(None);
                let Some(_) = stage_el() else {
                    return;
                };
                if is_running {
                    let cards_for_tick = cards_for_eff.clone();
                    let width_for_tick = width_for_eff.clone();
                    let last_now = std::cell::Cell::new(dom::now());
                    let handle = frame::repeat(move |_| {
                        let now = dom::now();
                        let elapsed = now - last_now.get();
                        last_now.set(now);
                        let delta = if elapsed > 100.0 {
                            0.0
                        } else {
                            elapsed.max(0.0)
                        };
                        let mut pos_h = position;
                        let mut sel_h = selected;
                        let cur = pos_h.try_read().map_or(0.0, |p| *p);
                        let next_pos = cur + delta * 0.001 * r * ds;
                        let _ = pos_h.try_write().map(|mut p| *p = next_pos);
                        paint_cards(
                            &cards_for_tick.borrow(),
                            width_for_tick.get(),
                            next_pos,
                            cnt,
                        );
                        let next_idx = gallery_index(next_pos, cnt);
                        if next_idx >= 0 {
                            let next_u = next_idx as usize;
                            if sel_h.try_read().is_ok_and(|s| *s != next_u) {
                                let _ = sel_h.try_write().map(|mut s| *s = next_u);
                            }
                        }
                    });
                    ticker.set(Some(handle));
                }
            },
        ));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (rate, dir_sign, item_key);
    }

    #[cfg(target_arch = "wasm32")]
    let cards_for_choose = cached_cards.clone();
    #[cfg(target_arch = "wasm32")]
    let width_for_choose = cached_width.clone();
    let choose = use_callback(move |index: isize| {
        let cnt = *latest_count.peek();
        let next = gallery_index(index as f64, cnt);
        if next < 0 {
            return;
        }
        local_paused.set(true);
        position.set(next as f64);
        selected.set(next as usize);
        #[cfg(target_arch = "wasm32")]
        {
            let cards = cards_for_choose.borrow();
            if !cards.is_empty() {
                paint_cards(&cards, width_for_choose.get(), next as f64, cnt);
            }
        }
    });

    let pause_label = if !enabled {
        "Motion is still"
    } else if local_paused() || paused {
        "Resume spiral"
    } else {
        "Pause spiral"
    };

    let base = attributes!(div {
        class: "v-infinite-spiral",
        "data-slot": "infinite-spiral",
        "data-running": if running { "true" } else { "false" },
        onmounted: move |event: MountedEvent| {
            mount.call(event.clone());
            #[cfg(target_arch = "wasm32")]
            {
                host_el.set(event.data().downcast::<WebElement>().cloned());
            }
        },
        onmouseenter: move |event: MouseEvent| {
            hovered.set(true);
            if let Some(handler) = onmouseenter {
                handler.call(event);
            }
        },
        onmouseleave: move |event: MouseEvent| {
            hovered.set(false);
            if let Some(handler) = onmouseleave {
                handler.call(event);
            }
        },
        onfocusin: move |event: FocusEvent| {
            focused.set(true);
            if let Some(handler) = onfocusin {
                handler.call(event);
            }
        },
        onfocusout: move |event: FocusEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                let still_inside = host_el.peek().as_ref().is_some_and(|host| {
                    event
                        .data()
                        .downcast::<web_sys::FocusEvent>()
                        .and_then(|fe| fe.related_target())
                        .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                        .is_some_and(|node| host.contains(Some(&node)))
                });
                if !still_inside {
                    focused.set(false);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                focused.set(false);
            }
            if let Some(handler) = onfocusout {
                handler.call(event);
            }
        },
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            div {
                class: "v-infinite-spiral__stage",
                "aria-hidden": "true",
                onmounted: move |event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    {
                        stage_el.set(event.data().downcast::<WebElement>().cloned());
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = event;
                    }
                },
                for item in current_items.iter() {
                    img {
                        key: "{item.id}",
                        "data-spiral-card": "",
                        class: "v-infinite-spiral__card",
                        src: "{item.src}",
                        alt: "",
                    }
                }
                if current_items.is_empty() {
                    p { "No images available." }
                }
            }
            div { class: "v-infinite-spiral__caption",
                strong { "{active_item.and_then(|item| item.title.as_deref()).unwrap_or(\"Shape study\")}" }
                span { "{active_item.map_or(\"No image selected\", |item| item.alt.as_str())}" }
                if let Some(href) = active_item.and_then(|item| item.href.as_deref()) {
                    a { href: "{href}", "Explore this study ↗" }
                }
            }
            div { class: "v-infinite-spiral__controls",
                button {
                    r#type: "button",
                    onclick: move |_| choose.call(active_idx - 1),
                    disabled: count < 2,
                    aria_label: "Previous image",
                    "←"
                }
                button {
                    r#type: "button",
                    onclick: move |_| local_paused.toggle(),
                    disabled: paused || !enabled || count < 2,
                    aria_pressed: if local_paused() || paused { "true" } else { "false" },
                    "{pause_label}"
                }
                button {
                    r#type: "button",
                    onclick: move |_| choose.call(active_idx + 1),
                    disabled: count < 2,
                    aria_label: "Next image",
                    "→"
                }
            }
            div {
                class: "v-infinite-spiral__choices",
                role: "group",
                aria_label: "Select image",
                for (index, item) in current_items.iter().enumerate() {
                    button {
                        key: "{item.id}",
                        r#type: "button",
                        aria_label: format!(
                            "{:02} — Show {}",
                            index + 1,
                            item.title.as_deref().unwrap_or(item.alt.as_str())
                        ),
                        aria_pressed: if active == Some(index) { "true" } else { "false" },
                        onclick: move |_| choose.call(index as isize),
                        "{index + 1:02}"
                    }
                }
            }
        }
    }
}
