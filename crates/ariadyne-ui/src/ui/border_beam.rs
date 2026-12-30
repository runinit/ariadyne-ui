//! A one-shot border accent for a panel whose content stays mounted.

use crate::{
    attributes::merge,
    motion::{Mount, use_motion_visibility},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

// Consume suppressed requests too, so opening a hidden panel never replays stale work.
pub(super) fn use_trace_replay(
    replay_key: ReadSignal<u64>,
) -> (Mount, Option<u64>, Callback<AnimationEvent>) {
    let (watch, stage) = use_motion_visibility();
    let mut previous = use_hook(|| CopyValue::new(*replay_key.peek()));
    let mut playing = use_signal(|| None);
    use_effect(move || {
        let key = replay_key();
        let stage = stage();
        let play = key != 0 && key != *previous.read() && stage.enabled && stage.in_view;
        previous.set(key);
        let next = play.then_some(key);
        if *playing.peek() != next {
            playing.set(next);
        }
    });
    let finish = use_callback(move |_: AnimationEvent| playing.set(None));
    (watch, playing(), finish)
}

/// Sends a short accent around a panel without changing its size or capturing input.
///
/// Pair with meaningful status text. The trace is decorative, starts at rest and
/// respects reduced motion. Match the panel's corners with the `--beam-radius` CSS token.
#[component]
pub fn BorderBeam(
    /// Change to a positive number while visible to request a single lap.
    replay_key: ReadSignal<u64>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (watch, replay, finish) = use_trace_replay(replay_key);
    let base = attributes!(div {
        class: "v-border-beam",
        "data-slot": "border-beam",
        "data-replay": replay.map(|key| key.to_string()),
        onmounted: watch,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
            for key in replay {
                svg {
                    key: "{key}",
                    "data-part": "beam",
                    "aria-hidden": "true",
                    "focusable": "false",
                    rect {
                        width: "100%", height: "100%", "pathLength": "100",
                        stroke_dasharray: "14 86",
                    }
                    rect {
                        width: "100%", height: "100%", "pathLength": "100",
                        stroke_dasharray: "4 96",
                        onanimationend: finish,
                    }
                }
            }
        }
    }
}
