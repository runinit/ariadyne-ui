//! Real SVG noise displacement of rendered glyphs ported from
//! `upstream/registry/cojeev/ui/warp-text.tsx`.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::attributes::merge;
use crate::ui::reference_text::{
    ReferenceTextSize, bounded, use_reference_clock, use_reference_text,
};

static NEXT_WARP_ID: AtomicUsize = AtomicUsize::new(1);

/// A real noise displacement of rendered glyphs; no WebGL context or foreign font needed.
#[component]
pub fn WarpText(
    /// Text content to render and displace.
    #[props(into)]
    text: String,
    /// Displacement map scale, bounded to `0.0..=24.0`.
    #[props(default = 12.0)]
    strength: f64,
    /// Animation speed multiplier, bounded to `0.0..=3.0`.
    #[props(default = 1.0)]
    speed: f64,
    /// Pauses the animation and sets displacement scale to `0`.
    #[props(default)]
    paused: bool,
    /// Display scale (`sm`, `default`, or `lg`).
    #[props(default)]
    size: ReferenceTextSize,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let handle = use_reference_text(paused);
    let filter_id = use_hook(|| {
        let n = NEXT_WARP_ID.fetch_add(1, Ordering::Relaxed);
        format!("warp-{n}")
    });
    let pace = bounded(speed, 0.0, 3.0, 1.0);
    let scale = bounded(strength, 0.0, 24.0, 12.0);
    let replay_key = use_signal(|| 0_u64);

    #[cfg(target_arch = "wasm32")]
    let noise_el: std::rc::Rc<std::cell::RefCell<Option<web_sys::Element>>> =
        use_hook(|| std::rc::Rc::new(std::cell::RefCell::new(None)));

    #[cfg(target_arch = "wasm32")]
    let noise_mount = noise_el.clone();
    let on_noise_mounted = move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            *noise_mount.borrow_mut() = event.downcast::<web_sys::Element>().cloned();
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = event;
    };

    let mut pace_sig = use_signal(|| pace);
    if *pace_sig.peek() != pace {
        pace_sig.set(pace);
    }
    let mut scale_sig = use_signal(|| scale);
    if *scale_sig.peek() != scale {
        scale_sig.set(scale);
    }

    let active_clock =
        use_memo(move || (handle.running)() && pace_sig() > 0.0 && scale_sig() > 0.0);

    #[cfg(target_arch = "wasm32")]
    let noise_tick = noise_el.clone();
    use_reference_clock(
        active_clock.into(),
        replay_key.into(),
        move |time, _delta| {
            #[cfg(target_arch = "wasm32")]
            if let Some(el) = noise_tick.borrow().as_ref() {
                let p = *pace_sig.peek();
                let fx = 0.012 + (time * 0.0003 * p).sin() * 0.003;
                let fy = 0.035 + (time * 0.0002 * p).cos() * 0.008;
                let _ = el.set_attribute("baseFrequency", &format!("{fx} {fy}"));
            }
            #[cfg(not(target_arch = "wasm32"))]
            let _ = time;
            true
        },
    );

    let running = (handle.running)();
    let is_running = running && pace > 0.0;
    let current_scale = if running { scale } else { 0.0 };
    let words_style = running.then(|| format!("filter:url(#{filter_id})"));

    let base = attributes!(div {
        class: "v-warp-text",
        "data-slot": "warp-text",
        "data-size": size.as_str(),
        "data-running": if is_running { "true" } else { "false" },
        onmounted: handle.onmounted,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            svg {
                width: "0",
                height: "0",
                "aria-hidden": "true",
                defs {
                    filter {
                        id: "{filter_id}",
                        x: "-15%",
                        y: "-25%",
                        width: "130%",
                        height: "150%",
                        "color-interpolation-filters": "sRGB",
                        feTurbulence {
                            onmounted: on_noise_mounted,
                            r#type: "fractalNoise",
                            "baseFrequency": ".012 .04",
                            "numOctaves": "2",
                            seed: "8",
                            result: "noise",
                        }
                        feDisplacementMap {
                            "in": "SourceGraphic",
                            in2: "noise",
                            scale: "{current_scale}",
                            "xChannelSelector": "R",
                            "yChannelSelector": "G",
                        }
                    }
                }
            }
            span {
                class: "v-warp-text__words",
                style: words_style,
                "{text}"
            }
        }
    }
}
