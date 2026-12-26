//! Labelled action launcher with glass, shelf and rail proximity magnification.
//!
//! Changes local application state through callbacks; it never launches native apps.

use crate::{
    attributes::{merge, style},
    motion::{BROWSER, browser::dom, use_behaviour, use_choreography},
    ui::{ScrollArea, ScrollAreaVariant, ScrollBar, ScrollDirection, ScrollOrientation},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::Cell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
#[cfg(target_arch = "wasm32")]
use web_sys::{FocusEvent, KeyboardEvent, PointerEvent};

const DEFAULT_ITEM_SIZE: f64 = 52.0;
const MIN_ITEM_SIZE: f64 = 32.0;
const MAX_ITEM_SIZE: f64 = 72.0;
const DEFAULT_MAGNIFICATION: f64 = 1.65;
const MIN_MAGNIFICATION: f64 = 1.0;
const MAX_MAGNIFICATION: f64 = 2.0;

/// Layout and interaction variant of a [`Dock`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DockVariant {
    /// Floating horizontal bar with a magnifying glass lens.
    #[default]
    Glass,
    /// Horizontal bar lifting icons above a perspective shelf plane.
    Shelf,
    /// Vertical rail with persistent labels and restrained magnification.
    Rail,
}

impl DockVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Glass => "glass",
            Self::Shelf => "shelf",
            Self::Rail => "rail",
        }
    }

    fn lift_factor(self) -> f64 {
        match self {
            Self::Shelf => 0.25,
            Self::Rail => 0.45,
            Self::Glass => 0.42,
        }
    }
}

/// One launcher action rendered inside a [`Dock`].
#[derive(Clone, PartialEq)]
pub struct DockItem {
    /// Stable identifier used for selection state and callbacks.
    pub value: String,
    /// Accessible name and visible tooltip/rail label.
    pub label: String,
    /// Icon artwork rendered inside the item visual tile.
    pub icon: Element,
    /// Prevents activation and skips the item during keyboard roving.
    pub disabled: bool,
    /// Optional compact badge layered at the corner of the icon tile.
    pub badge: Option<Element>,
    /// Optional callback invoked when this specific item is selected.
    pub on_select: Option<Callback<String>>,
}

/// Clamp a finite numeric prop into `[low, high]`, falling back when non-finite.
fn bounded(value: f64, fallback: f64, low: f64, high: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        fallback
    }
}

/// Index of the first enabled item, if any.
#[cfg(any(target_arch = "wasm32", test))]
fn first_enabled_index(disabled: &[bool]) -> Option<usize> {
    disabled.iter().position(|is_disabled| !is_disabled)
}

/// Value of the first enabled [`DockItem`], if any.
fn first_enabled_value(items: &[DockItem]) -> Option<String> {
    items
        .iter()
        .find(|item| !item.disabled)
        .map(|item| item.value.clone())
}

/// Cosine proximity scale curve over `reach`, matching upstream `scaleForDistance`.
#[cfg(any(target_arch = "wasm32", test))]
fn scale_for_distance(distance: f64, reach: f64, magnification: f64, quiet: bool) -> f64 {
    if quiet || reach <= 0.0 || distance >= reach {
        return 1.0;
    }
    let influence = ((std::f64::consts::PI * distance) / reach).cos() + 1.0;
    1.0 + (magnification - 1.0) * (influence / 2.0)
}

/// Scale vector for keyboard focus magnification: full magnification on the focused item and a
/// damped lift on its immediate neighbours.
fn focus_scales(len: usize, index: Option<usize>, magnification: f64, quiet: bool) -> Vec<f64> {
    let Some(focused) = index.filter(|_| !quiet) else {
        return vec![1.0; len];
    };
    (0..len)
        .map(|candidate| {
            let distance = candidate.abs_diff(focused);
            if distance == 0 {
                magnification
            } else if distance == 1 {
                1.0 + (magnification - 1.0) * 0.34
            } else {
                1.0
            }
        })
        .collect()
}

/// Scale applied to an item after accounting for the rail variant's restrained response.
fn item_scale_for_variant(proximity_scale: f64, variant: DockVariant) -> f64 {
    if variant == DockVariant::Rail {
        1.0 + (proximity_scale - 1.0) * 0.12
    } else {
        proximity_scale
    }
}

/// Reserved headroom above horizontal docks so magnified icons do not clip.
fn reserved_lift(item_size: f64, magnification: f64) -> i32 {
    ((magnification - 1.0) * item_size * 1.42).round() as i32
}

/// Vertical (glass/shelf) or horizontal (rail) translation for a magnified item.
fn item_lift(scale: f64, item_size: f64, variant: DockVariant) -> f64 {
    (scale - 1.0) * item_size * variant.lift_factor()
}

/// Next enabled index when moving by `+1` or `-1` with wrap-around.
#[cfg(any(target_arch = "wasm32", test))]
fn roving_move_index(disabled: &[bool], from: usize, direction: i32) -> Option<usize> {
    let len = disabled.len();
    if len == 0 || !disabled.iter().any(|is_disabled| !is_disabled) {
        return None;
    }
    let mut candidate = from as isize;
    let step = if direction >= 0 { 1isize } else { -1isize };
    let len_isize = len as isize;
    for _ in 0..len {
        candidate = (candidate + step).rem_euclid(len_isize);
        let idx = candidate as usize;
        if !disabled[idx] {
            return Some(idx);
        }
    }
    None
}

/// First (`end = false`) or last (`end = true`) enabled index for Home/End navigation.
#[cfg(any(target_arch = "wasm32", test))]
fn roving_end_index(disabled: &[bool], end: bool) -> Option<usize> {
    if end {
        disabled.iter().rposition(|is_disabled| !is_disabled)
    } else {
        first_enabled_index(disabled)
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn key_movement(key: &str, variant: DockVariant, rtl: bool) -> Option<i32> {
    if variant == DockVariant::Rail {
        match key {
            "ArrowDown" => Some(1),
            "ArrowUp" => Some(-1),
            _ => None,
        }
    } else {
        match key {
            "ArrowRight" => Some(if rtl { -1 } else { 1 }),
            "ArrowLeft" => Some(if rtl { 1 } else { -1 }),
            _ => None,
        }
    }
}

fn find_attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name == name {
            match &attr.value {
                AttributeValue::Text(text) => Some(text.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

#[cfg(target_arch = "wasm32")]
fn dock_button_index(target: Option<web_sys::EventTarget>) -> Option<(usize, HtmlElement)> {
    let target = target?;
    let element = target.dyn_into::<web_sys::Element>().ok()?;
    let button = element
        .closest("button[data-dock-index]")
        .ok()
        .flatten()?
        .dyn_into::<HtmlElement>()
        .ok()?;
    let index = button.get_attribute("data-dock-index")?.parse().ok()?;
    Some((index, button))
}

#[cfg(target_arch = "wasm32")]
fn focus_button_at(nav: &HtmlElement, index: usize) {
    if let Ok(Some(button)) = nav.query_selector(&format!("button[data-dock-index=\"{index}\"]"))
        && let Ok(html) = button.dyn_into::<HtmlElement>()
    {
        let _ = html.focus();
    }
}

#[cfg(target_arch = "wasm32")]
fn scroll_button_into_view(button: &web_sys::Element, inline: &str) {
    let Ok(func_value) =
        js_sys::Reflect::get(button, &wasm_bindgen::JsValue::from_str("scrollIntoView"))
    else {
        return;
    };
    let Ok(func) = func_value.dyn_into::<js_sys::Function>() else {
        return;
    };
    let options = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&options, &"block".into(), &"nearest".into());
    let _ = js_sys::Reflect::set(&options, &"inline".into(), &inline.into());
    let _ = js_sys::Reflect::set(&options, &"behavior".into(), &"auto".into());
    let _ = func.call1(button, &options);
}

#[cfg(target_arch = "wasm32")]
struct CaptureGuard {
    root: Signal<Option<HtmlElement>>,
    _listeners: Vec<dom::Listener>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for CaptureGuard {
    fn drop(&mut self) {
        let _ = self.root.try_write().map(|mut slot| *slot = None);
    }
}

/// A labelled action launcher with macOS-inspired proximity response.
#[component]
pub fn Dock(
    /// Launcher items rendered in order.
    items: Vec<DockItem>,
    /// Visual layout variant (`glass`, `shelf`, or `rail`).
    #[props(default)]
    variant: DockVariant,
    /// Controlled selected item value.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    /// Initial selected item value when uncontrolled.
    #[props(default)]
    default_value: Option<String>,
    /// Called with the selected item's value when an enabled item is activated.
    #[props(default)]
    on_value_change: Option<Callback<String>>,
    /// Base icon-button size, clamped to `32..=72` CSS pixels.
    #[props(default = DEFAULT_ITEM_SIZE)]
    item_size: f64,
    /// Interaction strength, clamped to `1..=2`. Rail softens this to at most `1.12×`.
    #[props(default = DEFAULT_MAGNIFICATION)]
    magnification: f64,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
) -> Element {
    let item_size = bounded(item_size, DEFAULT_ITEM_SIZE, MIN_ITEM_SIZE, MAX_ITEM_SIZE);
    let magnification = bounded(
        magnification,
        DEFAULT_MAGNIFICATION,
        MIN_MAGNIFICATION,
        MAX_MAGNIFICATION,
    );
    let item_count = items.len();
    let disabled_flags: Vec<bool> = items.iter().map(|item| item.disabled).collect();

    let mut uncontrolled_value = use_signal(|| {
        default_value
            .clone()
            .or_else(|| first_enabled_value(&items))
    });
    let active_value = value().or_else(|| uncontrolled_value.read().clone());

    let mut focus_index = use_signal(|| None::<usize>);
    let mut pointer_index = use_signal(|| None::<usize>);
    let mut scales = use_signal(|| vec![1.0; item_count]);

    // Keep scales length aligned when items are added or removed.
    if scales.peek().len() != item_count {
        let mut next = scales.peek().clone();
        next.resize(item_count, 1.0);
        scales.set(next);
    }

    let choreography = use_choreography();
    let quiet = choreography().quiet;

    let explicit_dir = find_attr_text(&attributes, "dir").and_then(|dir| match dir.as_str() {
        "rtl" => Some(ScrollDirection::Rtl),
        "ltr" => Some(ScrollDirection::Ltr),
        _ => None,
    });
    let inherited_dir = use_signal(|| ScrollDirection::Ltr);
    let scroll_dir = use_memo(use_reactive!(|(explicit_dir,)| {
        match explicit_dir {
            Some(dir) => dir,
            None => inherited_dir(),
        }
    }));

    let mut root_el = use_signal(|| None::<HtmlElement>);
    let pointer_press = use_hook(|| Rc::new(Cell::new(false)));

    let items_len_sig = use_memo(use_reactive!(|(item_count,)| item_count));
    let mag_sig = use_memo(use_reactive!(|(magnification,)| magnification));
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    let size_sig = use_memo(use_reactive!(|(item_size,)| item_size));
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    let variant_sig = use_memo(use_reactive!(|(variant,)| variant));
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_variables))]
    let disabled_sig = use_memo(use_reactive!(|(disabled_flags,)| disabled_flags));

    let on_focus_item = use_callback(move |index: usize| {
        focus_index.set(Some(index));
        scales.set(focus_scales(
            items_len_sig(),
            Some(index),
            mag_sig(),
            choreography().quiet,
        ));
    });

    let on_blur_root = use_callback(move |()| {
        focus_index.set(None);
        scales.set(vec![1.0; items_len_sig()]);
    });

    let press_for_mount = Rc::clone(&pointer_press);
    let mount_root = use_behaviour(move |el: HtmlElement| {
        root_el.set(Some(el.clone()));
        #[cfg(target_arch = "wasm32")]
        {
            let press_down = Rc::clone(&press_for_mount);
            let press_up = Rc::clone(&press_for_mount);
            let press_cancel = Rc::clone(&press_for_mount);
            let press_focus = Rc::clone(&press_for_mount);
            let press_blur = Rc::clone(&press_for_mount);
            let nav_for_blur = el.clone();
            let listeners = vec![
                dom::capture(&el, "pointerdown", move |event: PointerEvent| {
                    press_down.set(!event.default_prevented());
                }),
                dom::capture(&el, "pointerup", move |_: PointerEvent| {
                    press_up.set(false);
                }),
                dom::capture(&el, "pointercancel", move |_: PointerEvent| {
                    press_cancel.set(false);
                }),
                dom::capture(&el, "focus", move |event: FocusEvent| {
                    if let Some((index, button)) = dock_button_index(event.target()) {
                        on_focus_item.call(index);
                        if !press_focus.get() {
                            let inline = if *variant_sig.peek() == DockVariant::Rail {
                                "nearest"
                            } else {
                                "center"
                            };
                            scroll_button_into_view(&button, inline);
                        }
                    }
                }),
                dom::capture(&el, "blur", move |event: FocusEvent| {
                    let related = event.related_target();
                    let still_inside = related
                        .as_ref()
                        .and_then(|t| t.dyn_ref::<web_sys::Node>())
                        .is_some_and(|node| nav_for_blur.contains(Some(node)));
                    if !still_inside {
                        press_blur.set(false);
                        on_blur_root.call(());
                    }
                }),
            ];
            CaptureGuard {
                root: root_el,
                _listeners: listeners,
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&el, &press_for_mount, &on_focus_item, &on_blur_root);
        }
    });

    // Observe inherited `dir` changes on this element and its ancestors when `dir` is unset.
    let mut dir_observer = use_hook(|| CopyValue::new(None::<dom::Mutations>));
    use_effect(use_reactive!(|(explicit_dir,)| {
        dir_observer.set(None);
        if !BROWSER || explicit_dir.is_some() {
            return;
        }
        let Some(el) = root_el() else { return };
        let mut inherited = inherited_dir;
        let mut read = {
            let el = el.clone();
            move || {
                use dom::ElementExt;
                let next = if el.computed("direction") == "rtl" {
                    ScrollDirection::Rtl
                } else {
                    ScrollDirection::Ltr
                };
                if *inherited.peek() != next {
                    inherited.set(next);
                }
            }
        };
        read();
        if let Some(observer) = dom::Mutations::new(move |_| read()) {
            use dom::ElementExt;
            observer.attributes(&el, &["dir"]);
            for ancestor in el.ancestors() {
                observer.attributes(&ancestor, &["dir"]);
            }
            dir_observer.set(Some(observer));
        }
    }));

    let press_leave = Rc::clone(&pointer_press);
    let handle_pointer_leave = move |_: Event<PointerData>| {
        press_leave.set(false);
        pointer_index.set(None);
        scales.set(focus_scales(
            items_len_sig(),
            *focus_index.peek(),
            mag_sig(),
            choreography().quiet,
        ));
    };

    let handle_pointer_move = move |#[allow(unused_variables)] event: Event<PointerData>| {
        #[cfg(target_arch = "wasm32")]
        {
            let is_quiet = choreography().quiet;
            let data = event.data();
            let pe = data.downcast::<PointerEvent>();
            if pe.is_some_and(|e| e.default_prevented())
                || is_quiet
                || data.pointer_type() == "touch"
            {
                return;
            }
            let Some(nav) = root_el.peek().clone() else {
                return;
            };
            let (client_x, client_y) = pe.map_or_else(
                || {
                    let c = data.client_coordinates();
                    (c.x, c.y)
                },
                dom::position,
            );
            let axis_is_x = *variant_sig.peek() != DockVariant::Rail;
            let pointer = if axis_is_x { client_x } else { client_y };
            let reach = *size_sig.peek() * 1.7;
            let current_mag = *mag_sig.peek();
            let disabled = disabled_sig.peek();
            let mut closest_index: Option<usize> = None;
            let mut closest_distance = f64::INFINITY;
            let mut next = Vec::with_capacity(disabled.len());
            for (index, is_disabled) in disabled.iter().enumerate() {
                if *is_disabled {
                    next.push(1.0);
                    continue;
                }
                let distance = nav
                    .query_selector(&format!("button[data-dock-index=\"{index}\"]"))
                    .ok()
                    .flatten()
                    .map_or(f64::INFINITY, |button| {
                        let bounds = button.get_bounding_client_rect();
                        let center = if axis_is_x {
                            bounds.left() + bounds.width() / 2.0
                        } else {
                            bounds.top() + bounds.height() / 2.0
                        };
                        (pointer - center).abs()
                    });
                if distance < closest_distance {
                    closest_distance = distance;
                    closest_index = Some(index);
                }
                next.push(scale_for_distance(distance, reach, current_mag, is_quiet));
            }
            pointer_index.set(closest_index.filter(|_| closest_distance <= reach));
            scales.set(next);
        }
    };

    let handle_key_down = move |#[allow(unused_variables)] event: Event<KeyboardData>| {
        #[cfg(target_arch = "wasm32")]
        {
            let data = event.data();
            let ke = data.downcast::<KeyboardEvent>();
            if ke.is_some_and(|e| e.default_prevented()) {
                return;
            }
            let Some(nav) = root_el.peek().clone() else {
                return;
            };
            let target = ke.and_then(|e| e.target());
            let Some((index, _)) = dock_button_index(target) else {
                return;
            };
            use dom::ElementExt;
            let rtl = nav.computed("direction") == "rtl";
            let key = ke.map(|e| e.key()).unwrap_or_default();
            let disabled = disabled_sig.peek();
            let current_variant = *variant_sig.peek();
            if let Some(movement) = key_movement(&key, current_variant, rtl) {
                event.prevent_default();
                if let Some(next_index) = roving_move_index(&disabled, index, movement) {
                    focus_button_at(&nav, next_index);
                }
                return;
            }
            if key == "Home" || key == "End" {
                event.prevent_default();
                if let Some(next_index) = roving_end_index(&disabled, key == "End") {
                    focus_button_at(&nav, next_index);
                }
            }
        }
    };

    let tab_value = items
        .iter()
        .find(|item| !item.disabled && active_value.as_deref() == Some(item.value.as_str()))
        .map(|item| item.value.clone())
        .or_else(|| first_enabled_value(&items));

    let has_aria_label = attributes.iter().any(|attr| attr.name == "aria-label");
    let has_aria_labelledby = attributes.iter().any(|attr| attr.name == "aria-labelledby");
    let mut base = vec![
        Attribute::new("data-slot", "dock", None, false),
        Attribute::new("data-variant", variant.as_str(), None, false),
        Attribute::new("data-motion", if quiet { "off" } else { "on" }, None, false),
        Attribute::new("class", "v-dock", None, false),
        style("--dock-item-size", format!("{item_size}px")),
        style("--dock-magnification", format!("{magnification}")),
        style(
            "--dock-reserved-lift",
            format!("{}px", reserved_lift(item_size, magnification)),
        ),
    ];
    if !has_aria_label && !has_aria_labelledby {
        base.push(Attribute::new("aria-label", "Dock", None, false));
    }
    base.extend(attributes!(nav {
        onmounted: move |event| mount_root.call(event),
        onpointermove: handle_pointer_move,
        onpointerleave: handle_pointer_leave,
        onkeydown: handle_key_down,
    }));

    let current_scales = scales();
    let current_pointer = pointer_index();
    let current_focus = focus_index();

    let viewport_attributes = vec![
        Attribute::new("role", AttributeValue::None, None, false),
        Attribute::new("aria-label", AttributeValue::None, None, false),
        Attribute::new("tabindex", "-1", None, false),
    ];

    let viewport_wrapper = Callback::new(move |viewport: Element| {
        rsx! {
            {viewport}
            ScrollBar { orientation: ScrollOrientation::Horizontal }
        }
    });

    rsx! {
        nav { ..merge(vec![base, attributes]),
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                class: "v-dock__scroll",
                dir: scroll_dir,
                viewport_attributes,
                viewport_wrapper,
                div { "data-part": "stage",
                    if variant == DockVariant::Glass {
                        span { "data-part": "glass-lens", "aria-hidden": "true" }
                    }
                    if variant == DockVariant::Shelf {
                        span { "data-part": "shelf-plane", "aria-hidden": "true" }
                        span { "data-part": "shelf-edge", "aria-hidden": "true" }
                    }
                    if variant == DockVariant::Rail {
                        span { "data-part": "rail-spine", "aria-hidden": "true" }
                    }
                    div {
                        role: "toolbar",
                        "aria-orientation": if variant == DockVariant::Rail { "vertical" } else { "horizontal" },
                        "data-part": "items",
                        for (index, item) in items.into_iter().enumerate() {
                            {
                                let proximity_scale = current_scales.get(index).copied().unwrap_or(1.0);
                                let scale = item_scale_for_variant(proximity_scale, variant);
                                let lift = item_lift(scale, item_size, variant);
                                let z_index = (scale * 100.0).round() as i32;
                                let is_active = active_value.as_deref() == Some(item.value.as_str());
                                let engaged = current_pointer == Some(index) || current_focus == Some(index);
                                let is_tab_stop = !item.disabled && tab_value.as_deref() == Some(item.value.as_str());
                                let item_value = item.value.clone();
                                let item_label = item.label.clone();
                                let item_disabled = item.disabled;
                                let item_on_select = item.on_select;
                                rsx! {
                                    span {
                                        key: "{item.value}",
                                        "data-part": "lane",
                                        "data-active": is_active.then_some("true"),
                                        "data-engaged": engaged.then_some("true"),
                                        button {
                                            r#type: "button",
                                            "data-part": "item",
                                            "data-dock-index": "{index}",
                                            disabled: item_disabled,
                                            "aria-label": "{item_label}",
                                            "aria-pressed": if is_active { "true" } else { "false" },
                                            tabindex: if is_tab_stop { "0" } else { "-1" },
                                            style: "--dock-item-scale:{scale};--dock-item-lift:{lift}px;z-index:{z_index}",
                                            onclick: move |_| {
                                                if item_disabled {
                                                    return;
                                                }
                                                if value.peek().is_none() {
                                                    uncontrolled_value.set(Some(item_value.clone()));
                                                }
                                                if let Some(cb) = on_value_change {
                                                    cb.call(item_value.clone());
                                                }
                                                if let Some(cb) = item_on_select {
                                                    cb.call(item_value.clone());
                                                }
                                            },
                                            span { "data-part": "visual", "aria-hidden": "true",
                                                span { "data-part": "icon", {item.icon} }
                                                if let Some(badge) = item.badge {
                                                    span { "data-part": "badge", {badge} }
                                                }
                                            }
                                            span { "data-part": "label", "aria-hidden": "true", "{item.label}" }
                                        }
                                        span { "data-part": "active-indicator", "aria-hidden": "true" }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_clamps_and_handles_non_finite() {
        assert_eq!(bounded(500.0, 52.0, 32.0, 72.0), 72.0);
        assert_eq!(bounded(10.0, 52.0, 32.0, 72.0), 32.0);
        assert_eq!(bounded(48.0, 52.0, 32.0, 72.0), 48.0);
        assert_eq!(bounded(f64::NAN, 1.65, 1.0, 2.0), 1.65);
        assert_eq!(bounded(f64::INFINITY, 1.65, 1.0, 2.0), 1.65);
        assert_eq!(bounded(f64::NEG_INFINITY, 1.65, 1.0, 2.0), 1.65);
    }

    #[test]
    fn reserved_lift_and_variant_scales_match_upstream() {
        assert_eq!(reserved_lift(52.0, 1.65), 48);
        assert_eq!(reserved_lift(72.0, 1.65), 66);
        assert_eq!(reserved_lift(52.0, 1.0), 0);
        assert!((item_scale_for_variant(1.65, DockVariant::Glass) - 1.65).abs() < 1e-12);
        assert!((item_scale_for_variant(1.65, DockVariant::Shelf) - 1.65).abs() < 1e-12);
        assert!((item_scale_for_variant(2.0, DockVariant::Rail) - 1.12).abs() < 1e-12);
        assert!((item_lift(1.5, 40.0, DockVariant::Shelf) - 5.0).abs() < 1e-12);
        assert!((item_lift(1.5, 40.0, DockVariant::Rail) - 9.0).abs() < 1e-12);
        assert!((item_lift(1.5, 40.0, DockVariant::Glass) - 8.4).abs() < 1e-12);
    }

    #[test]
    fn scale_for_distance_uses_cosine_falloff_and_respects_quiet() {
        let reach = 52.0 * 1.7;
        assert!((scale_for_distance(0.0, reach, 1.65, false) - 1.65).abs() < 1e-12);
        assert!((scale_for_distance(reach / 2.0, reach, 1.65, false) - 1.325).abs() < 1e-12);
        assert_eq!(scale_for_distance(reach, reach, 1.65, false), 1.0);
        assert_eq!(scale_for_distance(reach + 10.0, reach, 1.65, false), 1.0);
        assert_eq!(scale_for_distance(0.0, reach, 1.65, true), 1.0);
        assert_eq!(scale_for_distance(0.0, 0.0, 1.65, false), 1.0);
    }

    #[test]
    fn focus_scales_magnifies_focused_and_immediate_neighbours() {
        assert_eq!(focus_scales(5, None, 1.65, false), vec![1.0; 5]);
        assert_eq!(focus_scales(5, Some(2), 1.65, true), vec![1.0; 5]);
        let wave = focus_scales(5, Some(2), 1.65, false);
        assert_eq!(wave[0], 1.0);
        assert!((wave[1] - (1.0 + 0.65 * 0.34)).abs() < 1e-12);
        assert_eq!(wave[2], 1.65);
        assert!((wave[3] - (1.0 + 0.65 * 0.34)).abs() < 1e-12);
        assert_eq!(wave[4], 1.0);
    }

    #[test]
    fn first_enabled_and_roving_navigation_skip_disabled_and_wrap() {
        let flags = [true, false, true, false, false];
        assert_eq!(first_enabled_index(&flags), Some(1));
        assert_eq!(roving_move_index(&flags, 1, 1), Some(3));
        assert_eq!(roving_move_index(&flags, 4, 1), Some(1));
        assert_eq!(roving_move_index(&flags, 1, -1), Some(4));
        assert_eq!(roving_end_index(&flags, false), Some(1));
        assert_eq!(roving_end_index(&flags, true), Some(4));
        assert_eq!(first_enabled_index(&[true, true]), None);
        assert_eq!(roving_move_index(&[true, true], 0, 1), None);
        assert_eq!(roving_end_index(&[true, true], true), None);
    }

    #[test]
    fn key_movement_respects_variant_and_rtl() {
        assert_eq!(
            key_movement("ArrowRight", DockVariant::Glass, false),
            Some(1)
        );
        assert_eq!(
            key_movement("ArrowLeft", DockVariant::Glass, false),
            Some(-1)
        );
        assert_eq!(
            key_movement("ArrowRight", DockVariant::Shelf, true),
            Some(-1)
        );
        assert_eq!(key_movement("ArrowLeft", DockVariant::Shelf, true), Some(1));
        assert_eq!(key_movement("ArrowUp", DockVariant::Glass, false), None);
        assert_eq!(key_movement("ArrowDown", DockVariant::Rail, false), Some(1));
        assert_eq!(key_movement("ArrowUp", DockVariant::Rail, false), Some(-1));
        assert_eq!(key_movement("ArrowRight", DockVariant::Rail, false), None);
    }
}
