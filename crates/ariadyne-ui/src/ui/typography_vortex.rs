//! Nested counter-rotating glyph rings with a local dissolution lens and a finite suction pulse.
//!
//! Exports [`TypographyVortex`].

use super::reference_text::{ReferenceTextSize, bounded, use_reference_clock, use_reference_text};
use crate::{attributes::merge, motion::geometry::push_fixed};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(target_arch = "wasm32")]
use std::{cell::Cell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

#[cfg(any(test, target_arch = "wasm32"))]
const VIEWBOX_W: f64 = 640.0;
#[cfg(any(test, target_arch = "wasm32"))]
const VIEWBOX_H: f64 = 440.0;
#[cfg(target_arch = "wasm32")]
const CENTER_X: f64 = 320.0;
#[cfg(target_arch = "wasm32")]
const CENTER_Y: f64 = 220.0;
#[cfg(target_arch = "wasm32")]
const LENS_RADIUS: &str = "48";
#[cfg(any(test, target_arch = "wasm32"))]
const PULSE_DURATION_MS: f64 = 1400.0;
const DUST_COUNT: usize = 22;

static NEXT_VORTEX_ID: AtomicUsize = AtomicUsize::new(1);

fn ring_count(rings: f64) -> usize {
    bounded(rings, 3.0, 10.0, 7.0).floor() as usize
}

fn ring_radius(index: usize) -> f64 {
    55.0 + index as f64 * 24.0
}

fn ring_path_d(index: usize) -> String {
    let r = 55_isize + index as isize * 24;
    let y0 = 220 - r;
    let d = 2 * r;
    format!("M320 {y0}a{r} {r} 0 1 1 0 {d}a{r} {r} 0 1 1 0 -{d}")
}

fn ring_text_length(index: usize) -> f64 {
    2.0 * std::f64::consts::PI * ring_radius(index)
}

fn ring_text(text: &str, index: usize) -> String {
    let len = text.encode_utf16().count().max(1);
    let repeats = ((16 + index * 8) as f64 / len as f64).ceil() as usize;
    format!("{text} · ").repeat(repeats.max(2))
}

fn js_fixed_3(value: f64) -> String {
    let mut out = String::new();
    push_fixed(&mut out, value, 3);
    if out.contains('.') {
        while out.ends_with('0') {
            out.pop();
        }
        if out.ends_with('.') {
            out.pop();
        }
    }
    if out == "-0" { "0".to_owned() } else { out }
}

fn dust_dot(index: usize) -> (String, String, f64) {
    let i = index as f64;
    let angle = i * 2.4;
    let radius = 24.0 + i * 1.6;
    (
        js_fixed_3(angle.cos() * radius),
        js_fixed_3(angle.sin() * radius),
        1.0 + (index % 3) as f64 * 0.5,
    )
}

#[cfg(any(test, target_arch = "wasm32"))]
fn vortex_ring_angle(time_ms: f64, pace: f64, index: usize) -> f64 {
    let dir = if index % 2 == 1 { -1.0 } else { 1.0 };
    time_ms * 0.003 * pace * dir * (1.0 + index as f64 * 0.12)
}

#[cfg(any(test, target_arch = "wasm32"))]
fn vortex_pulse_frame(time_ms: f64, pulse_start_ms: f64) -> (f64, &'static str) {
    let p = bounded(
        (time_ms - pulse_start_ms) / PULSE_DURATION_MS,
        0.0,
        1.0,
        1.0,
    );
    let scale = 1.0 - (p * std::f64::consts::PI).sin() * 0.7;
    let state = if p < 1.0 { "suction" } else { "ambient" };
    (scale, state)
}

#[cfg(any(test, target_arch = "wasm32"))]
fn pointer_to_viewbox(
    client_x: f64,
    client_y: f64,
    rect_left: f64,
    rect_top: f64,
    rect_w: f64,
    rect_h: f64,
) -> Option<(f64, f64)> {
    if !rect_w.is_finite() || !rect_h.is_finite() || rect_w <= 0.0 || rect_h <= 0.0 {
        return None;
    }
    let scale = (rect_w / VIEWBOX_W).min(rect_h / VIEWBOX_H);
    if scale <= 0.0 {
        return None;
    }
    let offset_x = (rect_w - VIEWBOX_W * scale) * 0.5;
    let offset_y = (rect_h - VIEWBOX_H * scale) * 0.5;
    let x = (client_x - rect_left - offset_x) / scale;
    let y = (client_y - rect_top - offset_y) / scale;
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

#[cfg(target_arch = "wasm32")]
fn is_pointer_default_prevented(event: &PointerEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    event
        .data()
        .downcast::<web_sys::Event>()
        .is_some_and(web_sys::Event::default_prevented)
}

#[cfg(target_arch = "wasm32")]
fn clear_lens(host: &DomElement) {
    if let Ok(Some(lens)) = host.query_selector("svg.v-typography-vortex__field defs mask circle") {
        let _ = lens.set_attribute("r", "0");
    }
    if let Ok(Some(dust)) =
        host.query_selector("svg.v-typography-vortex__field g.v-typography-vortex__dust")
    {
        let _ = dust.set_attribute("opacity", "0");
    }
}

#[cfg(target_arch = "wasm32")]
fn clear_field_transform(host: &DomElement) {
    if let Ok(Some(field)) = host.query_selector("svg.v-typography-vortex__field > g") {
        let _ = field.remove_attribute("transform");
    }
}

/// Nested counter-rotating glyph rings, a local dissolution lens, and a finite suction pulse.
///
/// Renders complete readable text in `.v-typography-vortex__label` before hydration, when paused,
/// when offscreen, and under reduced motion. Repeated SVG rings are decorative (`aria-hidden`).
#[component]
pub fn TypographyVortex(
    /// Short text phrase repeated along concentric rings and displayed in the center label.
    #[props(into)]
    text: String,
    /// Number of concentric glyph rings, bounded to `3..=10` (defaults to `7`).
    #[props(default = 7.0)]
    rings: f64,
    /// Rotation speed multiplier, bounded to `0.0..=3.0` (defaults to `1.0`).
    #[props(default = 1.0)]
    speed: f64,
    /// When `true`, freezes ring rotation and disables the pointer dissolution lens.
    #[props(default = false)]
    paused: bool,
    /// Typographic scale for the stage (`sm`, `default`, `lg`).
    #[props(default)]
    size: ReferenceTextSize,
    /// Change to a positive value to pull rings inward in a finite 1.4s suction pulse.
    #[props(default = 0)]
    pulse: u64,
    /// Optional handler invoked on pointer move before updating the dissolution lens.
    #[props(default)]
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional handler invoked when the pointer leaves the stage.
    #[props(default)]
    onpointerleave: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let vortex_id =
        use_hook(|| format!("vortex-{}", NEXT_VORTEX_ID.fetch_add(1, Ordering::Relaxed)));
    let vis = use_reference_text(paused);
    #[cfg(target_arch = "wasm32")]
    let mut host_el: Signal<Option<DomElement>> = use_signal(|| None);

    let count = ring_count(rings);
    let pace = bounded(speed, 0.0, 3.0, 1.0);
    let pace_sig = use_signal(|| pace);
    let mut pace_mut = pace_sig;
    if (*pace_mut.peek()).to_bits() != pace.to_bits() {
        pace_mut.set(pace);
    }

    let pulse_sig = use_signal(|| pulse);
    let mut pulse_mut = pulse_sig;
    if *pulse_mut.peek() != pulse {
        pulse_mut.set(pulse);
    }

    let active = use_memo(move || (vis.running)() && pace_sig() > 0.0);
    let replay_key = use_signal(|| 0_u64);

    #[cfg(target_arch = "wasm32")]
    let pulse_start = use_hook(|| Rc::new(Cell::new(-10_000.0_f64)));
    #[cfg(target_arch = "wasm32")]
    let clock = use_hook(|| Rc::new(Cell::new(0.0_f64)));

    #[cfg(target_arch = "wasm32")]
    {
        let pulse_start_eff = pulse_start.clone();
        let clock_eff = clock.clone();
        use_effect(move || {
            if pulse_sig() > 0 {
                pulse_start_eff.set(clock_eff.get());
            }
        });

        let running_sig = vis.running;
        use_effect(move || {
            if !running_sig()
                && let Some(host) = host_el()
            {
                clear_lens(&host);
                clear_field_transform(&host);
            }
        });
    }

    #[cfg(target_arch = "wasm32")]
    let pulse_start_tick = pulse_start.clone();
    #[cfg(target_arch = "wasm32")]
    let clock_tick = clock.clone();
    use_reference_clock(active.into(), replay_key.into(), move |time, _delta| {
        #[cfg(target_arch = "wasm32")]
        {
            clock_tick.set(time);
            let Some(host) = host_el.peek().clone() else {
                return true;
            };
            let current_pace = *pace_sig.peek();
            if let Ok(nodes) = host.query_selector_all("[data-vortex-ring]") {
                for i in 0..nodes.length() {
                    if let Some(node) = nodes.item(i)
                        && let Ok(el) = node.dyn_into::<web_sys::Element>()
                    {
                        let angle = vortex_ring_angle(time, current_pace, i as usize);
                        let _ = el.set_attribute(
                            "transform",
                            &format!("rotate({angle} {CENTER_X} {CENTER_Y})"),
                        );
                    }
                }
            }
            let (scale, state) = vortex_pulse_frame(time, pulse_start_tick.get());
            if let Ok(Some(field)) = host.query_selector("svg.v-typography-vortex__field > g") {
                let _ = field.set_attribute(
                    "transform",
                    &format!(
                        "translate({CENTER_X} {CENTER_Y}) scale({scale}) translate(-{CENTER_X} -{CENTER_Y})"
                    ),
                );
            }
            let _ = host.set_attribute("data-state", state);
            true
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = time;
            false
        }
    });

    let running_now = (vis.running)() && pace > 0.0;
    let onmounted_vis = vis.onmounted;
    let on_mounted = move |event: MountedEvent| {
        onmounted_vis.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(el) = event.data().downcast::<DomElement>() {
                host_el.set(Some(el.clone()));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = event;
        }
    };

    #[cfg(target_arch = "wasm32")]
    let running_move = vis.running;
    let on_pointer_move = move |event: PointerEvent| {
        if let Some(handler) = onpointermove.as_ref() {
            handler.call(event.clone());
        }
        #[cfg(target_arch = "wasm32")]
        {
            if !*running_move.peek()
                || is_pointer_default_prevented(&event)
                || event.data().pointer_type() == "touch"
            {
                return;
            }
            let Some(host) = host_el.peek().clone() else {
                return;
            };
            let Ok(Some(svg)) = host.query_selector("svg.v-typography-vortex__field") else {
                return;
            };
            let rect = svg.get_bounding_client_rect();
            let (client_x, client_y) = event
                .data()
                .downcast::<web_sys::PointerEvent>()
                .map_or_else(
                    || {
                        let c = event.data().client_coordinates();
                        (c.x, c.y)
                    },
                    crate::motion::browser::dom::position,
                );
            let Some((x, y)) = pointer_to_viewbox(
                client_x,
                client_y,
                rect.left(),
                rect.top(),
                rect.width(),
                rect.height(),
            ) else {
                return;
            };
            if let Ok(Some(lens)) = svg.query_selector("defs mask circle") {
                let _ = lens.set_attribute("cx", &x.to_string());
                let _ = lens.set_attribute("cy", &y.to_string());
                let _ = lens.set_attribute("r", LENS_RADIUS);
            }
            if let Ok(Some(dust)) = svg.query_selector("g.v-typography-vortex__dust") {
                let _ = dust.set_attribute("transform", &format!("translate({x} {y})"));
                let _ = dust.set_attribute("opacity", "1");
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = event;
        }
    };

    let on_pointer_leave = move |event: PointerEvent| {
        if let Some(handler) = onpointerleave.as_ref() {
            handler.call(event);
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(host) = host_el.peek().clone() {
                clear_lens(&host);
            }
        }
    };

    let base = attributes!(div {
        "data-slot": "typography-vortex",
        "data-size": size.as_str(),
        "data-running": if running_now { "true" } else { "false" },
        class: "v-typography-vortex",
        onmounted: on_mounted,
        onpointermove: on_pointer_move,
        onpointerleave: on_pointer_leave,
    });

    let mask_id = format!("{vortex_id}-lens");
    let mask_url = format!("url(#{mask_id})");

    rsx! {
        div { ..merge(vec![base, attributes]),
            svg {
                view_box: "0 0 640 440",
                "aria-hidden": "true",
                class: "v-typography-vortex__field",
                defs {
                    mask { id: "{mask_id}",
                        rect { width: "640", height: "440", fill: "white" }
                        circle { r: "0", fill: "black" }
                    }
                    for i in 0..count {
                        path {
                            key: "{i}",
                            id: "{vortex_id}-{i}",
                            d: "{ring_path_d(i)}",
                        }
                    }
                }
                g {
                    g { mask: "{mask_url}",
                        for i in 0..count {
                            g { key: "{i}", "data-vortex-ring": "",
                                text {
                                    font_size: "{10.0 + i as f64 * 0.7}",
                                    opacity: "{0.38 + i as f64 * 0.07}",
                                    textPath {
                                        href: "#{vortex_id}-{i}",
                                        text_length: "{ring_text_length(i)}",
                                        length_adjust: "spacingAndGlyphs",
                                        "{ring_text(&text, i)}"
                                    }
                                }
                            }
                        }
                    }
                }
                g { opacity: "0", class: "v-typography-vortex__dust",
                    for i in 0..DUST_COUNT {
                        {
                            let (cx, cy, r) = dust_dot(i);
                            rsx! {
                                circle { key: "{i}", cx: "{cx}", cy: "{cy}", r: "{r}" }
                            }
                        }
                    }
                }
            }
            span { class: "v-typography-vortex__label", "{text}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_count_clamps_and_rejects_non_finite() {
        assert_eq!(ring_count(1.0), 3);
        assert_eq!(ring_count(20.0), 10);
        assert_eq!(ring_count(f64::NAN), 7);
        assert_eq!(ring_count(f64::INFINITY), 7);
        assert_eq!(ring_count(8.9), 8);
    }

    #[test]
    fn ring_text_uses_utf16_length_and_minimum_two_repeats() {
        assert_eq!(
            ring_text("Ideas find their orbit", 0),
            "Ideas find their orbit · ".repeat(2)
        );
        assert_eq!(
            ring_text("Ideas find their orbit", 7),
            "Ideas find their orbit · ".repeat(4)
        );
        assert_eq!(
            ring_text("A 👩\u{200D}🚀 thought", 0),
            "A 👩\u{200D}🚀 thought · ".repeat(2)
        );
        assert_eq!(ring_text("", 0), " · ".repeat(16));
    }

    #[test]
    fn ring_path_d_allows_negative_top_y_for_outer_rings() {
        assert_eq!(
            ring_path_d(0),
            "M320 165a55 55 0 1 1 0 110a55 55 0 1 1 0 -110"
        );
        assert_eq!(
            ring_path_d(7),
            "M320 -3a223 223 0 1 1 0 446a223 223 0 1 1 0 -446"
        );
        assert_eq!(
            ring_path_d(9),
            "M320 -51a271 271 0 1 1 0 542a271 271 0 1 1 0 -542"
        );
    }

    #[test]
    fn dust_dot_matches_js_fixed_three_format() {
        let (cx, cy, r) = dust_dot(0);
        assert_eq!((cx.as_str(), cy.as_str(), r), ("24", "0", 1.0));
        let (cx1, cy1, r1) = dust_dot(1);
        assert_eq!(r1, 1.5);
        assert_eq!(cx1, js_fixed_3(2.4_f64.cos() * 25.6));
        assert_eq!(cy1, js_fixed_3(2.4_f64.sin() * 25.6));
        assert_eq!(js_fixed_3(-0.0), "0");
    }

    #[test]
    fn ring_angle_counter_rotates_and_accelerates_outward() {
        assert_eq!(vortex_ring_angle(0.0, 1.0, 0), 0.0);
        assert!(vortex_ring_angle(1000.0, 1.0, 0) > 0.0);
        assert!(vortex_ring_angle(1000.0, 1.0, 1) < 0.0);
        assert!(vortex_ring_angle(1000.0, 1.0, 2) > vortex_ring_angle(1000.0, 1.0, 0));
    }

    #[test]
    fn pulse_frame_pulls_inward_then_returns_to_ambient() {
        let (scale_idle, state_idle) = vortex_pulse_frame(0.0, -10_000.0);
        assert_eq!(state_idle, "ambient");
        assert!((scale_idle - 1.0).abs() < 1e-12);

        let (scale_start, state_start) = vortex_pulse_frame(100.0, 100.0);
        assert_eq!(state_start, "suction");
        assert!((scale_start - 1.0).abs() < 1e-12);

        let (scale_mid, state_mid) = vortex_pulse_frame(800.0, 100.0);
        assert_eq!(state_mid, "suction");
        assert!((scale_mid - 0.3).abs() < 1e-12);

        let (scale_end, state_end) = vortex_pulse_frame(1500.0, 100.0);
        assert_eq!(state_end, "ambient");
        assert!((scale_end - 1.0).abs() < 1e-12);
    }

    #[test]
    fn pointer_to_viewbox_handles_meet_letterboxing() {
        assert_eq!(
            pointer_to_viewbox(320.0, 220.0, 0.0, 0.0, 640.0, 440.0),
            Some((320.0, 220.0))
        );
        // Wider container (1000x440): 180px horizontal letterbox on each side.
        assert_eq!(
            pointer_to_viewbox(180.0, 0.0, 0.0, 0.0, 1000.0, 440.0),
            Some((0.0, 0.0))
        );
        assert_eq!(pointer_to_viewbox(10.0, 10.0, 0.0, 0.0, 0.0, 440.0), None);
    }
}
