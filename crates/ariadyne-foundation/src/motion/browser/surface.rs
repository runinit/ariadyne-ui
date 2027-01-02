//! An element that arrives and leaves. Each channel has its own custom property, so the element's
//! own transform stays free for others.

use super::{dom, lane::LiveLane};
use crate::motion::{animation::Transition, choreography::Choreography};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use web_sys::HtmlElement;

/// Where a surface is. The default is shown and still.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Channels {
    pub opacity: f64,
    /// Pixels.
    pub x: f64,
    /// Pixels.
    pub y: f64,
    pub scale: f64,
    /// Pixels.
    pub blur: f64,
    /// Percentage hidden from below.
    pub clip: f64,
}

impl Channels {
    pub const SHOWN: Self = Self {
        opacity: 1.0,
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        blur: 0.0,
        clip: 0.0,
    };

    fn values(&self) -> [f64; 6] {
        [
            self.opacity,
            self.x,
            self.y,
            self.scale,
            self.blur,
            self.clip,
        ]
    }
}

fn write(cache: &mut dom::CachedStyle, el: &HtmlElement, channel: usize, value: f64) {
    match channel {
        0 => cache.set_el(el, "opacity", &value.to_string()),
        1 => cache.set_el(el, "--presence-x", &format!("{value}px")),
        2 => cache.set_el(el, "--presence-y", &format!("{value}px")),
        3 => cache.set_el(el, "--presence-scale", &value.to_string()),
        4 => cache.set_el(el, "--presence-blur", &format!("{value}px")),
        _ => cache.set_el(
            el,
            "clip-path",
            &format!("inset(0% 0% {value}% 0% round 16px)"),
        ),
    };
}

/// The animated state of one surface.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Surface {
    /// Units of travel, so that a spring settles after the same share of any distance.
    units: [f64; 6],
    lanes: [Option<LiveLane>; 6],
}

impl Surface {
    /// Shows `el` as `from`. `enter` and `exit` say which channels it will use.
    pub fn new(el: &HtmlElement, from: Channels, enter: Channels, exit: Channels) -> Self {
        Self::with_rest(el, from, Channels::SHOWN, enter, exit)
    }

    /// Shows `el` as `from`. `rest`, `enter` and `exit` say which channels it will use.
    pub fn with_rest(
        el: &HtmlElement,
        from: Channels,
        rest: Channels,
        enter: Channels,
        exit: Channels,
    ) -> Self {
        let rest_values = rest.values();
        let shown_values = Channels::SHOWN.values();
        let distances: [f64; 6] = std::array::from_fn(|i| {
            let r = rest_values[i];
            (from.values()[i] - r)
                .abs()
                .max((enter.values()[i] - r).abs())
                .max((exit.values()[i] - r).abs())
        });
        let units = std::array::from_fn(|i| {
            if [0, 3].contains(&i) || distances[i] == 0.0 {
                1.0
            } else {
                distances[i]
            }
        });
        let style_cache = Rc::new(RefCell::new(dom::CachedStyle::new()));
        let lanes = std::array::from_fn(|i| {
            let value = from.values()[i];
            let uses_optional =
                distances[i] != 0.0 || (rest_values[i] - shown_values[i]).abs() > 0.0;
            // Blur and clipping are only written by surfaces that use them.
            (i < 4 || uses_optional).then(|| {
                write(&mut style_cache.borrow_mut(), el, i, value);
                let (el, unit, cache) = (el.clone(), units[i], Rc::clone(&style_cache));
                LiveLane::new(value / unit, move |value| {
                    write(&mut cache.borrow_mut(), &el, i, value * unit)
                })
            })
        });
        Self { units, lanes }
    }

    /// Travels to `target`. `done` runs when every channel has arrived, unless it is redirected.
    pub fn to(&self, target: Channels, transition: Transition, done: impl FnOnce() + 'static) {
        let lanes: Vec<_> = self
            .lanes
            .iter()
            .zip(self.units)
            .zip(target.values())
            .enumerate()
            .filter_map(|(i, ((lane, unit), value))| {
                let transition = if [0, 5].contains(&i) {
                    transition.native()
                } else {
                    transition
                };
                lane.as_ref().map(|lane| (lane, value / unit, transition))
            })
            .collect();
        let left = Rc::new(Cell::new(lanes.len()));
        let done = Rc::new(Cell::new(Some(done)));
        for (lane, value, transition) in lanes {
            let (left, done) = (left.clone(), done.clone());
            // A channel that is already there has nothing to wait for.
            let transition = if lane.get() == value {
                Transition::INSTANT
            } else {
                transition
            };
            lane.to(value, transition, move || {
                left.set(left.get() - 1);
                if left.get() == 0
                    && let Some(done) = done.take()
                {
                    done();
                }
            });
        }
    }

    /// Travels to `target` using `transition`, or the choreography's entrance timing after `delay`.
    pub fn show_with(
        &self,
        target: Channels,
        choreography: &Choreography,
        delay: f64,
        transition: Option<Transition>,
    ) {
        let chosen = if choreography.quiet {
            Transition::INSTANT
        } else {
            transition.unwrap_or_else(|| choreography.transition.after(delay))
        };
        self.to(target, chosen, || {});
    }

    /// Travels to the shown state in the timing of `choreography`.
    #[allow(dead_code, reason = "kept as convenience wrapper around show_with")]
    pub fn show(&self, choreography: &Choreography, delay: f64) {
        self.show_with(Channels::SHOWN, choreography, delay, None);
    }
}
