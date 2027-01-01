//! Decorative inline writing cue. Like the other text effects, `replay_key` is a
//! numeric generation (`u64`) in place of a string or number.

use super::reference_text::bounded;
use crate::{
    attributes::merge,
    motion::{
        Mount, Stage,
        animation::Transition,
        browser::{
            dom::{ElementExt, StyleExt},
            lane::LiveLane,
        },
        use_choreography, use_live_behaviour, use_motion_visibility,
    },
};
use ariadyne_primitives::__internal::use_local_quiet;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use web_sys::HtmlElement;

fn use_guidance_motion() -> (Mount, ReadSignal<Stage>, Memo<bool>) {
    let timing = use_choreography();
    let (visibility, stage) = use_motion_visibility();
    let (local, quiet) = use_local_quiet();
    let mount = use_callback(move |event: MountedEvent| {
        visibility.call(event.clone());
        local.call(event);
    });
    (mount, stage, use_memo(move || timing().quiet || quiet()))
}

#[derive(Clone, Copy, PartialEq)]
struct Request {
    active: bool,
    count: f64,
    cycle: f64,
    replay: u64,
    overridden: bool,
}

impl Request {
    fn seconds(self) -> f64 {
        (self.count * self.cycle).min(6000.0) / 1000.0
    }
}

fn blink(progress: f64) -> &'static str {
    if (progress * 2.0).floor() % 2.0 == 0.0 {
        "1"
    } else {
        "0"
    }
}

fn rest(el: &HtmlElement) {
    el.style_to("--writing-caret-opacity", "1");
    el.attr("data-animating", "false");
}

/// A short blink after display text. Editable controls keep their native caret.
#[component]
pub fn WritingCaret(
    /// Start a sequence when activated.
    #[props(default)]
    active: ReadSignal<bool>,
    /// Up to six whole cycles. Zero leaves the mark still.
    #[props(default = 3.0)]
    blink_count: ReadSignal<f64>,
    /// Milliseconds per cycle, with a six-second limit on the sequence.
    #[props(default = 880.0)]
    duration: ReadSignal<f64>,
    /// Increment to replay while active.
    #[props(default)]
    replay_key: ReadSignal<u64>,
    /// Fix the opacity instead of blinking, overriding inline opacity.
    opacity: Option<f64>,
    /// Inline CSS. An opacity declaration also suppresses blinking.
    style: Option<String>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage, quiet) = use_guidance_motion();
    let mut css = style.unwrap_or_default();
    let overridden = opacity.is_some()
        || css.split(';').any(|declaration| {
            declaration
                .split_once(':')
                .is_some_and(|(name, _)| name.trim().eq_ignore_ascii_case("opacity"))
        });
    if let Some(value) = opacity {
        css.push_str(&format!(";opacity:{}", bounded(value, 0.0, 1.0, 1.0)));
    } else if !overridden {
        css.push_str(
            ";opacity:var(--writing-caret-resolved-opacity, var(--writing-caret-opacity, 1))",
        );
    }
    css.push_str(";pointer-events:none");

    let request = use_memo(use_reactive(&overridden, move |overridden| Request {
        active: active(),
        count: bounded(blink_count(), 0.0, 6.0, 3.0).floor(),
        cycle: bounded(duration(), 0.0, 2000.0, 880.0),
        replay: replay_key(),
        overridden,
    }));
    let consumed = use_hook(|| CopyValue::new(None));
    let mount = use_live_behaviour(move |el| {
        let cue = request();
        let mut consumed = consumed;
        let visibility = stage();
        rest(el);
        if quiet() || !visibility.enabled || !cue.active || cue.overridden || cue.seconds() == 0.0 {
            consumed.set(Some(cue));
            return None;
        }
        // Wait for first intersection, but never replay an interrupted request.
        if !visibility.in_view || *consumed.read() == Some(cue) {
            return None;
        }
        consumed.set(Some(cue));
        el.attr("data-animating", "true");
        let target = el.clone();
        let lane = LiveLane::new(0.0, move |progress| {
            target.style_to("--writing-caret-opacity", blink(progress));
        });
        let target = el.clone();
        lane.to(
            cue.count,
            Transition::tween(cue.seconds(), [0.0, 0.0, 1.0, 1.0]),
            move || rest(&target),
        );
        Some(lane)
    });
    let base = attributes!(span {
        class: "v-writing-caret",
        "aria-hidden": "true",
        "data-slot": "writing-caret",
        "data-quiet": quiet().then_some("true"),
        style: css,
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            mount.call(event);
        },
    });
    rsx! { span { ..merge(vec![base, attributes]) } }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blink_switches_at_half_cycles_and_finishes_visible() {
        assert_eq!(
            [0.0, 0.499, 0.5, 0.999, 1.0, 5.5, 6.0].map(blink),
            ["1", "1", "0", "0", "1", "0", "1"]
        );
    }

    #[test]
    fn sequence_is_limited_to_six_seconds() {
        let cue = Request {
            active: true,
            count: 3.0,
            cycle: 880.0,
            replay: 0,
            overridden: false,
        };
        assert_eq!(cue.seconds(), 2.64);
        assert_eq!(
            Request {
                count: 6.0,
                cycle: 2000.0,
                ..cue
            }
            .seconds(),
            6.0
        );
    }
}
