//! Float a wrapper or use `r#as` with a [Slot] for the native child (`asChild`).
//! The mounted event exposes the host in place of a React ref.

use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        browser::float_layer::{Layer, Options},
        use_choreography, use_live_behaviour, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

fn bounded(value: f64, low: f64, high: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        fallback
    }
}

/// Reveals content on entry, then follows native scrolling with optional idle drift.
#[component]
pub fn FloatLayer(
    /// Total scroll displacement in pixels. Negative values reverse the plane.
    #[props(default = 32.0)]
    depth: ReadSignal<f64>,
    /// Entrance delay in seconds, up to one second.
    #[props(default = 0.0)]
    delay: ReadSignal<f64>,
    /// Idle excursion in pixels. Zero keeps the layer scroll-only.
    #[props(default = 6.0)]
    drift: ReadSignal<f64>,
    /// Repeat the entrance after leaving the viewport.
    #[props(default = false)]
    replay: ReadSignal<bool>,
    /// Entrance duration in seconds (0.2–2).
    #[props(default = 0.95)]
    reveal_duration: ReadSignal<f64>,
    /// Initial vertical offset in pixels (0–80).
    #[props(default = 24.0)]
    reveal_distance: ReadSignal<f64>,
    /// Spread the slot onto a native element that does not own its own translate.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let timing = use_choreography();
    let (watch, stage) = use_motion_visibility();
    let active = use_memo(move || !timing().quiet && stage().enabled && stage().in_view);
    let distance = use_memo(move || bounded(depth(), -180.0, 180.0, 32.0));
    let layer = use_hook(Layer::default);
    let mount = use_live_behaviour(move |el| {
        layer.start(
            el,
            Options {
                active: active(),
                quiet: timing().quiet,
                depth: distance(),
                drift: bounded(drift(), 0.0, 24.0, 6.0),
                delay: bounded(delay(), 0.0, 1.0, 0.0),
                replay: replay(),
                duration: bounded(reveal_duration(), 0.2, 2.0, 0.95),
                offset: bounded(reveal_distance(), 0.0, 80.0, 24.0),
            },
        )
    });
    let mut base = attributes!(div {
        class: "v-float-layer",
        "data-slot": r#as.is_none().then_some("float-layer"),
        "data-float-layer": "",
        "data-float-depth": distance().to_string(),
        "data-quiet": timing().quiet.to_string(),
        "data-active": active().to_string(),
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            mount.call(event);
        },
    });
    base.extend([
        style("--float-x", "0px"),
        style("--float-y", "0px"),
        style("--float-reveal", "1"),
    ]);
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { div { ..attributes, {children} } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_numbers_fall_back_before_clamping() {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(bounded(invalid, 0.2, 2.0, 0.95), 0.95);
        }
        assert_eq!(bounded(-1.0, 0.2, 2.0, 0.95), 0.2);
        assert_eq!(bounded(3.0, 0.2, 2.0, 0.95), 2.0);
    }
}
