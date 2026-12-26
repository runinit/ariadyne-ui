//! Canvas-sampled particle typography ported from `upstream/registry/cojeev/ui/particle-text.tsx`.
//!
//! Renders complete readable DOM text on the server and whenever motion is paused, offscreen, or
//! reduced. In the browser with motion active, samples the real font's alpha mask onto an offscreen
//! canvas and gathers those particles toward their glyph positions with local pointer repulsion.
//!
//! Note on props: `replay_key` is typed as `ReadSignal<u64>` to match [`use_reference_clock`]
//! rather than upstream's `number | string`.

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use std::{
    cell::{Cell, RefCell},
    f64::consts::TAU,
    rc::Rc,
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlElement};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::dom;
use crate::{
    attributes::merge,
    motion::BROWSER,
    ui::reference_text::{ReferenceTextSize, bounded, use_reference_clock, use_reference_text},
};

#[cfg(target_arch = "wasm32")]
const MAX_WIDTH: f64 = 900.0;
#[cfg(target_arch = "wasm32")]
const MAX_HEIGHT: f64 = 420.0;
const GATHER_DURATION_MS: f64 = 1800.0;
#[cfg(target_arch = "wasm32")]
const REPEL_STRENGTH: f64 = 34.0;

/// One sampled glyph particle with scattered start position `(x, y)` and target `(tx, ty)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ParticlePoint {
    x: f64,
    y: f64,
    tx: f64,
    ty: f64,
    seed: f64,
}

/// Matches JS `Math.round(Math.min(max, Math.max(1, value)))` for non-negative dimensions.
#[cfg_attr(not(test), allow(dead_code))]
fn round_canvas_dim(value: f64, max: f64) -> u32 {
    if !value.is_finite() {
        return 1;
    }
    (value.clamp(1.0, max) + 0.5).floor() as u32
}

/// Parses the leading numeric portion of a CSS length string (e.g. `"56px"`).
#[cfg_attr(not(test), allow(dead_code))]
fn parse_px(value: &str) -> f64 {
    let trimmed = value.trim();
    let end = trimmed
        .find(|c: char| !matches!(c, '0'..='9' | '.' | '-' | '+' | 'e' | 'E'))
        .unwrap_or(trimmed.len());
    trimmed[..end].parse::<f64>().unwrap_or(f64::NAN)
}

/// Sampling stride in CSS pixels matching upstream's particle budget cap.
#[cfg_attr(not(test), allow(dead_code))]
fn sampling_step(density: f64, width: f64, height: f64) -> f64 {
    bounded(density, 3.0, 10.0, 5.0).max((width * height / 4000.0).sqrt())
}

/// Wraps whitespace-separated words into lines that stay within `max_width`.
#[cfg_attr(not(test), allow(dead_code))]
fn wrap_words(text: &str, max_width: f64, measure: impl Fn(&str) -> f64) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next = if line.is_empty() {
            word.to_owned()
        } else {
            format!("{line} {word}")
        };
        if !line.is_empty() && measure(&next) > max_width {
            lines.push(std::mem::replace(&mut line, word.to_owned()));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Samples RGBA alpha mask bytes into scattered particles where `alpha > 100`.
#[cfg_attr(not(test), allow(dead_code))]
fn sample_particles(alpha: &[u8], width: u32, height: u32, step: f64) -> Vec<ParticlePoint> {
    if width == 0 || height == 0 || !step.is_finite() || step <= 0.0 {
        return Vec::new();
    }
    let w = f64::from(width);
    let h = f64::from(height);
    let stride = width as usize;
    let mut particles = Vec::new();
    let mut y = 0.0_f64;
    while y < h {
        let row = y.floor() as usize;
        let mut x = 0.0_f64;
        while x < w {
            let col = x.floor() as usize;
            let idx = (row * stride + col) * 4 + 3;
            if alpha.get(idx).copied().unwrap_or(0) > 100 {
                let seed = ((x * 13.0 + y * 7.0) % 101.0) / 101.0;
                particles.push(ParticlePoint {
                    tx: x,
                    ty: y,
                    x: w / 2.0 + (seed * 16.0).cos() * w * 0.6,
                    y: h / 2.0 + (seed * 19.0).sin() * h * 0.7,
                    seed,
                });
            }
            x += step;
        }
        y += step;
    }
    particles
}

/// Cubic ease-out gather progress over 1800ms.
#[cfg_attr(not(test), allow(dead_code))]
fn gather_factor(elapsed_ms: f64) -> f64 {
    let p = bounded(elapsed_ms / GATHER_DURATION_MS, 0.0, 1.0, 1.0);
    1.0 - (1.0 - p).powi(3)
}

/// Computes a particle's rendered `(x, y)` coordinate with gather interpolation and repulsion.
#[cfg_attr(not(test), allow(dead_code))]
fn particle_draw_pos(
    dot: ParticlePoint,
    gather: f64,
    pointer: Option<(f64, f64)>,
    radius: f64,
    repel_strength: f64,
) -> (f64, f64) {
    let mut x = dot.tx + (dot.x - dot.tx) * (1.0 - gather);
    let mut y = dot.ty + (dot.y - dot.ty) * (1.0 - gather);
    if let Some((px, py)) = pointer {
        let dx = x - px;
        let dy = y - py;
        let d = dx.hypot(dy);
        if d < radius && d > 0.0 {
            let force = (1.0 - d / radius).powi(2) * repel_strength;
            x += dx / d * force;
            y += dy / d * force;
        }
    }
    (x, y)
}

/// Maps viewport pointer coordinates into clamped canvas space.
#[cfg_attr(not(test), allow(dead_code))]
fn map_pointer(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
) -> Option<(f64, f64)> {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return None;
    }
    Some((
        (client_x - left) * width.min(900.0) / width,
        (client_y - top) * height.min(420.0) / height,
    ))
}

#[cfg(target_arch = "wasm32")]
struct RuntimeInner {
    host: HtmlElement,
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    text: String,
    density: f64,
    particle_size: f64,
    repel_radius: f64,
    width: f64,
    height: f64,
    ink: String,
    particles: Vec<ParticlePoint>,
    start_elapsed: Option<f64>,
    last_elapsed: f64,
    pointer: Option<(f64, f64)>,
    disposed: bool,
}

#[cfg(target_arch = "wasm32")]
impl RuntimeInner {
    fn update_ink(&mut self) {
        if self.disposed {
            return;
        }
        let Some(window) = dom::window() else { return };
        let Ok(Some(style)) = window.get_computed_style(self.host.as_ref()) else {
            return;
        };
        let next_ink = style.get_property_value("color").unwrap_or_default();
        if next_ink != self.ink {
            self.ink = next_ink;
            self.draw(self.last_elapsed);
        }
    }

    fn build(&mut self) {
        if self.disposed {
            return;
        }
        let rect = self.host.get_bounding_client_rect();
        let w = round_canvas_dim(rect.width(), MAX_WIDTH);
        let h = round_canvas_dim(rect.height(), MAX_HEIGHT);
        self.width = f64::from(w);
        self.height = f64::from(h);
        self.canvas.set_width(w);
        self.canvas.set_height(h);

        let Some(window) = dom::window() else { return };
        let Ok(Some(style)) = window.get_computed_style(self.host.as_ref()) else {
            return;
        };
        self.ink = style.get_property_value("color").unwrap_or_default();
        let font_family = style.get_property_value("font-family").unwrap_or_default();
        let raw_font_size = style.get_property_value("font-size").unwrap_or_default();

        let Some(doc) = dom::document() else { return };
        let Ok(sample_el) = doc.create_element("canvas") else {
            return;
        };
        let Ok(sample) = sample_el.dyn_into::<HtmlCanvasElement>() else {
            return;
        };
        sample.set_width(w);
        sample.set_height(h);

        let opts = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &opts,
            &JsValue::from_str("willReadFrequently"),
            &JsValue::TRUE,
        );
        let Some(mask) = sample
            .get_context_with_context_options("2d", &opts)
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<CanvasRenderingContext2d>().ok())
        else {
            return;
        };

        let mut font = bounded(parse_px(&raw_font_size) * 1.3, 20.0, 100.0, 64.0);
        mask.set_font(&format!("650 {font}px {font_family}"));
        let lines = wrap_words(&self.text, self.width * 0.85, |segment| {
            mask.measure_text(segment).map_or(0.0, |m| m.width())
        });
        let max_width = lines
            .iter()
            .filter_map(|line| mask.measure_text(line).ok().map(|m| m.width()))
            .fold(1.0_f64, f64::max);
        let block_height = (lines.len() as f64 * font * 1.2).max(font);
        font *= (self.width * 0.85 / max_width)
            .min(self.height * 0.7 / block_height)
            .min(1.0);
        mask.set_font(&format!("650 {font}px {font_family}"));
        mask.set_fill_style_str("#000");
        mask.set_text_align("center");
        mask.set_text_baseline("middle");
        let last_half = (lines.len() as f64 - 1.0) / 2.0;
        for (i, line) in lines.iter().enumerate() {
            let y = self.height / 2.0 + (i as f64 - last_half) * font * 1.2;
            let _ = mask.fill_text(line, self.width / 2.0, y);
        }

        let Ok(image) = mask.get_image_data(0.0, 0.0, self.width, self.height) else {
            sample.set_width(1);
            sample.set_height(1);
            return;
        };
        sample.set_width(1);
        sample.set_height(1);
        let data = image.data();
        let step = sampling_step(self.density, self.width, self.height);
        self.particles = sample_particles(&data.0, w, h, step);
        let ready = if self.particles.is_empty() {
            "false"
        } else {
            "true"
        };
        let _ = self.host.set_attribute("data-ready", ready);
        self.start_elapsed = None;
    }

    fn draw(&mut self, elapsed_ms: f64) -> bool {
        if self.disposed {
            return false;
        }
        self.last_elapsed = elapsed_ms;
        let start = *self.start_elapsed.get_or_insert(elapsed_ms);
        self.ctx.clear_rect(0.0, 0.0, self.width, self.height);
        self.ctx.set_fill_style_str(&self.ink);
        let gather = gather_factor(elapsed_ms - start);
        let radius = bounded(self.repel_radius, 10.0, 200.0, 70.0);
        let dot_radius = bounded(self.particle_size, 0.7, 4.0, 1.5);
        self.ctx.begin_path();
        for &dot in &self.particles {
            let (x, y) = particle_draw_pos(dot, gather, self.pointer, radius, REPEL_STRENGTH);
            self.ctx.move_to(x + dot_radius, y);
            let _ = self.ctx.arc(x, y, dot_radius, 0.0, TAU);
        }
        self.ctx.fill();
        gather < 1.0
    }
}

#[cfg(target_arch = "wasm32")]
struct ParticleRuntime {
    inner: Rc<RefCell<RuntimeInner>>,
    _resize: Option<dom::Resizes>,
    _theme: dom::ThemeObserver,
}

#[cfg(target_arch = "wasm32")]
impl ParticleRuntime {
    fn new(
        host: HtmlElement,
        canvas: HtmlCanvasElement,
        text: String,
        density: f64,
        particle_size: f64,
        repel_radius: f64,
        pointer: Rc<Cell<Option<(f64, f64)>>>,
    ) -> Option<Self> {
        let ctx = canvas
            .get_context("2d")
            .ok()??
            .dyn_into::<CanvasRenderingContext2d>()
            .ok()?;
        let inner = Rc::new(RefCell::new(RuntimeInner {
            host: host.clone(),
            canvas,
            ctx,
            text,
            density,
            particle_size,
            repel_radius,
            width: 1.0,
            height: 1.0,
            ink: String::new(),
            particles: Vec::new(),
            start_elapsed: None,
            last_elapsed: 0.0,
            pointer: pointer.get(),
            disposed: false,
        }));

        let resize = dom::Resizes::new({
            let inner = inner.clone();
            move |_| {
                if let Ok(mut guard) = inner.try_borrow_mut() {
                    let prev_elapsed = guard.last_elapsed;
                    guard.build();
                    guard.draw(prev_elapsed);
                }
            }
        });
        if let Some(observer) = &resize {
            observer.observe(host.as_ref());
        }

        let theme = dom::ThemeObserver::new(host.as_ref(), {
            let inner = inner.clone();
            move || {
                if let Ok(mut guard) = inner.try_borrow_mut() {
                    guard.update_ink();
                }
            }
        });

        inner.borrow_mut().build();

        let weak = Rc::downgrade(&inner);
        dom::on_fonts_ready(move || {
            if let Some(strong) = weak.upgrade()
                && let Ok(mut guard) = strong.try_borrow_mut()
            {
                let prev_elapsed = guard.last_elapsed;
                guard.build();
                guard.draw(prev_elapsed);
            }
        });

        Some(Self {
            inner,
            _resize: resize,
            _theme: theme,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for ParticleRuntime {
    fn drop(&mut self) {
        if let Ok(mut guard) = self.inner.try_borrow_mut() {
            guard.disposed = true;
            guard.pointer = None;
            guard.canvas.set_width(1);
            guard.canvas.set_height(1);
            let _ = guard.host.set_attribute("data-ready", "false");
        }
    }
}

/// Samples the active display font's alpha mask, then gathers those particles into readable text.
#[component]
pub fn ParticleText(
    /// Phrase to sample into particles and preserve as readable DOM text.
    text: ReadSignal<String>,
    /// Sampling stride in CSS pixels, clamped to `[3.0, 10.0]` (fallback `5.0`).
    #[props(default = 5.0)]
    density: ReadSignal<f64>,
    /// Radius of each rendered particle dot in CSS pixels, clamped to `[0.7, 4.0]` (fallback `1.5`).
    #[props(default = 1.5)]
    particle_size: ReadSignal<f64>,
    /// Pointer repulsion radius in CSS pixels, clamped to `[10.0, 200.0]` (fallback `70.0`).
    #[props(default = 70.0)]
    repel_radius: ReadSignal<f64>,
    /// Pauses particle motion and reveals the readable DOM text layer.
    #[props(default = false)]
    paused: ReadSignal<bool>,
    /// Changing this value resets the gather animation from the beginning.
    #[props(default = 0_u64)]
    replay_key: ReadSignal<u64>,
    /// Typographic stage size.
    #[props(default)]
    size: ReferenceTextSize,
    /// Optional caller pointer-move handler, invoked before internal repulsion tracking.
    #[props(default)]
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional caller pointer-leave handler, invoked before clearing pointer repulsion.
    #[props(default)]
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Extra attributes forwarded to the root `div`.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let ref_text = use_reference_text(paused());
    let running = ref_text.running;
    let vis_mount = ref_text.onmounted;

    #[cfg(target_arch = "wasm32")]
    let (host_el, canvas_el, pointer_cell, runtime_slot) = {
        let host_el = use_signal(|| None::<HtmlElement>);
        let canvas_el = use_signal(|| None::<HtmlCanvasElement>);
        let pointer_cell = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
        let runtime_slot = use_hook(|| Rc::new(RefCell::new(None::<ParticleRuntime>)));

        let runtime_drop = runtime_slot.clone();
        let pointer_drop = pointer_cell.clone();
        use_drop(move || {
            pointer_drop.set(None);
            let _ = runtime_drop.borrow_mut().take();
        });

        let runtime_eff = runtime_slot.clone();
        let pointer_eff = pointer_cell.clone();
        use_effect(move || {
            let active = running();
            let current_text = text();
            let current_density = density();
            let current_size = particle_size();
            let current_radius = repel_radius();
            let _ = replay_key();
            let host = host_el();
            let canvas = canvas_el();
            if !active {
                pointer_eff.set(None);
                let _ = runtime_eff.borrow_mut().take();
                return;
            }
            let (Some(host), Some(canvas)) = (host, canvas) else {
                let _ = runtime_eff.borrow_mut().take();
                return;
            };
            let _ = runtime_eff.borrow_mut().take();
            let next = ParticleRuntime::new(
                host,
                canvas,
                current_text,
                current_density,
                current_size,
                current_radius,
                pointer_eff.clone(),
            );
            *runtime_eff.borrow_mut() = next;
        });

        (host_el, canvas_el, pointer_cell, runtime_slot)
    };

    #[cfg(target_arch = "wasm32")]
    let runtime_draw = runtime_slot.clone();
    #[cfg(target_arch = "wasm32")]
    let pointer_draw = pointer_cell.clone();
    use_reference_clock(running.into(), replay_key, move |elapsed_ms, _| {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(rt) = runtime_draw.borrow().as_ref()
                && let Ok(mut guard) = rt.inner.try_borrow_mut()
            {
                guard.pointer = pointer_draw.get();
                return guard.draw(elapsed_ms);
            }
            false
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = elapsed_ms;
            false
        }
    });

    #[cfg(target_arch = "wasm32")]
    let mut host_mount = host_el;
    let on_host_mounted = use_callback(move |event: MountedEvent| {
        vis_mount.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        if BROWSER {
            let element = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            host_mount.set(element);
        }
    });

    #[cfg(target_arch = "wasm32")]
    let mut canvas_mount = canvas_el;
    let on_canvas_mounted = use_callback(move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        if BROWSER {
            let element = event
                .data()
                .downcast::<web_sys::Element>()
                .and_then(|el| el.clone().dyn_into::<HtmlCanvasElement>().ok());
            canvas_mount.set(element);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (event, BROWSER);
    });

    #[cfg(target_arch = "wasm32")]
    let pointer_move_cell = pointer_cell.clone();
    #[cfg(target_arch = "wasm32")]
    let runtime_move = runtime_slot.clone();
    #[cfg(target_arch = "wasm32")]
    let host_move = host_el;
    let on_pointer_move = use_callback(move |event: PointerEvent| {
        if let Some(handler) = onpointermove.as_ref() {
            handler.call(event.clone());
        }
        #[cfg(target_arch = "wasm32")]
        {
            if !*running.peek() {
                return;
            }
            let data = event.data();
            let Some(native) = data.downcast::<web_sys::PointerEvent>() else {
                return;
            };
            if native.default_prevented() || native.pointer_type() == "touch" {
                return;
            }
            let Some(host) = host_move.peek().clone() else {
                return;
            };
            let rect = host.get_bounding_client_rect();
            let (client_x, client_y) = dom::position(native);
            let next = map_pointer(
                client_x,
                client_y,
                rect.left(),
                rect.top(),
                rect.width(),
                rect.height(),
            );
            pointer_move_cell.set(next);
            if let Some(rt) = runtime_move.borrow().as_ref()
                && let Ok(mut guard) = rt.inner.try_borrow_mut()
                && guard
                    .start_elapsed
                    .is_some_and(|s| gather_factor(guard.last_elapsed - s) >= 1.0)
            {
                guard.pointer = next;
                let elapsed = guard.last_elapsed;
                guard.draw(elapsed);
            }
        }
    });

    #[cfg(target_arch = "wasm32")]
    let pointer_leave_cell = pointer_cell;
    #[cfg(target_arch = "wasm32")]
    let runtime_leave = runtime_slot;
    let on_pointer_leave = use_callback(move |event: PointerEvent| {
        if let Some(handler) = onpointerleave.as_ref() {
            handler.call(event);
        }
        #[cfg(target_arch = "wasm32")]
        {
            pointer_leave_cell.set(None);
            if let Some(rt) = runtime_leave.borrow().as_ref()
                && let Ok(mut guard) = rt.inner.try_borrow_mut()
                && guard
                    .start_elapsed
                    .is_some_and(|s| gather_factor(guard.last_elapsed - s) >= 1.0)
            {
                guard.pointer = None;
                let elapsed = guard.last_elapsed;
                guard.draw(elapsed);
            }
        }
    });

    let base = attributes!(div {
        class: "v-particle-text",
        "data-slot": "particle-text",
        "data-size": size.as_str(),
        "data-running": if running() { "true" } else { "false" },
        onmounted: on_host_mounted,
        onpointermove: on_pointer_move,
        onpointerleave: on_pointer_leave,
    });

    // Keep unused-warning quiet on native while matching upstream prop surface.
    let _ = (density, particle_size, repel_radius, replay_key);

    rsx! {
        div { ..merge(vec![base, attributes]),
            span { class: "v-particle-text__words", "{text()}" }
            canvas { "aria-hidden": "true", onmounted: on_canvas_mounted }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_canvas_dim_clamps_and_handles_non_finite() {
        assert_eq!(round_canvas_dim(0.0, 900.0), 1);
        assert_eq!(round_canvas_dim(-20.0, 900.0), 1);
        assert_eq!(round_canvas_dim(1200.4, 900.0), 900);
        assert_eq!(round_canvas_dim(100.5, 900.0), 101);
        assert_eq!(round_canvas_dim(f64::NAN, 900.0), 1);
        assert_eq!(round_canvas_dim(f64::INFINITY, 420.0), 1);
    }

    #[test]
    fn parse_px_extracts_numeric_value() {
        assert_eq!(parse_px("56px"), 56.0);
        assert_eq!(parse_px(" 32.5px "), 32.5);
        assert!(parse_px("auto").is_nan());
    }

    #[test]
    fn sampling_step_enforces_bounds_and_particle_budget() {
        assert_eq!(sampling_step(1.0, 100.0, 100.0), 3.0);
        assert_eq!(sampling_step(99.0, 100.0, 100.0), 10.0);
        assert_eq!(sampling_step(f64::NAN, 100.0, 100.0), 5.0);
        let budgeted = sampling_step(3.0, 800.0, 400.0);
        assert!((budgeted - (320_000.0_f64 / 4000.0).sqrt()).abs() < 1e-9);
    }

    #[test]
    fn wrap_words_breaks_lines_at_max_width() {
        let lines = wrap_words("Made of ideas today", 10.0, |s| s.len() as f64);
        assert_eq!(lines, vec!["Made of", "ideas", "today"]);
        assert!(wrap_words("   ", 10.0, |s| s.len() as f64).is_empty());
    }

    #[test]
    fn sample_particles_only_selects_opaque_pixels() {
        let mut rgba = vec![0u8; 4 * 4 * 4];
        // Pixel (2, 1) opaque above threshold 100.
        rgba[(4 + 2) * 4 + 3] = 150;
        // Pixel (0, 0) at threshold 100 should be excluded.
        rgba[3] = 100;
        let pts = sample_particles(&rgba, 4, 4, 1.0);
        assert_eq!(pts.len(), 1);
        assert_eq!((pts[0].tx, pts[0].ty), (2.0, 1.0));
        let expected_seed = ((2.0_f64 * 13.0 + 7.0) % 101.0) / 101.0;
        assert!((pts[0].seed - expected_seed).abs() < 1e-12);
    }

    #[test]
    fn gather_and_repel_match_upstream_math() {
        assert_eq!(gather_factor(0.0), 0.0);
        assert_eq!(gather_factor(1800.0), 1.0);
        assert_eq!(gather_factor(5000.0), 1.0);
        let mid = gather_factor(900.0);
        assert!((mid - 0.875).abs() < 1e-12);

        let dot = ParticlePoint {
            x: 0.0,
            y: 0.0,
            tx: 100.0,
            ty: 50.0,
            seed: 0.5,
        };
        assert_eq!(particle_draw_pos(dot, 1.0, None, 70.0, 34.0), (100.0, 50.0));
        let (rx, ry) = particle_draw_pos(dot, 1.0, Some((65.0, 50.0)), 70.0, 34.0);
        let expected = 100.0 + (1.0 - 35.0_f64 / 70.0).powi(2) * 34.0;
        assert!((rx - expected).abs() < 1e-12);
        assert!((ry - 50.0).abs() < 1e-12);
    }

    #[test]
    fn map_pointer_scales_into_clamped_canvas_bounds() {
        assert_eq!(
            map_pointer(110.0, 60.0, 10.0, 20.0, 1000.0, 500.0),
            Some((90.0, 33.6))
        );
        assert_eq!(map_pointer(0.0, 0.0, 0.0, 0.0, 0.0, 100.0), None);
    }
}
