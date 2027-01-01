//! Independent entrance, native scroll and idle motion on a single translate plane.
use super::{
    dom::{self, ElementExt, StyleExt},
    frame,
    lane::LiveLane,
};
use crate::motion::{
    animation::Transition,
    choreography::{ease, spring},
};
use std::{cell::Cell, f64::consts::PI, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[derive(Clone, Copy)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Options {
    pub active: bool,
    pub quiet: bool,
    pub depth: f64,
    pub drift: f64,
    pub delay: f64,
    pub replay: bool,
    pub duration: f64,
    pub offset: f64,
}

#[derive(Default, Clone)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Layer {
    entered: Rc<Cell<bool>>,
    reveal: Rc<Cell<f64>>,
    phase: Rc<Cell<f64>>,
}

fn displacement(depth: f64, drift: f64, phase: f64, scroll: f64, entrance: f64) -> (f64, f64) {
    (
        (phase * PI * 2.0).sin() * drift * 0.4,
        (0.5 - scroll) * depth + (phase * PI * 4.0).sin() * drift + entrance,
    )
}

fn progress(top: f64, height: f64, viewport: f64) -> f64 {
    ((viewport - top) / (viewport + height).max(1.0)).clamp(0.0, 1.0)
}

#[doc(hidden)]
#[allow(missing_docs)]
pub struct Running {
    _entrance: Option<LiveLane>,
    _ticker: Option<frame::Ticker>,
    _listeners: Option<[dom::Listener; 2]>,
}

impl Layer {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn start(&self, el: &HtmlElement, options: Options) -> Option<Running> {
        let el = el.clone();
        let layer = self.clone();
        let scroll = Rc::new(Cell::new(0.5));
        let paint = {
            let scroll = scroll.clone();
            let el = el.clone();
            let layer = layer.clone();
            Rc::new(move || {
                let reveal = layer.reveal.get();
                let (x, y) = displacement(
                    options.depth,
                    if options.active { options.drift } else { 0.0 },
                    layer.phase.get(),
                    scroll.get(),
                    (1.0 - reveal) * options.offset,
                );
                el.style_to("--float-x", &format!("{x}px"));
                el.style_to("--float-y", &format!("{y}px"));
                el.style_to("--float-reveal", &reveal.to_string());
            })
        };
        if !options.active {
            if options.quiet || dom::hidden() {
                layer.entered.set(true);
            } else if options.replay {
                layer.entered.set(false);
            }
            layer
                .reveal
                .set(if layer.entered.get() { 1.0 } else { 0.0 });
            el.attr(
                "data-reveal",
                if layer.entered.get() {
                    "shown"
                } else {
                    "waiting"
                },
            );
            paint();
            return None;
        }
        let first = !layer.entered.replace(true);
        paint();
        let entrance = (layer.reveal.get() < 1.0).then(|| {
            el.attr("data-reveal", "entering");
            let reveal = layer.reveal.clone();
            let paint = paint.clone();
            let lane = LiveLane::new(reveal.get(), move |v| {
                reveal.set(v);
                paint();
            });
            let host = el.clone();
            lane.to(
                1.0,
                Transition::tween(options.duration, ease::ENTER).after(if first {
                    options.delay
                } else {
                    0.0
                }),
                move || host.attr("data-reveal", "shown"),
            );
            lane
        });
        let ticker = (options.drift > 0.0).then(|| {
            let start = layer.phase.get();
            let paint = paint.clone();
            frame::repeat(move |ms| {
                layer.phase.set(start + ms / 14000.0);
                paint();
            })
        });
        let listeners = dom::window()
            .filter(|_| options.depth != 0.0)
            .map(|window| {
                let lane = LiveLane::new(0.5, move |v| {
                    scroll.set(v);
                    paint();
                });
                let measure = Rc::new(move || {
                    // Layout offsets exclude the layer's own animated translate and child transforms.
                    let mut top = el.offset_top() as f64;
                    let mut parent = el.offset_parent();
                    while let Some(node) = parent.and_then(|p| p.dyn_into::<HtmlElement>().ok()) {
                        top += node.offset_top() as f64;
                        parent = node.offset_parent();
                    }
                    let Some(root) = dom::root() else { return };
                    let target = progress(
                        top - root.scroll_top() as f64,
                        el.client_height() as f64,
                        root.client_height() as f64,
                    );
                    let (k, c, m) = spring::GENTLE;
                    lane.follow(target, Transition::spring(k, c, m));
                });
                measure();
                ["scroll", "resize"].map(|name| {
                    let measure = measure.clone();
                    dom::listen(&window, name, move |_: web_sys::Event| measure())
                })
            });
        Some(Running {
            _entrance: entrance,
            _ticker: ticker,
            _listeners: listeners,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn viewport_crossing_and_reverse_depth() {
        for (top, expected) in [(950.0, 0.0), (400.0, 0.5), (-100.0, 1.0)] {
            let scroll = progress(top, 100.0, 900.0);
            assert_eq!(scroll, expected);
            assert_eq!(
                displacement(-80.0, 0.0, 0.0, scroll, 24.0).1,
                (expected - 0.5) * 80.0 + 24.0
            );
        }
    }
    #[test]
    fn drift_has_two_vertical_cycles_per_horizontal_cycle() {
        let (x, y) = displacement(0.0, 10.0, 0.125, 0.5, 0.0);
        assert!((x - 8.0_f64.sqrt()).abs() < 1e-10);
        assert_eq!(y, 10.0);
    }
}
