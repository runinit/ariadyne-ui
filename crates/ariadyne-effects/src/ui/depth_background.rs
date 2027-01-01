//! Decorative perspective fields. Pass numeric seeds as their decimal strings.

use crate::{
    attributes::merge,
    motion::{
        BROWSER,
        animation::Transition,
        browser::{
            dom::{self, StyleExt},
            frame,
            lane::LiveLane,
        },
        choreography::spring,
        use_choreography, use_live_behaviour, use_motion_visibility,
    },
    ui::reference_text::bounded,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::Cell, f64::consts::TAU, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Artwork distributed across the three perspective planes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DepthBackgroundVariant {
    /// Soft, irregular flecks.
    #[default]
    Pollen,
    /// Nested outlines along the edges.
    Contour,
    /// Fine-line celestial symbols.
    Orbital,
}
use DepthBackgroundVariant::*;

const PALETTE: [&str; 4] = [
    "var(--v-pink)",
    "var(--v-olive)",
    "var(--v-blue)",
    "var(--v-yellow)",
];
struct Plane {
    name: &'static str,
    z: i32,
    speed: f64,
    opacity: f64,
}
const PLANES: [Plane; 3] = [
    Plane {
        name: "far",
        z: -340,
        speed: 0.36,
        opacity: 0.22,
    },
    Plane {
        name: "middle",
        z: -70,
        speed: 0.68,
        opacity: 0.34,
    },
    Plane {
        name: "near",
        z: 145,
        speed: 1.0,
        opacity: 0.32,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Piece {
    x: f64,
    y: f64,
    layer: usize,
    shape: usize,
    size: f64,
    angle: f64,
    phase: f64,
}

fn points(variant: DepthBackgroundVariant, density: f64, seed: &str) -> Vec<Piece> {
    // String iteration visits code points, but charCodeAt(0) takes only the first UTF-16 unit.
    let mut hash = seed.chars().fold(2166136261_u32, |h, ch| {
        (h ^ u32::from(ch.encode_utf16(&mut [0; 2])[0])).wrapping_mul(16777619)
    });
    let mut next = || {
        hash = hash.wrapping_add(0x6d2b79f5);
        let mut v = (hash ^ (hash >> 15)).wrapping_mul(1 | hash);
        v ^= v.wrapping_add((v ^ (v >> 7)).wrapping_mul(61 | v));
        f64::from(v ^ (v >> 14)) / 4294967296.0
    };
    let density = bounded(density, 0.35, 2.0, 1.0);
    let count = match variant {
        Contour => 3.max((3.0 * density).round() as usize + 1),
        Pollen => (42.0 * density).round() as usize,
        Orbital => (24.0 * density).round() as usize,
    };
    (0..count)
        .map(|i| {
            let layer = i % 3;
            let mut x = next() * 100.0;
            let mut y = next() * 100.0;
            if x > 22.0 && x < 78.0 && y > 18.0 && y < 84.0 {
                x = if x < 50.0 { 5.0 } else { 78.0 } + next() * 17.0;
            }
            let size = match variant {
                Contour => {
                    x = if i % 2 == 1 { 103.0 } else { -12.0 } + next() * 10.0;
                    y = 12.0 + layer as f64 * 37.0 + next() * 14.0;
                    68.0 + next() * 25.0
                }
                Pollen => [5.0, 11.0, 25.0][layer] + next() * [5.0, 8.0, 17.0][layer],
                Orbital => [15.0, 28.0, 44.0][layer] + next() * 10.0,
            };
            Piece {
                x,
                y,
                layer,
                shape: i % 4,
                size,
                angle: next() * 360.0,
                phase: next() * TAU,
            }
        })
        .collect()
}

impl Piece {
    fn rest(self) -> String {
        format!(
            "translateZ({}px) rotate({}deg)",
            PLANES[self.layer].z, self.angle
        )
    }

    fn style(self, variant: DepthBackgroundVariant) -> String {
        let plane = &PLANES[self.layer];
        let (unit, blur, opacity) = match variant {
            Pollen => ("px", [1.6, 0.2, 4.5], plane.opacity),
            Contour => ("%", [1.1, 0.0, 0.3], plane.opacity * 0.8),
            Orbital => ("px", [0.9, 0.0, 0.55], plane.opacity),
        };
        format!(
            "left:{}%;top:{}%;width:{}{unit};transform:{};color:{};opacity:{opacity};filter:blur({}px)",
            self.x,
            self.y,
            self.size,
            self.rest(),
            PALETTE[self.shape],
            blur[self.layer]
        )
    }

    fn transform(self, field: &Field) -> String {
        let speed = PLANES[self.layer].speed;
        let phase = field.phase * TAU + self.phase;
        let dx = self.x / 100.0 * field.width - field.pointer.0;
        let dy = self.y / 100.0 * field.height - field.pointer.1;
        let distance = dx.hypot(dy);
        let force = (1.0 - distance / 190.0).max(0.0).powi(2) * 38.0 * speed;
        let (ux, uy) = if distance > 1.0 {
            (dx / distance, dy / distance)
        } else {
            (self.phase.cos(), self.phase.sin())
        };
        let amplitude = match field.variant {
            Contour => 17.0,
            Orbital => 9.0,
            Pollen => 13.0,
        };
        let x = (phase.sin() * amplitude * speed + ux * force) * field.intensity;
        let y = ((phase * 2.0).cos() * amplitude * 0.65 * speed
            + (field.scroll - 0.5) * -100.0 * speed
            + uy * force)
            * field.intensity;
        let angle = self.angle
            + phase.sin() * if field.variant == Orbital { 12.0 } else { 3.0 } * field.intensity;
        format!(
            "translateX({x}px) translateY({y}px) translateZ({}px) rotate({angle}deg)",
            PLANES[self.layer].z
        )
    }
}

struct Field {
    variant: DepthBackgroundVariant,
    intensity: f64,
    phase: f64,
    scroll: f64,
    pointer: (f64, f64),
    width: f64,
    height: f64,
}

const OUTSIDE: f64 = -10000.0;

// Dropping the field detaches all inputs and releases the ticker and its spring lanes.
struct Motion {
    _listeners: [dom::Listener; 4],
    _resize: Option<dom::Resizes>,
    _ticker: frame::Ticker,
}

fn animate(
    host: &HtmlElement,
    pieces: Vec<(HtmlElement, Piece)>,
    variant: DepthBackgroundVariant,
    intensity: f64,
    phase: Rc<Cell<f64>>,
) -> Option<Motion> {
    let window = dom::window()?;
    let document = dom::document()?;
    let (k, d, m) = spring::RESPONSIVE;
    let responsive = Transition::spring(k, d, m);
    let pointer = Rc::new([
        LiveLane::new(OUTSIDE, |_| {}),
        LiveLane::new(OUTSIDE, |_| {}),
    ]);
    let movement = dom::listen(&window, "pointermove", {
        let host = host.clone();
        let pointer = pointer.clone();
        move |event: web_sys::PointerEvent| {
            if event.pointer_type() == "touch" {
                return;
            }
            let rect = host.get_bounding_client_rect();
            let (cx, cy) = dom::position(&event);
            let (x, y) = (cx - rect.left(), cy - rect.top());
            let inside = x >= 0.0 && x <= rect.width() && y >= 0.0 && y <= rect.height();
            pointer[0].follow(if inside { x } else { OUTSIDE }, responsive);
            pointer[1].follow(if inside { y } else { OUTSIDE }, responsive);
        }
    });
    let leave = dom::listen(&document, "pointerleave", {
        let pointer = pointer.clone();
        move |_: web_sys::PointerEvent| {
            for lane in pointer.iter() {
                lane.follow(OUTSIDE, responsive);
            }
        }
    });
    let scroll = Rc::new(LiveLane::new(0.5, |_| {}));
    let size = Rc::new(Cell::new((0.0, 0.0)));
    let measure = {
        let host = host.clone();
        let size = size.clone();
        let scroll = scroll.clone();
        let window = window.clone();
        move || {
            size.set((
                f64::from(host.client_width()),
                f64::from(host.client_height()),
            ));
            let rect = host.get_bounding_client_rect();
            if let Some(height) = window.inner_height().ok().and_then(|v| v.as_f64()) {
                let progress = (height - rect.top()) / (height + rect.height());
                let (k, d, m) = spring::GENTLE;
                scroll.follow(
                    bounded(progress, 0.0, 1.0, 0.5),
                    Transition::spring(k, d, m),
                );
            }
        }
    };
    measure();
    let [scroll_listener, window_resize] = ["scroll", "resize"].map(|name| {
        let measure = measure.clone();
        dom::listen(&window, name, move |_: web_sys::Event| measure())
    });
    let resize = dom::Resizes::new(move |_| measure());
    if let Some(observer) = &resize {
        observer.observe(host);
    }
    let start = phase.get();
    let duration = if variant == Contour { 48000.0 } else { 32000.0 };
    let ticker = frame::repeat(move |elapsed| {
        phase.set((start + elapsed / duration).fract());
        let (width, height) = size.get();
        let field = Field {
            variant,
            intensity,
            phase: phase.get(),
            scroll: scroll.get(),
            pointer: (pointer[0].get(), pointer[1].get()),
            width,
            height,
        };
        for (node, piece) in &pieces {
            node.style_to("transform", &piece.transform(&field));
        }
    });
    Some(Motion {
        _listeners: [movement, leave, scroll_listener, window_resize],
        _resize: resize,
        _ticker: ticker,
    })
}

/// Fills a positioned parent with inert, seeded artwork behind its content.
#[component]
pub fn DepthBackground(
    #[props(default = Pollen)] variant: ReadSignal<DepthBackgroundVariant>,
    /// Relative number of pieces, bounded to 0.35–2.
    #[props(default = 1.0)]
    density: ReadSignal<f64>,
    /// Motion strength, bounded to 0–2. Zero keeps the artwork still.
    #[props(default = 1.0)]
    intensity: ReadSignal<f64>,
    /// Stable placement key.
    #[props(default = "cojeev".to_string())]
    seed: ReadSignal<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage) = use_motion_visibility();
    let choreography = use_choreography();
    let strength = use_memo(move || bounded(intensity(), 0.0, 2.0, 1.0));
    let quiet = use_memo(move || choreography().quiet || strength() == 0.0);
    let active = use_memo(move || !quiet() && stage().enabled && stage().in_view);
    let pieces = use_memo(move || points(variant(), density(), &seed.read()));
    let phase = use_hook(|| Rc::new(Cell::new(0.0)));
    let drive = use_live_behaviour(move |host| {
        if !BROWSER {
            return None;
        }
        let nodes = host.query_selector_all(".v-depth-background__piece").ok()?;
        let artwork = pieces
            .read()
            .iter()
            .copied()
            .enumerate()
            .filter_map(|(i, piece)| {
                let node = nodes.item(i as u32)?.dyn_into::<HtmlElement>().ok()?;
                Some((node, piece))
            })
            .collect::<Vec<_>>();
        if !active() {
            for (node, piece) in artwork {
                node.style_to("transform", &piece.rest());
            }
            return None;
        }
        animate(host, artwork, variant(), strength(), phase.clone())
    });
    let variant = variant();
    let name = match variant {
        Pollen => "pollen",
        Contour => "contour",
        Orbital => "orbital",
    };
    let base = attributes!(div {
        class: "v-depth-background",
        "data-slot": "depth-background",
        "data-variant": name,
        "data-active": if active() { "true" } else { "false" },
        "data-quiet": if quiet() { "true" } else { "false" },
        aria_hidden: "true",
        inert: "inert",
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            drive.call(event);
        },
    });
    rsx! {
        div {..merge(vec![base, attributes]),
            div { class: "v-depth-background__scene",
                for (i, piece) in pieces.read().iter().copied().enumerate() {
                    span {
                        key: "{name}-{i}",
                        class: "v-depth-background__piece",
                        "data-depth-layer": PLANES[piece.layer].name,
                        style: piece.style(variant),
                        {graphic(variant, piece.shape)}
                    }
                }
            }
        }
    }
}

fn graphic(variant: DepthBackgroundVariant, shape: usize) -> Element {
    match variant {
        Pollen => rsx! {
            svg { view_box: "0 0 48 48", class: "v-depth-background__pollen",
                path {
                    d: if shape % 2 == 1 { "M25 5C37 4 45 14 41 28C38 40 24 46 13 39C2 32 5 20 10 13C14 7 18 5 25 5Z" } else { "M24 7C35 7 42 15 41 25C40 36 32 42 22 41C12 40 6 32 7 22C8 12 15 7 24 7Z" },
                    fill: "currentColor",
                }
            }
        },
        Contour => rsx! {
            svg {
                view_box: "0 0 600 600",
                fill: "none",
                class: "v-depth-background__contour",
                for i in 0..9 {
                    g {
                        transform: format!(
                            "translate(300 300) scale({} {}) rotate({}) translate(-300 -300)",
                            1.0 - f64::from(i) * 0.075,
                            1.0 - f64::from(i) * 0.067,
                            i * if shape % 2 == 1 { 3 } else { -2 },
                        ),
                        path {
                            d: "M315 54C398 35 486 86 513 163C541 243 514 267 541 327C570 393 516 494 433 503C359 511 346 555 268 535C186 514 209 472 135 458C64 444 38 370 68 306C99 242 41 201 93 130C141 63 226 75 315 54Z",
                            stroke: PALETTE[(i as usize + shape) % 4],
                            stroke_width: if i == 0 { "3" } else { "1.7" },
                        }
                    }
                }
                path {
                    d: "M112 421C178 452 200 477 259 477",
                    stroke: "currentColor",
                    stroke_width: "10",
                    stroke_linecap: "round",
                    opacity: ".45",
                }
            }
        },
        Orbital => rsx! {
            svg {
                view_box: "0 0 64 64",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.4",
                class: "v-depth-background__orbital",
                {
                    match shape {
                        0 => rsx! {
                            ellipse {
                                cx: "32",
                                cy: "32",
                                rx: "27",
                                ry: "11",
                                transform: "rotate(-28 32 32)",
                            }
                            ellipse {
                                cx: "32",
                                cy: "32",
                                rx: "11",
                                ry: "27",
                                transform: "rotate(-28 32 32)",
                            }
                            circle {
                                cx: "32",
                                cy: "32",
                                r: "4",
                                fill: "currentColor",
                                stroke: "none",
                            }
                            circle {
                                cx: "55",
                                cy: "20",
                                r: "3",
                                fill: "currentColor",
                                stroke: "none",
                            }
                        },
                        1 => rsx! {
                            path { d: "M32 5Q35 26 59 32Q37 36 32 59Q28 36 5 32Q28 27 32 5Z" }
                            circle { cx: "32", cy: "32", r: "9" }
                            path { d: "M45 9L48 15M11 47L17 50" }
                        },
                        2 => rsx! {
                            circle { cx: "32", cy: "32", r: "21" }
                            path { d: "M32 3V10M32 54V61M3 32H10M54 32H61M12 12L17 17M47 47L52 52" }
                            circle {
                                cx: "32",
                                cy: "32",
                                r: "9",
                                stroke_dasharray: "2 5",
                            }
                            circle {
                                cx: "50",
                                cy: "20",
                                r: "4",
                                fill: "currentColor",
                                stroke: "none",
                            }
                        },
                        _ => rsx! {
                            rect {
                                x: "15",
                                y: "15",
                                width: "34",
                                height: "34",
                                rx: "9",
                                transform: "rotate(28 32 32)",
                            }
                            path { d: "M7 24L57 40M24 7L40 57" }
                            circle {
                                cx: "32",
                                cy: "32",
                                r: "5",
                                fill: "currentColor",
                                stroke: "none",
                            }
                        },
                    }
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_bounded_artwork_preserves_three_planes_and_the_reading_centre() {
        for (variant, count, max) in [(Pollen, 42, 84), (Contour, 4, 7), (Orbital, 24, 48)] {
            let a = points(variant, 1.0, "example");
            assert_eq!(a, points(variant, 1.0, "example"));
            assert_ne!(a, points(variant, 1.0, "other"));
            assert_eq!(a.len(), count);
            assert_eq!(points(variant, f64::INFINITY, "example"), a);
            assert_eq!(points(variant, 500.0, "example").len(), max);
            for layer in 0..3 {
                assert!(a.iter().any(|p| p.layer == layer));
            }
            for p in a {
                assert!(
                    [p.x, p.y, p.size, p.angle, p.phase]
                        .into_iter()
                        .all(f64::is_finite)
                );
                assert!(p.size > 0.0 && p.size <= 93.0);
                if variant != Contour {
                    assert!(!(p.x > 22.0 && p.x < 78.0 && p.y > 18.0 && p.y < 84.0));
                }
            }
        }
    }

    #[test]
    fn coincident_pointer_uses_phase_direction_and_scroll_tracks_depth() {
        let piece = Piece {
            x: 50.0,
            y: 50.0,
            layer: 2,
            shape: 0,
            size: 25.0,
            phase: 0.0,
            angle: 0.0,
        };
        let field = Field {
            variant: Orbital,
            intensity: 1.0,
            phase: 0.0,
            scroll: 1.0,
            pointer: (100.0, 50.0),
            width: 200.0,
            height: 100.0,
        };
        assert_eq!(
            piece.transform(&field),
            "translateX(38px) translateY(-44.15px) translateZ(145px) rotate(0deg)"
        );
    }
}
