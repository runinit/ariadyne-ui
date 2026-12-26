//! Outline placeholders for unavailable content, with quiet-safe paint effects and async crossfade.

use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        MorphCategory,
        animation::{Ease, Transition, bezier},
        browser::{dom::StyleExt, lane::LiveLane},
        choreography::{self, ease::IN_OUT},
        geometry::js_round,
        use_choreography, use_loop, use_morph, use_motion_visibility,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, HtmlElement};

const SHIMMER_DURATION_S: f64 = 2.4;
const SHIMMER_EASE: Ease = [0.4, 0.0, 0.2, 1.0];
const PULSE_DURATION_S: f64 = 1.8;
const INK_DURATION_S: f64 = 3.2;
const STILL_OPACITY: f64 = 0.18;
const MIN_OPACITY: f64 = 0.12;
const PEAK_OPACITY: f64 = 0.5;

/// Visual outline shape of a [`Skeleton`] placeholder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonVariant {
    /// Standard pill-rounded placeholder.
    #[default]
    Default,
    /// Pill-rounded placeholder (`-pill`).
    Pill,
    /// Card-rounded placeholder (`-card`).
    Card,
    /// Circular placeholder (`-disk`).
    Disk,
    /// Single 12px line placeholder (`-line`).
    Line,
    /// Placeholder styled as a group block (`-skel-group`).
    SkelGroup,
}

impl SkeletonVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Pill => "-pill",
            Self::Card => "-card",
            Self::Disk => "-disk",
            Self::Line => "-line",
            Self::SkelGroup => "-skel-group",
        }
    }
}

/// Paint effect rendered on a [`Skeleton`] placeholder's sheen layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkeletonEffect {
    /// Sweeping highlight band across the placeholder fill.
    #[default]
    Shimmer,
    /// Gentle breathing opacity across the placeholder fill.
    Pulse,
    /// Hatched outline stroke with breathing opacity.
    Ink,
}

impl SkeletonEffect {
    fn as_str(self) -> &'static str {
        match self {
            Self::Shimmer => "shimmer",
            Self::Pulse => "pulse",
            Self::Ink => "ink",
        }
    }
}

/// Progress within a repeating cycle in `[0.0, 1.0)`.
fn cycle(elapsed_ms: f64, seconds: f64) -> f64 {
    (elapsed_ms.max(0.0) / 1000.0 / seconds).fract()
}

/// Horizontal sweep offset percentage for the shimmer sheen.
fn shimmer_x(elapsed_ms: f64) -> f64 {
    let eased = bezier(SHIMMER_EASE, cycle(elapsed_ms, SHIMMER_DURATION_S));
    -100.0 + 200.0 * eased
}

/// Opacity for the breathing pulse and hatched ink effects.
fn breath_opacity(elapsed_ms: f64, effect: SkeletonEffect) -> f64 {
    let seconds = if effect == SkeletonEffect::Ink {
        INK_DURATION_S
    } else {
        PULSE_DURATION_S
    };
    let eased = bezier(IN_OUT, cycle(elapsed_ms, seconds));
    PEAK_OPACITY - (PEAK_OPACITY - MIN_OPACITY) * (2.0 * eased - 1.0).abs()
}

fn has_class(attributes: &[Attribute], needle: &str) -> bool {
    attributes.iter().any(|attr| {
        attr.name == "class"
            && matches!(
                &attr.value,
                AttributeValue::Text(text) if text.split_whitespace().any(|name| name == needle)
            )
    })
}

fn paint_sheen_el(sheen: &HtmlElement, elapsed: Option<f64>, effect: SkeletonEffect) {
    match elapsed {
        Some(t) if effect == SkeletonEffect::Shimmer => {
            // Motion passes transform values through `sanitize` (5 decimal places).
            let x = js_round(shimmer_x(t) * 1e5) / 1e5;
            sheen.style_to("transform", &format!("translateX({x}%)"));
            sheen.style_to("opacity", "1");
        }
        Some(t) => {
            sheen.style_to("transform", "none");
            sheen.style_to("opacity", &breath_opacity(t, effect).to_string());
        }
        None => {
            sheen.style_to("transform", "none");
            sheen.style_to("opacity", &STILL_OPACITY.to_string());
        }
    }
}

/// Placeholder shape whose sheen sweeps, breathes, or hatches while motion is active.
#[component]
pub fn Skeleton(
    #[props(default)] variant: SkeletonVariant,
    #[props(default)] effect: SkeletonEffect,
    /// Keeps the placeholder sheen still.
    #[props(default)]
    paused: ReadSignal<bool>,
    /// Render as another element than a `div`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let class_paused = has_class(&attributes, "-paused");
    let mut paused_by_class = use_signal(|| class_paused);
    use_effect(use_reactive(&class_paused, move |next| {
        if *paused_by_class.peek() != next {
            paused_by_class.set(next);
        }
    }));

    let mut current_effect = use_hook(|| CopyValue::new(effect));
    current_effect.set(effect);
    let sheen_el = use_hook(|| CopyValue::new(None::<HtmlElement>));

    let morph = use_morph(MorphCategory::Skeleton);
    let (watch, stage) = use_motion_visibility();
    let active =
        use_memo(move || stage().enabled && stage().in_view && !paused() && !paused_by_class());
    let animate = use_loop(active.into(), move |root, elapsed| {
        let mut sheen_slot = sheen_el;
        let cached = sheen_slot.peek().clone();
        let sheen = match cached {
            Some(el) if el.is_connected() => Some(el),
            _ => {
                let found = root
                    .query_selector(".v-skel__sheen")
                    .ok()
                    .flatten()
                    .and_then(|el| el.dyn_into::<HtmlElement>().ok());
                let _ = sheen_slot.try_write().map(|mut slot| *slot = found.clone());
                found
            }
        };
        if let Some(el) = sheen {
            paint_sheen_el(&el, elapsed, *current_effect.peek());
        }
    });

    let class = match variant.class() {
        "" => "v-skel".to_string(),
        modifier => format!("v-skel {modifier}"),
    };
    let is_active = active();
    let base = attributes!(div {
        class,
        "data-slot": "skeleton-item",
        "data-part": "item",
        "data-effect": effect.as_str(),
        "data-paused": paused().then_some("true"),
        "data-motion": (!is_active).then_some("off"),
        "data-morph": (effect == SkeletonEffect::Ink).then_some("stroke"),
        "data-animated": is_active.then_some("true"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            watch.call(event.clone());
            animate.call(event);
        },
    });
    let merged = merge(vec![base, attributes]);
    let content = rsx! {
        {children}
        span {
            class: "v-skel__sheen",
            "aria-hidden": "true",
            style: "opacity: 0.18; transform: none;",
        }
    };
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! { div { ..merged, {content} } },
    }
}

/// Vertical stack grouping related [`Skeleton`] placeholders.
#[component]
pub fn SkeletonGroup(
    /// Render as another element than a `div`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(div {
        class: "v-skel-group",
        "data-slot": "skeleton",
        "data-part": "root",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: rsx! { {children} },
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Region holding asynchronous content, optionally crossfading with a placeholder when `loading` is set.
#[component]
pub fn AsyncContent(
    /// Caller-owned loading state. Omit to render the static composition wrapper.
    loading: ReadSignal<Option<bool>>,
    /// Custom placeholder shown while loading. Defaults to three skeleton lines.
    fallback: Option<Element>,
    /// Render as another element than a `div`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    if loading().is_some() {
        return rsx! {
            LoadingContent {
                loading,
                fallback,
                r#as,
                attributes,
                children,
            }
        };
    }
    let base = attributes!(div {
        class: "v-async",
        "data-slot": "skeleton-async",
        "data-part": "async",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: rsx! { {children} },
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

#[component]
fn LoadingContent(
    loading: ReadSignal<Option<bool>>,
    fallback: Option<Element>,
    r#as: Option<AsChild>,
    attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let is_loading = use_memo(move || loading().unwrap_or(false));
    let (watch, stage) = use_motion_visibility();
    let timing = use_choreography();
    let still = use_memo(move || timing().quiet || !stage().enabled || !stage().in_view);

    let mut fallback_mounted = use_signal(|| *is_loading.peek());
    let mut initial_loading = use_hook(|| CopyValue::new(*is_loading.peek()));
    let mut content_lane = use_hook(|| CopyValue::new(None::<LiveLane>));
    let mut fallback_lane = use_hook(|| CopyValue::new(None::<LiveLane>));
    let mut content_target = use_hook(|| CopyValue::new(None::<f64>));
    let mut fallback_target = use_hook(|| CopyValue::new(None::<f64>));
    let mut content_ready = use_signal(|| false);
    let mut fallback_ready = use_signal(|| false);
    let content_initial_style = use_hook(|| {
        if *is_loading.peek() {
            "opacity: 0;"
        } else {
            "opacity: 1;"
        }
    });

    use_effect(move || {
        if is_loading() && !*fallback_mounted.peek() {
            initial_loading.set(false);
            fallback_mounted.set(true);
        }
    });

    let on_content_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el) = el {
            let start = if *is_loading.peek() { 0.0 } else { 1.0 };
            let target_el = el.clone();
            content_lane.set(Some(LiveLane::new(start, move |value| {
                target_el.style_to("opacity", &value.to_string());
            })));
            content_target.set(Some(start));
            content_ready.set(true);
        }
    });

    let on_fallback_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el) = el {
            let start = if *initial_loading.peek() { 1.0 } else { 0.0 };
            let target_el = el.clone();
            fallback_lane.set(Some(LiveLane::new(start, move |value| {
                target_el.style_to("opacity", &value.to_string());
            })));
            fallback_target.set(Some(start));
            fallback_ready.set(true);
        }
    });

    let finish_exit = use_callback(move |()| {
        if !*is_loading.peek() {
            fallback_mounted.set(false);
        }
    });

    use_effect(move || {
        let now_loading = is_loading();
        let is_still = still();
        let _ = content_ready();
        let _ = fallback_ready();
        let mounted = fallback_mounted();
        let transition = if is_still {
            Transition::INSTANT
        } else {
            Transition::tween(choreography::duration::ENTER, choreography::ease::ENTER).native()
        };

        if let Some(lane) = content_lane.peek().as_ref() {
            let target = if now_loading { 0.0 } else { 1.0 };
            if *content_target.peek() != Some(target) || (is_still && lane.get() != target) {
                content_target.set(Some(target));
                lane.to(target, transition, || {});
            }
        }

        if !mounted {
            fallback_lane.set(None);
            fallback_target.set(None);
            if *fallback_ready.peek() {
                fallback_ready.set(false);
            }
            return;
        }

        if let Some(lane) = fallback_lane.peek().as_ref() {
            let target = if now_loading { 1.0 } else { 0.0 };
            if *fallback_target.peek() != Some(target) || (is_still && lane.get() != target) {
                initial_loading.set(false);
                fallback_target.set(Some(target));
                if now_loading {
                    lane.to(target, transition, || {});
                } else {
                    lane.to(target, transition, move || finish_exit.call(()));
                }
            }
        } else if !now_loading && is_still {
            fallback_mounted.set(false);
        }
    });

    let now_loading = is_loading();
    let base = attributes!(div {
        class: "v-async v-async--controlled",
        "data-slot": "skeleton-async",
        "data-part": "async",
        "data-loading": if now_loading { "true" } else { "false" },
        "aria-busy": if now_loading { "true" } else { "false" },
        onmounted: watch,
    });
    let merged = merge(vec![base, attributes]);
    let fallback_initial_style = if *initial_loading.peek() {
        "opacity: 1;"
    } else {
        "opacity: 0;"
    };
    let inner = rsx! {
        div {
            class: "v-async__content",
            "data-slot": "skeleton-async-content",
            inert: now_loading.then_some(true),
            "aria-hidden": now_loading.then_some("true"),
            style: content_initial_style,
            onmounted: on_content_mount,
            {children}
        }
        if fallback_mounted() {
            div {
                class: "v-async__fallback",
                "data-slot": "skeleton-async-fallback",
                "aria-hidden": "true",
                inert: true,
                style: fallback_initial_style,
                onmounted: on_fallback_mount,
                if let Some(node) = fallback {
                    {node}
                } else {
                    SkeletonGroup {
                        Skeleton { variant: SkeletonVariant::Line, style: "width: 92%;" }
                        Skeleton { variant: SkeletonVariant::Line, style: "width: 72%;" }
                        Skeleton { variant: SkeletonVariant::Line, style: "width: 54%;" }
                    }
                }
            }
        }
    };
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: inner,
        }),
        None => rsx! { div { ..merged, {inner} } },
    }
}

/// Horizontal row aligning an indicator with status copy inside [`AsyncContent`].
#[component]
pub fn AsyncRow(
    /// Render as another element than a `div`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(div {
        class: "v-async__row",
        "data-slot": "skeleton-async-row",
        "data-part": "async-row",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: rsx! { {children} },
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Subdued inline text paired with asynchronous or placeholder content.
#[component]
pub fn Quiet(
    /// Render as another element than a `span`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(span {
        class: "v-quiet",
        "data-slot": "skeleton-quiet",
        "data-part": "quiet",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: rsx! { {children} },
        }),
        None => rsx! { span { ..merged, {children} } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shimmer_sweeps_from_minus_100_to_plus_100_and_wraps() {
        assert!((shimmer_x(0.0) - -100.0).abs() < 1e-9);
        assert!((shimmer_x(2400.0) - -100.0).abs() < 1e-9);
        let mid = shimmer_x(1200.0);
        assert!(
            mid > 0.0 && mid < 100.0,
            "expected eased midpoint, got {mid}"
        );
    }

    #[test]
    fn pulse_and_ink_breathe_between_0_12_and_0_5() {
        assert!((breath_opacity(0.0, SkeletonEffect::Pulse) - 0.12).abs() < 1e-9);
        assert!((breath_opacity(900.0, SkeletonEffect::Pulse) - 0.5).abs() < 1e-9);
        assert!((breath_opacity(1800.0, SkeletonEffect::Pulse) - 0.12).abs() < 1e-9);

        assert!((breath_opacity(0.0, SkeletonEffect::Ink) - 0.12).abs() < 1e-9);
        assert!((breath_opacity(1600.0, SkeletonEffect::Ink) - 0.5).abs() < 1e-9);
        assert!((breath_opacity(3200.0, SkeletonEffect::Ink) - 0.12).abs() < 1e-9);
    }
}
