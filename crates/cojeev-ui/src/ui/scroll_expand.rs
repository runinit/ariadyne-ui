//! A framed surface that expands with document scroll or controlled progress.

use crate::{attributes::merge, motion::use_motion_visibility};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[cfg(target_arch = "wasm32")]
use {
    crate::motion::browser::{
        dom::{self, ElementExt, StyleExt},
        frame,
    },
    std::{cell::RefCell, rc::Rc},
    wasm_bindgen::JsCast,
    web_sys::{Element as WebElement, HtmlElement},
};

#[cfg(any(target_arch = "wasm32", test))]
fn expansion(progress: Option<f64>, start_scale: f64, top: f64, height: f64) -> (f64, f64, f64) {
    use crate::ui::reference_effect_geometry::bounded_number;

    let start = bounded_number(start_scale, 0.65, 0.3, 1.0);
    let raw = progress.unwrap_or_else(|| (height * 0.9 - top) / (height * 0.65).max(1.0));
    let p = bounded_number(raw, 1.0, 0.0, 1.0);
    (p, start + (1.0 - start) * p, 28.0 - 12.0 * p)
}

#[cfg(target_arch = "wasm32")]
fn track(
    host: WebElement,
    progress: Option<f64>,
    start_scale: f64,
    follow_scroll: bool,
    paused: bool,
) -> Option<(Option<dom::Listener>, Option<dom::Resizes>)> {
    let window = dom::window()?;
    let surface = host.first_element_child()?.dyn_into::<HtmlElement>().ok()?;
    let paint = {
        let host = host.clone();
        let window = window.clone();
        move || {
            let height = window
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            let top = host.get_bounding_client_rect().top();
            let (p, scale, radius) = expansion(progress, start_scale, top, height);
            surface.style_to("transform", &format!("scale({scale})"));
            surface.style_to("border-radius", &format!("{radius}px"));
            host.attr("data-progress", &format!("{p:.3}"));
        }
    };
    paint();
    if paused {
        return None;
    }

    // Only the listeners own the pending frame, so dropping them cancels it.
    let pending = Rc::new(RefCell::new(None));
    let schedule = move || {
        if pending.borrow().is_none() {
            let slot = Rc::downgrade(&pending);
            let paint = paint.clone();
            *pending.borrow_mut() = Some(frame::repeat(move |_| {
                if let Some(slot) = slot.upgrade() {
                    slot.borrow_mut().take();
                    paint();
                }
            }));
        }
    };
    let scroll = follow_scroll.then(|| {
        let schedule = schedule.clone();
        dom::listen(&window, "scroll", move |_: web_sys::Event| schedule())
    });
    let resizes = dom::Resizes::new(move |_| schedule());
    if let Some(observer) = &resizes {
        observer.observe(&host);
    }
    Some((scroll, resizes))
}

/// Expands a rounded surface as it enters the viewport.
#[component]
pub fn ScrollExpand(
    /// Set a fraction from zero to one, or omit to follow document scroll.
    #[props(default)]
    progress: ReadSignal<Option<f64>>,
    /// Initial scale, bounded to the range 0.3 through 1.
    #[props(default = 0.65)]
    start_scale: ReadSignal<f64>,
    /// Suspend scroll and resize updates while still accepting controlled changes.
    #[props(default)]
    paused: ReadSignal<bool>,
    /// Content inside the expanding surface.
    children: Option<Element>,
    /// Attributes forwarded to the outer frame.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let (mount, stage) = use_motion_visibility();
    let running = stage().enabled && stage().in_view && !paused();

    #[cfg(target_arch = "wasm32")]
    let mut host = use_signal(|| None::<WebElement>);
    #[cfg(target_arch = "wasm32")]
    {
        let guards = use_hook(|| Rc::new(RefCell::new(None)));
        use_effect(move || {
            guards.borrow_mut().take();
            let Some(el) = host() else { return };
            let visibility = stage();
            let value = if visibility.enabled {
                progress()
            } else {
                Some(1.0)
            };
            let follow = visibility.in_view && value.is_none();
            *guards.borrow_mut() = track(el, value, start_scale(), follow, paused());
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (progress, start_scale);

    let base = attributes!(div {
        class: "v-scroll-expand",
        "data-slot": "scroll-expand",
        "data-running": if running { "true" } else { "false" },
        onmounted: move |event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            host.set(event.data().downcast::<WebElement>().cloned());
            mount.call(event);
        },
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-scroll-expand__surface", {children} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::expansion;

    #[test]
    fn scroll_range_and_controlled_bounds() {
        assert_eq!(expansion(None, 0.65, 900.0, 1000.0), (0.0, 0.65, 28.0));
        assert_eq!(expansion(None, 0.5, 575.0, 1000.0), (0.5, 0.75, 22.0));
        assert_eq!(expansion(None, 0.65, 250.0, 1000.0), (1.0, 1.0, 16.0));
        assert_eq!(expansion(Some(-1.0), 0.1, 0.0, 0.0), (0.0, 0.3, 28.0));
        assert_eq!(expansion(Some(f64::NAN), 0.5, 0.0, 0.0), (1.0, 1.0, 16.0));
    }
}
