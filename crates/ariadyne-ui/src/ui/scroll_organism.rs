//! A decorative shape that follows native document scrolling.

mod geometry;

use super::{ShapeMorph, SignatureShape};
use crate::{
    attributes::{merge, style},
    motion::{
        animation::Transition,
        browser::{
            dom::{self, StyleExt},
            lane::LiveLane,
        },
        use_choreography, use_live_behaviour, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, Window};

fn progress(window: &Window) -> f64 {
    let Some(root) = window.document().and_then(|doc| doc.document_element()) else {
        return 0.0;
    };
    let range = root.scroll_height() - root.client_height();
    if range > 0 {
        (window.scroll_y().unwrap_or_default() / f64::from(range)).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// A decorative companion that stretches and turns as the reader scrolls.
#[component]
pub fn ScrollOrganism(
    /// Silhouette to display.
    #[props(default = SignatureShape::PebbleSoft)]
    shape: SignatureShape,
    /// Side length in pixels, bounded to 24–300.
    #[props(default = 104.0)]
    size: f64,
    /// Percentage of the viewport traversed vertically over the document.
    #[props(default = 50.0)]
    travel: f64,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let (watch, stage) = use_motion_visibility();
    let quiet = use_memo(move || choreography().quiet || !stage().enabled);
    let travel = use_memo(use_reactive(&travel, |travel| travel));
    let animate = use_live_behaviour(move |host| {
        let inner = host.first_element_child()?.dyn_into::<HtmlElement>().ok()?;
        // The hook drops both listeners and their shared lane before re-running.
        if quiet() {
            inner.style_to("transform", "");
            return None;
        }
        if !stage().in_view {
            return None;
        }
        let window = dom::window()?;
        let travel = travel();
        let lane = Rc::new(LiveLane::new(0.0, move |p| {
            let [x, y, angle, sx, sy] = geometry::pose(p, travel);
            inner.style_to("transform", &format!(
                "translateX({x}px) translateY({y}vh) scaleX({sx}) scaleY({sy}) rotate({angle}deg)"
            ));
        }));
        lane.jump(progress(&window));
        let listen = |name| {
            let view = window.clone();
            let lane = lane.clone();
            dom::listen(&window, name, move |_: web_sys::Event| {
                lane.follow(progress(&view), Transition::spring(85.0, 26.0, 0.65));
            })
        };
        Some([listen("scroll"), listen("resize")])
    });
    let mut base = attributes!(div {
        class: "v-scroll-organism",
        "data-slot": "scroll-organism",
        "data-quiet": if quiet() { "true" } else { "false" },
        "aria-hidden": "true",
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            animate.call(event);
        },
    });
    base.push(style(
        "--organism-size",
        format!("{}px", geometry::size_px(size)),
    ));
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { ShapeMorph { name: shape } }
        }
    }
}
