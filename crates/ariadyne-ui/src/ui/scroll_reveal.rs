//! Native scroll-driven word reveal and phrase leveling.
//!
//! `progress`, `paused`, `text`, and `scroll_target` accept reactive `ReadSignal` values so
//! updates do not require remounting the host. Outside a browser, the component renders still,
//! fully legible markup with `data-running="false"` and no inline motion styles.

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

#[cfg(target_arch = "wasm32")]
use crate::motion::{
    BROWSER,
    browser::{
        dom::{self, ElementExt, StyleExt},
        frame,
    },
};
#[cfg(any(target_arch = "wasm32", test))]
use crate::ui::reference_text::{bounded, scroll_word_progress};
use crate::{
    attributes::merge,
    ui::reference_text::{ReferenceTextSize, use_reference_text},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

#[derive(Clone, Debug, PartialEq, Eq)]
enum WordToken<'a> {
    Space(&'a str),
    Word(&'a str),
}

/// Splits text on runs of whitespace, keeping whitespace segments as plain text nodes.
fn split_words(text: &str) -> Vec<WordToken<'_>> {
    let mut tokens = Vec::new();
    let mut start = 0;
    let mut in_space: Option<bool> = None;
    for (idx, ch) in text.char_indices() {
        let ws = ch.is_whitespace();
        match in_space {
            None => {
                in_space = Some(ws);
                start = idx;
            }
            Some(prev) if prev != ws => {
                let slice = &text[start..idx];
                tokens.push(if prev {
                    WordToken::Space(slice)
                } else {
                    WordToken::Word(slice)
                });
                start = idx;
                in_space = Some(ws);
            }
            Some(_) => {}
        }
    }
    if let Some(prev) = in_space {
        let slice = &text[start..];
        tokens.push(if prev {
            WordToken::Space(slice)
        } else {
            WordToken::Word(slice)
        });
    }
    tokens
}

#[cfg(any(target_arch = "wasm32", test))]
fn clean_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Computes normalized reveal progress in `0.0..=1.0` matching upstream `ScrollReveal`.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn reveal_progress(
    running: bool,
    controlled: Option<f64>,
    box_top: f64,
    root_top: f64,
    root_height: f64,
) -> f64 {
    if !running {
        return 1.0;
    }
    match controlled {
        Some(p) => bounded(p, 0.0, 1.0, 1.0),
        None => bounded(
            (root_height * 0.9 - (box_top - root_top)) / (root_height * 0.65),
            0.0,
            1.0,
            1.0,
        ),
    }
}

/// Computes the phrase tilt in degrees for the current reveal `progress`.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn reveal_rotation(rotation: f64, progress: f64) -> f64 {
    clean_zero(bounded(rotation, -12.0, 12.0, -3.0) * (1.0 - progress))
}

/// Computes `(opacity, blur_px)` for one word at its local `word_progress`.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn reveal_word_style(blur: f64, word_progress: f64) -> (f64, f64) {
    let opacity = 0.28 + 0.72 * word_progress;
    let blur_px = clean_zero(bounded(blur, 0.0, 8.0, 3.0) * (1.0 - word_progress));
    (opacity, blur_px)
}

#[cfg(target_arch = "wasm32")]
struct ScrollRevealGuard {
    _scroll: Option<dom::Listener>,
    _resize: Option<dom::Listener>,
    pending: Rc<RefCell<Option<frame::Ticker>>>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for ScrollRevealGuard {
    fn drop(&mut self) {
        let _ = self.pending.borrow_mut().take();
    }
}

#[cfg(target_arch = "wasm32")]
fn paint_host(
    el: &HtmlElement,
    running: bool,
    controlled: Option<f64>,
    scroll_target: Option<&HtmlElement>,
    blur: f64,
    rotation: f64,
) {
    let box_rect = el.get_bounding_client_rect();
    let root_rect = scroll_target.map(|target| target.get_bounding_client_rect());
    let height = root_rect
        .as_ref()
        .map(|rect| rect.height())
        .unwrap_or_else(|| {
            dom::window()
                .and_then(|w| w.inner_height().ok())
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0)
        });
    let top = root_rect.as_ref().map(|rect| rect.top()).unwrap_or(0.0);
    let p = reveal_progress(running, controlled, box_rect.top(), top, height);
    let rot = reveal_rotation(rotation, p);
    el.style_to("--scroll-reveal-rotation", &format!("{rot}deg"));
    el.attr("data-progress", &format!("{p:.3}"));

    if let Ok(words) = el.query_selector_all("[data-scroll-word]") {
        let count = words.length() as usize;
        for idx in 0..words.length() {
            if let Some(word) = words
                .item(idx)
                .and_then(|node| node.dyn_into::<HtmlElement>().ok())
            {
                let q = scroll_word_progress(p, idx as usize, count);
                let (opacity, blur_px) = reveal_word_style(blur, q);
                word.style_to("opacity", &format!("{opacity}"));
                word.style_to("filter", &format!("blur({blur_px}px)"));
            }
        }
    }
}

/// Continuously resolves word opacity and blur while leveling the phrase with scroll progress.
#[component]
pub fn ScrollReveal(
    /// Text phrase whose words progressively sharpen and un-tilt as it scrolls into view.
    text: ReadSignal<String>,
    /// Optional controlled progress in `0.0..=1.0`; omit for native scroll tracking.
    #[props(default)]
    progress: ReadSignal<Option<f64>>,
    /// Optional scroll container whose viewport bounds drive progress instead of the window.
    #[props(default)]
    scroll_target: ReadSignal<Option<HtmlElement>>,
    /// Maximum blur radius in pixels at progress `0.0` (clamped to `0.0..=8.0`).
    #[props(default = 3.0)]
    blur: f64,
    /// Starting tilt angle in degrees at progress `0.0` (clamped to `-12.0..=12.0`).
    #[props(default = -3.0)]
    rotation: f64,
    /// Pauses live scroll tracking and holds the still, fully legible resting state.
    #[props(default)]
    paused: ReadSignal<bool>,
    /// Typographic scale for the reveal stage.
    #[props(default)]
    size: ReferenceTextSize,
    /// Optional mount handler chained after internal visibility and scroll registration.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Forwarded HTML attributes merged onto the root container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let visibility = use_reference_text(paused());
    let running = visibility.running;
    let mut host_el = use_signal(|| None::<HtmlElement>);

    #[cfg(target_arch = "wasm32")]
    {
        let guard: Rc<RefCell<Option<ScrollRevealGuard>>> =
            use_hook(|| Rc::new(RefCell::new(None)));
        let guard_drop = Rc::clone(&guard);
        use_drop(move || {
            let _ = guard_drop.borrow_mut().take();
        });

        let guard_eff = Rc::clone(&guard);
        use_effect(move || {
            let _ = guard_eff.borrow_mut().take();
            let el = host_el();
            let is_running = running();
            let controlled = progress();
            let target = scroll_target();
            let _text = text();
            if !BROWSER {
                return;
            }
            let Some(el) = el else { return };

            paint_host(&el, is_running, controlled, target.as_ref(), blur, rotation);

            if !is_running || controlled.is_some() {
                return;
            }

            let pending: Rc<RefCell<Option<frame::Ticker>>> = Rc::new(RefCell::new(None));
            let paint_fn: Rc<dyn Fn()> = {
                let el = el.clone();
                let target = target.clone();
                Rc::new(move || {
                    paint_host(&el, true, None, target.as_ref(), blur, rotation);
                })
            };

            let make_schedule = {
                let pending = Rc::clone(&pending);
                let paint_fn = Rc::clone(&paint_fn);
                move || {
                    let pending = Rc::clone(&pending);
                    let paint_fn = Rc::clone(&paint_fn);
                    move |_: web_sys::Event| {
                        let _ = pending.borrow_mut().take();
                        let pending_inner = Rc::clone(&pending);
                        let paint_once = Rc::clone(&paint_fn);
                        let ticker = frame::repeat(move |_| {
                            let _ = pending_inner.borrow_mut().take();
                            paint_once();
                        });
                        *pending.borrow_mut() = Some(ticker);
                    }
                }
            };

            let scroll_listener = target
                .as_ref()
                .map(|t| dom::listen(t, "scroll", make_schedule()))
                .or_else(|| dom::window().map(|w| dom::listen(&w, "scroll", make_schedule())));
            let resize_listener = dom::window().map(|w| dom::listen(&w, "resize", make_schedule()));

            *guard_eff.borrow_mut() = Some(ScrollRevealGuard {
                _scroll: scroll_listener,
                _resize: resize_listener,
                pending,
            });
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (progress, scroll_target, blur, rotation, &mut host_el);
    }

    let handle_mounted = use_callback(move |event: MountedEvent| {
        visibility.onmounted.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|e| e.clone().unchecked_into::<HtmlElement>());
            host_el.set(el);
        }
        if let Some(handler) = onmounted {
            handler.call(event);
        }
    });

    let current_text = text();
    let is_running = running();
    let words = split_words(&current_text);
    let base = attributes!(div {
        class: "v-scroll-reveal",
        "data-slot": "scroll-reveal",
        "data-size": size.as_str(),
        "data-running": if is_running { "true" } else { "false" },
        onmounted: handle_mounted,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            span { class: "v-scroll-reveal__accessible", "{current_text}" }
            span { "aria-hidden": "true", class: "v-scroll-reveal__words",
                for (i, token) in words.iter().enumerate() {
                    match token {
                        WordToken::Space(ws) => rsx! { "{ws}" },
                        WordToken::Word(word) => rsx! {
                            span { key: "{i}", "data-scroll-word": "", "{word}" }
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_words_and_preserves_whitespace_runs() {
        assert_eq!(
            split_words("Make  room\tfor work"),
            vec![
                WordToken::Word("Make"),
                WordToken::Space("  "),
                WordToken::Word("room"),
                WordToken::Space("\t"),
                WordToken::Word("for"),
                WordToken::Space(" "),
                WordToken::Word("work"),
            ]
        );
        assert!(split_words("").is_empty());
    }

    #[test]
    fn progress_clamps_and_resolves_when_stopped() {
        assert_eq!(reveal_progress(false, Some(0.1), 500.0, 0.0, 200.0), 1.0);
        assert_eq!(reveal_progress(true, Some(f64::NAN), 0.0, 0.0, 200.0), 1.0);
        assert_eq!(reveal_progress(true, Some(-2.0), 0.0, 0.0, 200.0), 0.0);
        assert_eq!(reveal_progress(true, Some(0.55), 0.0, 0.0, 200.0), 0.55);

        let p_start = reveal_progress(true, None, 180.0, 0.0, 200.0);
        assert!((p_start - 0.0).abs() < 1e-12);
        let p_mid = reveal_progress(true, None, 115.0, 0.0, 200.0);
        assert!((p_mid - 0.5).abs() < 1e-12);
        let p_end = reveal_progress(true, None, 50.0, 0.0, 200.0);
        assert!((p_end - 1.0).abs() < 1e-12);
    }

    #[test]
    fn rotation_and_word_styles_bound_extremes_and_avoid_negative_zero() {
        assert_eq!(reveal_rotation(-3.0, 1.0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(reveal_rotation(-99.0, 0.0), -12.0);
        assert_eq!(reveal_rotation(f64::INFINITY, 0.0), -3.0);

        assert_eq!(reveal_word_style(3.0, 0.0), (0.28, 3.0));
        assert_eq!(reveal_word_style(3.0, 1.0).0, 1.0);
        assert_eq!(reveal_word_style(3.0, 1.0).1.to_bits(), 0.0_f64.to_bits());
        assert_eq!(reveal_word_style(99.0, 0.0).1, 8.0);
        assert_eq!(reveal_word_style(f64::NAN, 0.0).1, 3.0);
    }

    #[test]
    fn endpoints_preserve_every_word() {
        for i in 0..50 {
            assert_eq!(scroll_word_progress(1.0, i, 50), 1.0);
        }
        assert_eq!(scroll_word_progress(0.0, 0, 50), 0.0);
    }
}
