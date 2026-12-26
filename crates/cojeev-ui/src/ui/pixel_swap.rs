//! Staggered SVG tile reveal. Use the root's onmounted listener for the upstream ref.

use crate::attributes::merge;
use crate::ui::reference_effect_geometry::bounded_count;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn extent(value: f64, count: usize) -> f64 {
    (value / count as f64 + if value == 0.0 { 0.0 } else { 0.001 }).max(0.0)
}

/// Exchanges two mounted scenes through a staggered grid of expanding tiles.
#[component]
pub fn PixelSwap(
    /// Scene visible while inactive.
    first: Element,
    /// Scene revealed while active.
    second: Element,
    /// Selects the interactive scene immediately.
    active: ReadSignal<bool>,
    /// Time in milliseconds including the stagger.
    #[props(default = 850.0)]
    duration: f64,
    /// Grid width, rounded and limited to 1–20 tiles.
    #[props(default = 10.0)]
    columns: f64,
    /// Attributes forwarded to the grid container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let active = active();
    let initial = use_hook(|| active);
    let n = bounded_count(columns, 10, 20);
    let rows = ((n as f64 * 0.6).round() as usize).max(3);
    let (mount, stage) = crate::motion::use_motion_visibility();
    #[cfg(target_arch = "wasm32")]
    let mount = use_tiles(mount, stage, active, duration, n, rows);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (stage, duration);

    let width = extent(if initial { 1.0 } else { 0.0 }, n);
    let height = extent(if initial { 1.0 } else { 0.0 }, rows);
    let base = attributes!(div {
        class: "v-pixel-swap",
        "data-slot": "pixel-swap",
        "data-active": if active { "true" } else { "false" },
        onmounted: mount,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            svg { "aria-hidden": "true", "width": "0", "height": "0", style: "position:absolute",
                defs {
                    clipPath { id: "pixel-{id}", "clipPathUnits": "objectBoundingBox",
                        for i in 0..n * rows {
                            rect {
                                key: "{i}",
                                "x": (i % n) as f64 / n as f64,
                                "y": (i / n) as f64 / rows as f64,
                                "width": "{width}", "height": "{height}",
                            }
                        }
                    }
                }
            }
            div {
                class: "v-pixel-swap__layer",
                inert: active.then_some(true),
                "aria-hidden": if active { "true" } else { "false" },
                style: if initial { "visibility:hidden" } else { "visibility:visible" },
                {first}
            }
            div {
                class: "v-pixel-swap__layer v-pixel-swap__incoming",
                inert: (!active).then_some(true),
                "aria-hidden": if active { "false" } else { "true" },
                style: "clip-path:url(#pixel-{id})",
                {second}
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn use_tiles(
    mount: crate::motion::Mount,
    stage: ReadSignal<crate::motion::Stage>,
    active: bool,
    duration: f64,
    n: usize,
    rows: usize,
) -> crate::motion::Mount {
    use crate::motion::{animation::Transition, browser::lane::LiveLane};
    use crate::ui::reference_effect_geometry::bounded_number;
    use std::{cell::Cell, rc::Rc};
    use web_sys::Element as WebElement;

    let mut host = use_signal(|| None::<WebElement>);
    let mut previous = use_hook(|| CopyValue::new(active));
    let mut lanes = use_hook(|| CopyValue::new(Vec::<LiveLane>::new()));
    let dur = bounded_number(duration, 850.0, 0.0, 3000.0) / 1000.0;
    use_effect(use_reactive(
        (&active, &dur, &n, &rows),
        move |(active, dur, n, rows)| {
            let stage = stage();
            let Some(host) = host() else { return };
            let Ok(Some(outgoing)) = host.query_selector(":scope > .v-pixel-swap__layer") else {
                return;
            };
            let Ok(Some(clip)) = host.query_selector(":scope > svg > defs > clipPath") else {
                return;
            };
            // Dropping the previous lanes cancels their completion callbacks on reversal.
            lanes.write().clear();
            let changed = previous.replace(active) != active;
            let animate = changed && stage.enabled && stage.in_view && dur > 0.0;
            let target = if active { 1.0 } else { 0.0 };
            let _ = outgoing.set_attribute("style", "visibility:visible");
            let tiles = clip.children();
            let count = tiles.length() as usize;
            let remaining = Rc::new(Cell::new(count));
            for i in 0..count {
                let Some(tile) = tiles.item(i as u32) else {
                    continue;
                };
                let x = (i % n) as f64 / n as f64;
                let y = (i / n) as f64 / rows as f64;
                let from = tile
                    .get_attribute("width")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or_default()
                    * n as f64;
                let draw = move |value: f64| {
                    let offset = if animate { 1.0 - value } else { 0.0 };
                    let _ = tile.set_attribute("x", &(x + offset / n as f64 / 2.0).to_string());
                    let _ = tile.set_attribute("y", &(y + offset / rows as f64 / 2.0).to_string());
                    let _ = tile.set_attribute("width", &extent(value, n).to_string());
                    let _ = tile.set_attribute("height", &extent(value, rows).to_string());
                };
                if !animate {
                    draw(target);
                    continue;
                }
                let lane = LiveLane::new(from, draw);
                let delay = ((i * 17) % count) as f64 / count as f64 * dur * 0.42;
                let transition = Transition::tween(dur * 0.58, [0.22, 1.0, 0.36, 1.0]).after(delay);
                let remaining = remaining.clone();
                let outgoing = outgoing.clone();
                lane.to(target, transition, move || {
                    remaining.set(remaining.get() - 1);
                    if active && remaining.get() == 0 {
                        let _ = outgoing.set_attribute("style", "visibility:hidden");
                    }
                });
                lanes.write().push(lane);
            }
            if active && (!animate || count == 0) {
                let _ = outgoing.set_attribute("style", "visibility:hidden");
            }
        },
    ));
    use_callback(move |event: MountedEvent| {
        host.set(event.downcast::<WebElement>().cloned());
        mount.call(event);
    })
}
