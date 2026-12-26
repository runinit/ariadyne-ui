//! A liquid particle field behind a selectable DOM wordmark.
//! Pass a signal as `controls_ref` to receive imperative commands. Word callbacks
//! receive a tuple of the word and its zero-based index, excluding whitespace.

mod engine;
mod runtime;

use crate::{
    attributes::{merge, style},
    motion::{BROWSER, use_motion_visibility},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
pub use engine::{
    BloomOptions, BloomParticle, BloomPoint, BloomSimulation, bloom_number, normalize_bloom_options,
};
use runtime::Runtime;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Palette inherited from the nearest theme boundary.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SemanticBloomTone {
    /// Pink.
    #[default]
    Signature,
    /// Olive.
    Memory,
    /// Four colors with blue connections.
    Together,
    /// Secondary text color.
    Ink,
}
impl SemanticBloomTone {
    /// CSS palette token.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Signature => "signature",
            Self::Memory => "memory",
            Self::Together => "together",
            Self::Ink => "ink",
        }
    }
}

enum Command {
    Gather,
    Scatter,
    Reset,
}

/// Commands remain usable during reduced motion and become inert after unmount.
#[derive(Clone, Copy, PartialEq)]
pub struct SemanticBloomControls(CopyValue<Option<Runtime>>);
impl SemanticBloomControls {
    fn run(self, command: Command) {
        if let Ok(slot) = self.0.try_read()
            && let Some(runtime) = slot.as_ref()
        {
            runtime.command(command);
        }
    }
    /// Attract particles to the wordmark, settling immediately while paused.
    pub fn gather(self) {
        self.run(Command::Gather);
    }
    /// Send particles outward.
    pub fn scatter(self) {
        self.run(Command::Scatter);
    }
    /// Restore the seeded arrangement with current physics.
    pub fn reset(self) {
        self.run(Command::Reset);
    }
}

fn whitespace(c: char) -> bool {
    // ECMAScript includes BOM but excludes the Unicode NEXT LINE character.
    c == '\u{feff}' || (c.is_whitespace() && c != '\u{85}')
}

fn runs(mut text: &str) -> impl Iterator<Item = (bool, &str)> {
    std::iter::from_fn(move || {
        let space = whitespace(text.chars().next()?);
        let end = text.find(|c| whitespace(c) != space).unwrap_or(text.len());
        let (run, rest) = text.split_at(end);
        text = rest;
        Some((space, run))
    })
}

/// Render a themed, interactive bloom behind readable text.
#[component]
pub fn SemanticBloom(
    /// Selectable wordmark with preserved whitespace.
    #[props(default = "Cojeev".to_string())]
    text: ReadSignal<String>,
    /// Particle palette.
    #[props(default = SemanticBloomTone::Signature)]
    tone: ReadSignal<SemanticBloomTone>,
    /// Wordmark scale, 0.55–1.6.
    #[props(default = 1.0)]
    size: ReadSignal<f64>,
    /// Artwork opacity, 0–1.
    #[props(default = 0.9)]
    opacity: ReadSignal<f64>,
    /// Freeze playback and pointer response.
    #[props(default = false)]
    paused: ReadSignal<bool>,
    /// Enable local pointer attraction.
    #[props(default = true)]
    interactive: ReadSignal<bool>,
    /// Simulation forces and density.
    #[props(default = BloomOptions::default())]
    physics: ReadSignal<BloomOptions>,
    /// Blur in CSS pixels, 0–20.
    #[props(default = 12.0)]
    softness: ReadSignal<f64>,
    /// Edge displacement, 0–40.
    #[props(default = 20.0)]
    edge_texture: ReadSignal<f64>,
    /// Stroke width in CSS pixels, 0–8. Zero disables connections.
    #[props(default = 4.0)]
    connection_width: ReadSignal<f64>,
    /// Repeatable initial arrangement.
    #[props(default = 42.0)]
    seed: ReadSignal<f64>,
    /// Receives the mounted controls.
    controls_ref: Option<Signal<Option<SemanticBloomControls>>>,
    /// Reports particle proximity to a word.
    on_word_active: Option<EventHandler<(String, usize)>>,
    /// Additional root attributes and pointer listeners.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let id = use_hook(|| format!("bloom-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    let (watch, stage) = use_motion_visibility();
    let moving = use_memo(move || {
        let visibility = stage();
        visibility.enabled
            && visibility.in_view
            && !paused()
            && bloom_number(physics().speed, 1., 0., 2.) > 0.
    });
    let mut host = use_signal(|| None::<web_sys::Element>);
    let mut renderer = use_signal(|| "still");
    let mut slot = use_hook(|| CopyValue::new(None::<Runtime>));
    let controls = SemanticBloomControls(slot);
    let mut bound = use_hook(|| CopyValue::new(None::<Signal<Option<SemanticBloomControls>>>));
    use_effect(use_reactive(&controls_ref, move |next| {
        if let Some(mut old) = bound.take()
            && let Ok(mut value) = old.try_write()
            && *value == Some(controls)
        {
            *value = None;
        }
        if let Some(mut new) = next
            && let Ok(mut value) = new.try_write()
        {
            *value = Some(controls);
        }
        bound.set(next);
    }));
    use_drop(move || {
        if let Ok(mut old) = bound.try_write()
            && let Some(mut signal) = old.take()
            && let Ok(mut value) = signal.try_write()
            && *value == Some(controls)
        {
            *value = None;
        }
        if let Ok(mut runtime) = slot.try_write() {
            runtime.take();
        }
    });
    let notify = use_callback(move |event| {
        if let Some(handler) = on_word_active {
            handler.call(event);
        }
    });
    use_effect(move || {
        let Some(el) = host() else { return };
        let safe_seed = bloom_number(seed(), 42., 0., f64::from(u32::MAX));
        let mut guard = slot.write();
        if guard.as_ref().is_none_or(|rt| rt.seed != safe_seed) {
            guard.take();
            *guard = Runtime::mount(el, safe_seed, notify);
            renderer.set(if guard.is_some() {
                "canvas"
            } else {
                "fallback"
            });
        }
        let _ = (tone(), text.read(), size());
        if let Some(rt) = guard.as_mut() {
            rt.configure(
                physics(),
                bloom_number(connection_width(), 4., 0., 8.),
                moving(),
                interactive(),
            );
        }
    });
    let mount = use_callback(move |event: MountedEvent| {
        watch.call(event.clone());
        if BROWSER {
            host.set(event.data().downcast::<web_sys::Element>().cloned());
        }
    });
    let track = use_callback(move |event: PointerEvent| {
        if !event.default_action_enabled() || !*interactive.peek() || !*moving.peek() {
            return;
        }
        let data = event.data();
        if let Some(native) = data.downcast::<web_sys::PointerEvent>()
            && !native.default_prevented()
            && let Some(rt) = slot.read().as_ref()
        {
            rt.track(native);
        }
    });
    let clear = use_callback(move |_: PointerEvent| {
        if let Some(rt) = slot.read().as_ref() {
            rt.clear_pointer();
        }
    });
    let up = use_callback(move |event: PointerEvent| {
        if event.pointer_type() != "mouse" {
            clear.call(event);
        }
    });
    let mut base = attributes!(div {
        class: "v-semantic-bloom",
        "data-slot": "semantic-bloom",
        "data-tone": tone().as_str(),
        "data-renderer": renderer(),
        "data-moving": if moving() && renderer() == "canvas" { "true" } else { "false" },
        onmounted: mount,
        onpointermove: track,
        onpointerleave: clear,
        onpointercancel: clear,
        onpointerup: up,
    });
    base.push(style("--bloom-size", bloom_number(size(), 1., 0.55, 1.6)));
    base.push(style(
        "--bloom-opacity",
        bloom_number(opacity(), 0.9, 0., 1.),
    ));
    let words = text.read();
    rsx! {
        div { ..merge(vec![base, attributes]),
            svg { class: "v-semantic-bloom__defs", "aria-hidden": "true", "focusable": "false",
                defs {
                    filter {
                        id: "{id}", x: "-20%", y: "-20%", width: "140%", height: "140%",
                        "color-interpolation-filters": "sRGB",
                        feGaussianBlur {
                            "in": "SourceGraphic", "stdDeviation": bloom_number(softness(), 12., 0., 20.),
                            "result": "blur",
                        }
                        feColorMatrix {
                            "in": "blur", "type": "matrix",
                            "values": "1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 19 -9",
                            "result": "goo",
                        }
                        feTurbulence {
                            "type": "fractalNoise", "baseFrequency": "0.01", "numOctaves": "3",
                            "result": "noise",
                        }
                        feDisplacementMap {
                            "in": "goo", "in2": "noise", "scale": bloom_number(edge_texture(), 20., 0., 40.),
                            "xChannelSelector": "R", "yChannelSelector": "G",
                        }
                        feComposite { "in": "SourceGraphic", "operator": "atop" }
                    }
                }
            }
            span { "data-slot": "bloom-fallback", "aria-hidden": "true" }
            canvas {
                "aria-hidden": "true", "data-slot": "bloom-canvas",
                style: "filter:url(#{id}) contrast(150%) brightness(100%)",
            }
            div { "data-slot": "bloom-wordmark",
                for (space, run) in runs(&words) {
                    if space {
                        "{run}"
                    } else {
                        span { "data-bloom-word": "true", "{run}" }
                    }
                }
            }
        }
    }
}
