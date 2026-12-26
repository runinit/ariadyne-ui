//! Decorative story waypoints. As in WritingCaret, replay_key is a numeric generation.

use super::{Icon, icons, reference_text::bounded};
use crate::{
    attributes::merge,
    motion::{
        animation::Transition,
        browser::{
            dom::{self, ElementExt, StyleExt},
            lane::LiveLane,
        },
        choreography::{duration, ease},
        use_behaviour, use_guidance_motion,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::Cell, collections::HashSet, f64::consts::PI, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// A position in the stage area remaining after subtracting the glyph size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuidedPointerPoint {
    /// Stable waypoint identifier.
    pub id: String,
    /// Horizontal fraction from the left.
    pub x: f64,
    /// Vertical fraction from the top.
    pub y: f64,
    /// Pulse once on arrival.
    pub click: bool,
    /// Hold a slightly compressed pose.
    pub pressed: bool,
}

/// Illustration used for the pointer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuidedPointerGlyph {
    /// A mouse arrow.
    #[default]
    Arrow,
    /// A pointing hand.
    Hand,
}

/// Clamp coordinates and retain the first valid occurrence of each nonblank ID.
pub fn normalize_pointer_points(points: &[GuidedPointerPoint]) -> Vec<GuidedPointerPoint> {
    let mut seen = HashSet::new();
    points
        .iter()
        .filter(|p| {
            !p.id.trim().is_empty()
                && p.x.is_finite()
                && p.y.is_finite()
                && seen.insert(p.id.as_str())
        })
        .map(|p| GuidedPointerPoint {
            x: p.x.clamp(0.0, 1.0),
            y: p.y.clamp(0.0, 1.0),
            ..p.clone()
        })
        .collect()
}

/// Select the first valid point when no ID is given. Unknown IDs hide the pointer.
pub fn resolve_pointer_point(
    points: &[GuidedPointerPoint],
    active_id: Option<&str>,
) -> Option<GuidedPointerPoint> {
    normalize_pointer_points(points)
        .into_iter()
        .find(|p| active_id.is_none_or(|id| p.id == id))
}

struct Paint {
    host: HtmlElement,
    marker: HtmlElement,
    icon: HtmlElement,
    ring: HtmlElement,
    size: Cell<f64>,
    current: Cell<(f64, f64)>,
    start: Cell<(f64, f64)>,
    destination: Cell<(f64, f64)>,
    pressure: Cell<f64>,
    pulse: Cell<f64>,
}

impl Paint {
    fn position(&self) {
        let (x, y) = self.current.get();
        let left = x * (f64::from(self.host.client_width()) - self.size.get()).max(0.0);
        let top = y * (f64::from(self.host.client_height()) - self.size.get()).max(0.0);
        self.marker
            .style_to("transform", &format!("translate3d({left}px, {top}px, 0)"));
        self.marker.attr("data-x", &x.to_string());
        self.marker.attr("data-y", &y.to_string());
    }

    fn feedback(&self) {
        let pulse = self.pulse.get();
        let tap = (PI * (pulse / 0.42).min(1.0)).sin();
        let scale = self.pressure.get() * (1.0 - 0.09 * tap);
        let opacity = if pulse >= 1.0 {
            0.0
        } else {
            0.44 * (PI * pulse).sin()
        };
        self.icon.style_to("transform", &format!("scale({scale})"));
        self.ring.style_to("opacity", &opacity.to_string());
        self.ring.style_to(
            "transform",
            &format!("translate(-50%, -50%) scale({})", 0.45 + pulse * 1.3),
        );
    }
}

struct Engine {
    paint: Rc<Paint>,
    travel: LiveLane,
    press: LiveLane,
    arrival: Rc<LiveLane>,
    _resize: Option<dom::Resizes>,
    first: Cell<bool>,
}

impl Engine {
    fn new(host: HtmlElement) -> Option<Self> {
        let child = |selector| {
            host.query_selector(selector)
                .ok()??
                .dyn_into::<HtmlElement>()
                .ok()
        };
        let paint = Rc::new(Paint {
            marker: child(".v-guided-pointer__position")?,
            icon: child(".v-guided-pointer__glyph")?,
            ring: child(".v-guided-pointer__ring")?,
            host,
            size: Cell::new(28.0),
            current: Cell::default(),
            start: Cell::default(),
            destination: Cell::default(),
            pressure: Cell::new(1.0),
            pulse: Cell::new(1.0),
        });
        let p = paint.clone();
        let travel = LiveLane::new(1.0, move |t| {
            let (x, y) = p.start.get();
            let (dx, dy) = p.destination.get();
            p.current.set((x + (dx - x) * t, y + (dy - y) * t));
            p.position();
        });
        let p = paint.clone();
        let press = LiveLane::new(1.0, move |value| {
            p.pressure.set(value);
            p.feedback();
        });
        let p = paint.clone();
        let arrival = Rc::new(LiveLane::new(1.0, move |value| {
            p.pulse.set(value);
            p.feedback();
        }));
        let p = paint.clone();
        let resize = dom::Resizes::new(move |_| p.position());
        if let Some(observer) = &resize {
            observer.observe(&paint.host);
        }
        Some(Self {
            paint,
            travel,
            press,
            arrival,
            _resize: resize,
            first: Cell::new(true),
        })
    }

    fn update(
        &self,
        target: Option<&GuidedPointerPoint>,
        size: f64,
        milliseconds: f64,
        animate: bool,
    ) {
        let p = &self.paint;
        let resized = p.size.replace(size) != size;
        self.arrival.jump(1.0);
        let Some(point) = target else {
            self.travel.stop();
            self.press.jump(1.0);
            p.host.attr("data-state", "empty");
            self.first.set(true);
            return;
        };
        let destination = (point.x, point.y);
        let first = self.first.replace(false) || resized;
        p.start
            .set(if first { destination } else { p.current.get() });
        p.destination.set(destination);
        let pressure = if point.pressed { 0.92 } else { 1.0 };
        if animate {
            if resized {
                self.press.jump(1.0);
            }
            self.press.to(
                pressure,
                Transition::tween(duration::QUICK, ease::SETTLE),
                || {},
            );
        } else {
            self.press.jump(pressure);
        }
        let host = p.host.clone();
        let arrival = self.arrival.clone();
        let pulse = animate && point.click;
        let finish = move || {
            if pulse {
                host.attr("data-state", "pulsing");
                arrival.jump(0.0);
                arrival.to(
                    1.0,
                    Transition::tween(0.54, [0.0, 0.0, 1.0, 1.0]),
                    move || host.attr("data-state", "still"),
                );
            } else {
                host.attr("data-state", "still");
            }
        };
        if !animate || milliseconds == 0.0 {
            p.start.set(destination);
            self.travel.jump(1.0);
            finish();
        } else {
            p.host.attr("data-state", "moving");
            self.travel.jump(0.0);
            self.travel.to(
                1.0,
                Transition::tween(milliseconds / 1000.0, ease::ENTER),
                finish,
            );
        }
    }
}

/// An inert illustration inside a positioned stage. External controls own all actions.
#[component]
pub fn GuidedPointer(
    /// Ordered story waypoints.
    points: ReadSignal<Vec<GuidedPointerPoint>>,
    /// Omit to select the first valid point.
    #[props(default)]
    active_id: ReadSignal<Option<String>>,
    /// Travel time in milliseconds, capped at two seconds.
    #[props(default = 640.0)]
    duration: ReadSignal<f64>,
    /// Change to repeat the current arrival cue.
    #[props(default)]
    replay_key: ReadSignal<u64>,
    /// Pointer illustration.
    #[props(default)]
    glyph: GuidedPointerGlyph,
    /// Glyph width and height in pixels, clamped to 12–64.
    #[props(default = 28.0)]
    size: ReadSignal<f64>,
    /// Additional inline declarations.
    style: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, motion) = use_guidance_motion();
    let quiet = motion().quiet;
    let request = use_memo(move || {
        (
            resolve_pointer_point(&points.read(), active_id.read().as_deref()),
            replay_key(),
        )
    });
    let safe_size = use_memo(move || bounded(size(), 12.0, 64.0, 28.0));
    let time = use_memo(move || bounded(duration(), 0.0, 2000.0, 640.0));
    let mut engine = use_signal(|| None::<Engine>);
    let mount = use_behaviour(move |host| engine.set(Engine::new(host)));
    let mut consumed = use_hook(|| CopyValue::new(None));
    use_effect(move || {
        let engine = engine.read();
        let Some(driver) = engine.as_ref() else {
            return;
        };
        let state = motion();
        let cue = request();
        let animate = !state.quiet
            && state.enabled
            && state.in_view
            && consumed.read().as_ref() != Some(&cue);
        driver.update(cue.0.as_ref(), safe_size(), time(), animate);
        consumed.set(Some(cue));
    });
    let visibility = if request.read().0.is_some() {
        "visible"
    } else {
        "hidden"
    };
    let name = match glyph {
        GuidedPointerGlyph::Arrow => "arrow",
        GuidedPointerGlyph::Hand => "hand",
    };
    let css = format!(
        "{};--guided-pointer-size:{}px;pointer-events:none",
        style.unwrap_or_default(),
        safe_size()
    );
    // Extended div attributes must not turn the illustration into an interactive target.
    let mut attributes = attributes;
    attributes.retain(|attr| {
        !matches!(
            attr.name,
            "role"
                | "tabindex"
                | "inert"
                | "aria-hidden"
                | "data-slot"
                | "data-glyph"
                | "data-quiet"
        )
    });
    let base = attributes!(div {
        class: "v-guided-pointer",
        inert: true,
        "aria-hidden": "true",
        "data-slot": "guided-pointer",
        "data-glyph": name,
        "data-quiet": quiet.then_some("true"),
        style: css,
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            mount.call(event);
        },
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            span { "data-slot": "guided-pointer-position", class: "v-guided-pointer__position", style: "visibility:{visibility}",
                span { "data-slot": "guided-pointer-ring", class: "v-guided-pointer__ring" }
                span { "data-slot": "guided-pointer-glyph", class: "v-guided-pointer__glyph",
                    Icon { icon: if glyph == GuidedPointerGlyph::Hand { icons::POINTER } else { icons::MOUSE_POINTER_2 }, feedback: false }
                }
            }
        }
    }
}
