//! Images orbiting stationary content.

use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// One image in the orbit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrbitImage {
    /// Image URL.
    pub src: String,
    /// Alternative text, empty for decorative images.
    pub alt: String,
}

/// Arrange up to twelve images around the center, retaining their phase while paused.
#[component]
pub fn OrbitImages(
    /// Images in clockwise order.
    images: ReadSignal<Vec<OrbitImage>>,
    /// Freeze the current positions.
    #[props(default = false)]
    paused: ReadSignal<bool>,
    /// Seconds per revolution, limited to 6–120 seconds.
    #[props(default = 24.0)]
    duration: ReadSignal<f64>,
    /// Move counterclockwise.
    #[props(default = false)]
    reverse: ReadSignal<bool>,
    /// Stationary content inside the orbit.
    children: Element,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage) = crate::motion::use_motion_visibility();
    let running = use_memo(move || {
        let stage = stage();
        stage.enabled && stage.in_view && !paused() && images.read().len() > 1
    });
    #[cfg(target_arch = "wasm32")]
    let drive = use_orbit(images, running, duration, reverse);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (duration, reverse);

    let base = attributes!(div {
        class: "v-orbit-images",
        "data-slot": "orbit-images",
        "data-running": if running() { "true" } else { "false" },
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            #[cfg(target_arch = "wasm32")]
            drive.call(event);
        },
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-orbit-images__center", {children} }
            for (i, image) in images.read().iter().take(12).enumerate() {
                img {
                    key: "{i}:{image.src}",
                    "data-orbit-item": "",
                    class: "v-orbit-images__image",
                    src: "{image.src}",
                    alt: "{image.alt}",
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn use_orbit(
    images: ReadSignal<Vec<OrbitImage>>,
    running: Memo<bool>,
    duration: ReadSignal<f64>,
    reverse: ReadSignal<bool>,
) -> Callback<MountedEvent> {
    use crate::motion::browser::{
        dom::{self, StyleExt},
        frame,
    };
    use crate::ui::reference_effect_geometry::{bounded_number, orbit_point};
    use std::{cell::Cell, rc::Rc};
    use wasm_bindgen::JsCast;
    use web_sys::{Element as WebElement, HtmlElement};

    let phase = use_hook(|| Rc::new(Cell::new(0.0)));
    crate::motion::use_live_behaviour(move |host| {
        // Re-query after keyed replacements even when paused and the count is unchanged.
        drop(images.read());
        let host: WebElement = host.clone().into();
        let nodes = host.query_selector_all("[data-orbit-item]").ok()?;
        let items = (0..nodes.length())
            .filter_map(|i| nodes.item(i)?.dyn_into::<HtmlElement>().ok())
            .collect::<Vec<_>>();
        let cycle = bounded_number(duration(), 24.0, 6.0, 120.0);
        let direction = if reverse() { -1.0 } else { 1.0 };
        let paint = {
            let host = host.clone();
            let phase = phase.clone();
            Rc::new(move || {
                let width = f64::from(host.client_width());
                let height = f64::from(host.client_height());
                for (i, item) in items.iter().enumerate() {
                    let progress = phase.get() + i as f64 / items.len() as f64;
                    let p = orbit_point(progress, width, height);
                    item.style_to(
                        "transform",
                        &format!("translate({}px,{}px) translate(-50%,-50%)", p.x, p.y),
                    );
                }
            })
        };
        paint();
        let resize = dom::Resizes::new({
            let paint = paint.clone();
            move |_| paint()
        });
        if let Some(observer) = &resize {
            observer.observe(&host);
        }
        let ticker = running().then(|| {
            let phase = phase.clone();
            let previous = Cell::new(0.0);
            frame::repeat(move |elapsed| {
                let delta = (elapsed - previous.replace(elapsed)).min(33.0);
                phase.set((phase.get() + delta / (cycle * 1000.0) * direction) % 1.0);
                paint();
            })
        });
        Some((resize, ticker))
    })
}
