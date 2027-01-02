//! Groups conversational content, reactions, timestamps, and typing state into message bubbles.
//!
//! No-op `size="default"` axes across the family and no-op `variant="default"` axes on [`Bubble`],
//! [`BubbleGap`], and [`BubbleTime`] are omitted. To combine a speech tail with outgoing styling,
//! pass `variant: BubbleContentVariant::Me` together with `class: "-tail"`.

use super::{Button, ButtonShape, ButtonSize, ButtonType, ButtonVariant, ControlRadius};
use crate::attributes::attributes;
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        BROWSER, MorphCategory,
        animation::bezier,
        browser::{dom, frame},
        choreography::ease,
        use_choreography, use_live_behaviour, use_morph, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const TYPING_PERIOD_MS: f64 = 1200.0;
const TYPING_DELAY_STEP_MS: f64 = 140.0;
const TYPING_REST_OPACITY: f64 = 0.65;

/// Sender alignment of a [`BubbleRow`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BubbleRowVariant {
    /// Incoming message row aligned to the inline start.
    #[default]
    Default,
    /// Outgoing message row reversed to the inline end.
    Me,
}

impl BubbleRowVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-chat__row",
            Self::Me => "v-chat__row -me",
        }
    }
}

/// Visual presentation of a [`BubbleContent`] surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BubbleContentVariant {
    /// Incoming message bubble surface.
    #[default]
    Default,
    /// Outgoing accented message bubble surface.
    Me,
    /// Bubble with a speech tail cutout matching `--bubble-surface`.
    Tail,
}

impl BubbleContentVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-bubble",
            Self::Me => "v-bubble -me",
            Self::Tail => "v-bubble -tail",
        }
    }
}

/// Animated dot transform and opacity at `elapsed_ms` for dot `index` (`0..3`).
pub(crate) fn typing_dot_sample(elapsed_ms: f64, index: u32) -> (f64, f64, f64) {
    let delay = f64::from(index) * TYPING_DELAY_STEP_MS;
    if !elapsed_ms.is_finite() || elapsed_ms < delay {
        return (0.0, 1.0, TYPING_REST_OPACITY);
    }
    let raw_phase = ((elapsed_ms - delay) % TYPING_PERIOD_MS) / TYPING_PERIOD_MS;
    // Transform keyframes ease per segment while opacity eases across the full cycle,
    // matching Motion's hybrid JS transform and WAAPI opacity animation paths.
    let (y, scale) = if raw_phase < 0.5 {
        let u = bezier(ease::IN_OUT, raw_phase * 2.0);
        (-3.0 * u, 1.0 + 0.14 * u)
    } else {
        let u = bezier(ease::IN_OUT, (raw_phase - 0.5) * 2.0);
        (-3.0 * (1.0 - u), 1.14 - 0.14 * u)
    };
    let opacity_phase = bezier(ease::IN_OUT, raw_phase);
    let opacity = if opacity_phase < 0.5 {
        0.45 + 0.55 * (opacity_phase * 2.0)
    } else {
        1.0 - 0.55 * ((opacity_phase - 0.5) * 2.0)
    };
    (y, scale, opacity)
}

type CachedTypingDots = Rc<RefCell<Vec<(HtmlElement, dom::CachedStyle)>>>;

fn collect_typing_dots(root: &HtmlElement) -> CachedTypingDots {
    let mut cached = Vec::with_capacity(3);
    if let Ok(dots) = root.query_selector_all(".v-bubble__typing-dot") {
        for index in 0..dots.length() {
            if let Some(dot) = dots
                .item(index)
                .and_then(|node| node.dyn_into::<HtmlElement>().ok())
            {
                cached.push((dot, dom::CachedStyle::new()));
            }
        }
    }
    Rc::new(RefCell::new(cached))
}

fn paint_cached_typing(dots: &CachedTypingDots, elapsed_ms: f64) {
    let Ok(mut list) = dots.try_borrow_mut() else {
        return;
    };
    for (index, (dot, cache)) in list.iter_mut().enumerate() {
        let (y, scale, opacity) = typing_dot_sample(elapsed_ms, index as u32);
        cache.set_el(dot, "opacity", &format!("{opacity}"));
        let transform = if y == 0.0 && scale == 1.0 {
            "none".to_owned()
        } else {
            format!("translateY({y}px) scale({scale})")
        };
        cache.set_el(dot, "transform", &transform);
    }
}

fn reset_cached_typing(dots: &CachedTypingDots) {
    let Ok(mut list) = dots.try_borrow_mut() else {
        return;
    };
    for (dot, cache) in list.iter_mut() {
        cache.set_el(dot, "opacity", "0.65");
        cache.set_el(dot, "transform", "none");
    }
}

/// Container surface framing a conversation thread of [`BubbleRow`] entries.
#[component]
pub fn Bubble(
    /// Render as another element, such as `section` or `ol`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-chat",
        "data-slot": "bubble",
        "data-part": "root",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Horizontal row aligning an optional avatar alongside one or more [`BubbleContent`] nodes.
#[component]
pub fn BubbleRow(
    #[props(default)] variant: BubbleRowVariant,
    /// Render as another element, such as `li` or `article`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: variant.class(),
        "data-slot": "bubble-item",
        "data-part": "item",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Message surface with morphing pill outline support.
#[component]
pub fn BubbleContent(
    #[props(default)] variant: BubbleContentVariant,
    /// Render as another element, such as `p` or `article`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Pills);
    let base = attributes!(div {
        class: variant.class(),
        "data-slot": "bubble-content",
        "data-part": "content",
        onmounted: move |event: MountedEvent| {
            morph.call(event);
        },
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Vertical spacing divider between conversational turns inside a [`Bubble`].
#[component]
pub fn BubbleGap(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    #[props(default)] children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-chat__gap",
        "data-slot": "bubble-gap",
        "data-part": "gap",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Tabular-numeral timestamp caption aligned under a [`BubbleRow`].
#[component]
pub fn BubbleTime(
    /// Render as another element, such as `time` or `span`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-chat__time",
        "data-slot": "bubble-time",
        "data-part": "time",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Caller-owned reaction action built on [`Button`]. Supply its accessible name and count.
#[component]
pub fn BubbleReaction(
    /// Accessible name describing the reaction action and current state.
    #[props(into)]
    aria_label: String,
    #[props(default = ButtonVariant::Secondary)] variant: ButtonVariant,
    #[props(default = ButtonSize::Sm)] size: ButtonSize,
    shape: Option<ButtonShape>,
    /// Corners, when they should differ from the shape's.
    radius: Option<ControlRadius>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows an indicator and ignores clicks. The button stays focusable and readable.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    #[props(default)] disabled: ReadSignal<bool>,
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Does not run while the button is disabled or loading.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(button {
        class: "v-bubble__reaction",
        "data-slot": "bubble-reaction",
        aria_label,
    });
    rsx! {
        Button {
            variant,
            size,
            shape,
            radius,
            full_width,
            loading,
            loading_indicator,
            disabled,
            r#type,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Labelled typing status indicator. Becomes still offscreen, with reduced motion, or when quiet.
#[component]
pub fn BubbleTyping(
    /// Accessible status label announced by assistive technologies.
    #[props(default = "Typing".to_owned(), into)]
    label: String,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage) = use_motion_visibility();
    let timing = use_choreography();
    let active = use_memo(move || stage().enabled && stage().in_view && !timing().quiet);
    let dots_cache = use_hook(|| CopyValue::new(None::<CachedTypingDots>));
    let animate = use_live_behaviour(move |root| {
        if !BROWSER || !active() {
            return None;
        }
        let mut cache = dots_cache;
        let prev = cache.peek().clone();
        let cached = match prev {
            Some(list)
                if !list.borrow().is_empty()
                    && list.borrow().iter().all(|(el, _)| el.is_connected()) =>
            {
                list
            }
            _ => {
                let found = collect_typing_dots(root);
                let _ = cache
                    .try_write()
                    .map(|mut slot| *slot = Some(found.clone()));
                found
            }
        };
        let tick_dots = Rc::clone(&cached);
        let ticker = frame::repeat_decorative(move |ms| paint_cached_typing(&tick_dots, ms));
        struct TypingGuard {
            _ticker: frame::Ticker,
            dots: CachedTypingDots,
        }
        impl Drop for TypingGuard {
            fn drop(&mut self) {
                reset_cached_typing(&self.dots);
            }
        }
        Some(TypingGuard {
            _ticker: ticker,
            dots: cached,
        })
    });
    let base = attributes!(span {
        class: "v-bubble__typing",
        "data-slot": "bubble-typing",
        role: "status",
        aria_label: label,
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            animate.call(event);
        },
    });
    rsx! {
        span { ..merge(vec![base, attributes]),
            for _ in 0..3 {
                span {
                    class: "v-bubble__typing-dot",
                    "aria-hidden": "true",
                    style: "opacity:0.65;transform:none",
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_dots_rest_before_stagger_delay_and_peak_at_half_period() {
        assert_eq!(typing_dot_sample(0.0, 1), (0.0, 1.0, 0.65));
        assert_eq!(typing_dot_sample(139.0, 1), (0.0, 1.0, 0.65));
        assert_eq!(typing_dot_sample(f64::NAN, 0), (0.0, 1.0, 0.65));

        let (y0, s0, o0) = typing_dot_sample(0.0, 0);
        assert!((y0 - 0.0).abs() < 1e-6);
        assert!((s0 - 1.0).abs() < 1e-6);
        assert!((o0 - 0.45).abs() < 1e-6);

        let (ym, sm, om) = typing_dot_sample(600.0, 0);
        assert!((ym - -3.0).abs() < 1e-6);
        assert!((sm - 1.14).abs() < 1e-6);
        assert!((om - 1.0).abs() < 1e-6);

        let (yd, sd, od) = typing_dot_sample(140.0 + 600.0, 1);
        assert!((yd - -3.0).abs() < 1e-6);
        assert!((sd - 1.14).abs() < 1e-6);
        assert!((od - 1.0).abs() < 1e-6);

        let (yr, sr, or) = typing_dot_sample(1200.0, 0);
        assert!((yr - 0.0).abs() < 1e-6);
        assert!((sr - 1.0).abs() < 1e-6);
        assert!((or - 0.45).abs() < 1e-6);

        // Transform eases per segment; opacity eases across the full cycle.
        let (y_quarter, s_quarter, o_quarter) = typing_dot_sample(300.0, 0);
        assert!((y_quarter - -1.5).abs() < 1e-6);
        assert!((s_quarter - 1.07).abs() < 1e-6);
        let expected_u = bezier(ease::IN_OUT, 0.25) * 2.0;
        assert!((o_quarter - (0.45 + 0.55 * expected_u)).abs() < 1e-6);
    }
}
