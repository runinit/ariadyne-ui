//! Animated caret-block phrase swapper ported from `upstream/registry/cojeev/ui/caret-swap.tsx`.
//!
//! `replay_key` accepts `u64` (matching [`crate::ui::reference_text::use_reference_clock`])
//! rather than upstream's `string | number` union. `duration` is `f64` milliseconds.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::attributes::attributes;
use dioxus::prelude::*;

use crate::attributes::merge;
use crate::ui::reference_text::{
    CaretPhase, ReferenceTextSize, bounded, caret_frame, use_reference_clock, use_reference_text,
};

fn replay_signature(replay_key: u64, from_text: &str, to_text: &str, cycle: f64) -> u64 {
    let mut hasher = DefaultHasher::new();
    replay_key.hash(&mut hasher);
    from_text.hash(&mut hasher);
    to_text.hash(&mut hasher);
    cycle.to_bits().hash(&mut hasher);
    hasher.finish()
}

/// A caret expands right-to-left, collapses, then types whole graphemes into the reserved footprint.
#[component]
pub fn CaretSwap(
    /// Initial phrase shown before the caret sweeps across and replaces it.
    #[props(into)]
    from_text: String,
    /// Replacement phrase revealed in whole graphemes and preserved for assistive technology.
    #[props(into)]
    to_text: String,
    /// Total animation duration in milliseconds, bounded to `1600.0..=12000.0`.
    #[props(default = 4200.0)]
    duration: f64,
    /// Pauses the animation and renders the complete replacement phrase.
    #[props(default)]
    paused: bool,
    /// Changing this value resets the clock and replays the swap from the beginning.
    #[props(default)]
    replay_key: u64,
    /// Display scale (`sm`, `default`, or `lg`).
    #[props(default)]
    size: ReferenceTextSize,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let handle = use_reference_text(paused);
    let mut progress = use_signal(|| 1.0_f64);
    let cycle = bounded(duration, 1600.0, 12000.0, 4200.0);

    let signature = replay_signature(replay_key, &from_text, &to_text, cycle);
    let key_sig = use_signal(|| signature);
    use_effect(use_reactive(&signature, move |sig| {
        ariadyne_foundation::hooks::set_if_changed(key_sig, sig);
    }));

    let on_progress = use_callback(move |p: f64| {
        if (*progress.peek() - p).abs() > f64::EPSILON {
            progress.set(p);
        }
    });

    use_reference_clock(
        handle.running.into(),
        key_sig.into(),
        move |time, _delta| {
            let p = bounded(time / cycle, 0.0, 1.0, 1.0);
            on_progress.call(p);
            p < 1.0
        },
    );

    let running = (handle.running)();
    let current_progress = progress();
    let is_running = running && current_progress < 1.0;
    let state = caret_frame(
        &from_text,
        &to_text,
        if running { current_progress } else { 1.0 },
    );

    let base = attributes!(div {
        class: "v-caret-swap",
        "data-slot": "caret-swap",
        "data-size": size.as_str(),
        "data-running": if is_running { "true" } else { "false" },
        "data-state": state.phase.as_str(),
        onmounted: handle.onmounted,
    });
    let merged = merge(vec![base, attributes]);

    let show_caret = matches!(state.phase, CaretPhase::Typing | CaretPhase::Complete);
    let block_style = match state.phase {
        CaretPhase::Collapsing => Some(format!("width:{}%;left:0;right:auto", state.cover * 100.0)),
        CaretPhase::Covering => Some(format!("width:{}%;left:auto;right:0", state.cover * 100.0)),
        _ => None,
    };

    rsx! {
        div { ..merged,
            span { class: "v-caret-swap__accessible", "{to_text}" }
            span { "aria-hidden": "true", class: "v-caret-swap__frame",
                span { class: "v-caret-swap__measure", "{from_text}" }
                span { class: "v-caret-swap__measure", "{to_text}" }
                span { class: "v-caret-swap__text",
                    "{state.text}"
                    if show_caret {
                        span { class: "v-caret-swap__caret" }
                    }
                }
                if let Some(style) = block_style {
                    span { class: "v-caret-swap__block", style: "{style}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_signature_changes_with_any_input() {
        let base = replay_signature(0, "Before", "After", 4200.0);
        assert_ne!(base, replay_signature(1, "Before", "After", 4200.0));
        assert_ne!(base, replay_signature(0, "Other", "After", 4200.0));
        assert_ne!(base, replay_signature(0, "Before", "Next", 4200.0));
        assert_ne!(base, replay_signature(0, "Before", "After", 2400.0));
    }

    #[test]
    fn caret_frame_covers_all_phases() {
        let hold = caret_frame("Before", "After", 0.0);
        assert_eq!(hold.phase, CaretPhase::Holding);
        assert_eq!(hold.text, "Before");
        assert_eq!(hold.cover, 0.0);

        let cover = caret_frame("Before", "After", 0.335);
        assert_eq!(cover.phase, CaretPhase::Covering);
        assert_eq!(cover.text, "Before");
        assert!((cover.cover - 0.5).abs() < 1e-6);

        let collapse = caret_frame("Before", "After", 0.485);
        assert_eq!(collapse.phase, CaretPhase::Collapsing);
        assert_eq!(collapse.text, "");
        assert!((collapse.cover - 0.5).abs() < 1e-6);

        let typing = caret_frame("Before", "After", 0.75);
        assert_eq!(typing.phase, CaretPhase::Typing);
        assert!("After".starts_with(&typing.text));

        let complete = caret_frame("Before", "After", 1.0);
        assert_eq!(complete.phase, CaretPhase::Complete);
        assert_eq!(complete.text, "After");
        assert_eq!(complete.cover, 0.0);
    }
}
