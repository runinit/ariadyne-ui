//! Cancellable press-and-hold confirmation button backed by [`use_press_hold`].
//!
//! Exports [`HoldButton`].

use super::{ButtonSize, ButtonType, ButtonVariant};
use crate::attributes::{attributes, merge, style};
use crate::hooks::{PressHoldState, use_press_hold};
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;

const fn hold_state_name(state: PressHoldState) -> &'static str {
    match state {
        PressHoldState::Idle => "idle",
        PressHoldState::Holding => "holding",
        PressHoldState::Completed => "completed",
        PressHoldState::Cancelled => "cancelled",
    }
}

fn format_progress_pct(progress: f64) -> String {
    let pct = if progress.is_finite() {
        (progress.clamp(0.0, 1.0) * 100.0).round()
    } else {
        0.0
    };
    format!("{pct:.0}%")
}

fn button_classes(variant: ButtonVariant, size: ButtonSize) -> String {
    [
        "v-btn",
        "v-hold-button",
        match variant {
            ButtonVariant::Default => "",
            ButtonVariant::Accent => "-accent",
            ButtonVariant::Secondary => "-secondary",
            ButtonVariant::Ghost => "-ghost",
            ButtonVariant::Outline => "-outline",
            ButtonVariant::Danger => "-danger",
        },
        match size {
            ButtonSize::Default => "",
            ButtonSize::Sm => "-sm",
            ButtonSize::Lg => "-lg",
        },
    ]
    .into_iter()
    .filter(|name| !name.is_empty())
    .collect::<Vec<_>>()
    .join(" ")
}

fn instant_classes(size: ButtonSize) -> &'static str {
    match size {
        ButtonSize::Default => "v-btn -outline v-hold-button__instant",
        ButtonSize::Sm => "v-btn -outline -sm v-hold-button__instant",
        ButtonSize::Lg => "v-btn -outline -lg v-hold-button__instant",
    }
}

/// Requires holding a pointer or Space/Enter key for `duration_ms` before firing `on_confirm`.
///
/// Provide `instant_label` to render an accompanying single-click/keyboard alternative for users
/// who cannot perform a sustained press gesture.
#[component]
pub fn HoldButton(
    /// Hold duration required before confirmation fires, in milliseconds.
    #[props(default = 900)]
    duration_ms: u32,
    /// Disables both the hold trigger and the optional instant confirm button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called once when the hold completes or when the instant confirm button is activated.
    #[props(default)]
    on_confirm: Callback<()>,
    /// When set, renders a non-timed accessible confirm button alongside the hold trigger.
    #[props(default, into)]
    instant_label: Option<String>,
    /// Visual emphasis matching [`super::Button`].
    #[props(default)]
    variant: ButtonVariant,
    /// Height and text size matching [`super::Button`].
    #[props(default)]
    size: ButtonSize,
    /// Native HTML `type` attribute of the hold trigger button.
    #[props(default)]
    r#type: ButtonType,
    /// Optional accessible name for the hold trigger button.
    #[props(default, into)]
    aria_label: Option<String>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let hold = use_press_hold(duration_ms, on_confirm);
    use_effect(move || {
        if disabled() {
            hold.cancel.call(());
        }
    });

    let is_disabled = disabled();
    let state = (hold.state)();
    let progress = format_progress_pct((hold.progress)());

    let mut base = attributes!(button {
        class: button_classes(variant, size),
        r#type: r#type.as_str(),
        disabled: is_disabled,
        aria_disabled: is_disabled.then_some("true"),
        aria_label,
        "data-slot": "hold-button",
        "data-hold-state": hold_state_name(state),
        "data-hold-duration": duration_ms.to_string(),
        "data-disabled": is_disabled.then_some("true"),
        onpointerdown: move |event: PointerEvent| {
            if *disabled.peek() {
                return;
            }
            if matches!(event.data().trigger_button(), None | Some(MouseButton::Primary)) {
                hold.start.call(());
            }
        },
        onpointerup: move |_| hold.cancel.call(()),
        onpointerleave: move |_| hold.cancel.call(()),
        onpointercancel: move |_| hold.cancel.call(()),
        onblur: move |_| hold.cancel.call(()),
        onkeydown: move |event: KeyboardEvent| {
            if *disabled.peek() || event.is_auto_repeating() {
                return;
            }
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                event.prevent_default();
                hold.start.call(());
            }
        },
        onkeyup: move |event: KeyboardEvent| {
            let key = event.key();
            if key == Key::Enter || matches!(&key, Key::Character(ch) if ch == " ") {
                hold.cancel.call(());
            }
        },
        onclick: move |event: MouseEvent| {
            if *disabled.peek() {
                event.prevent_default();
                event.stop_propagation();
            }
        },
    });
    base.push(style("--v-hold-progress", progress));

    let inner = rsx! {
        span {
            class: "v-hold-button__fill",
            "data-slot": "hold-button-fill",
            aria_hidden: "true",
        }
        span {
            class: "v-hold-button__label",
            "data-slot": "hold-button-label",
            {children}
        }
    };
    let merged = merge(vec![base, attributes]);

    match instant_label {
        Some(label) => rsx! {
            div { class: "v-hold-button-group", "data-slot": "hold-button-group",
                button { ..merged, {inner} }
                button {
                    r#type: "button",
                    class: instant_classes(size),
                    "data-slot": "hold-button-instant",
                    disabled: is_disabled,
                    aria_disabled: is_disabled.then_some("true"),
                    onclick: move |event: MouseEvent| {
                        if *disabled.peek() {
                            event.prevent_default();
                            event.stop_propagation();
                            return;
                        }
                        hold.reset.call(());
                        on_confirm.call(());
                    },
                    "{label}"
                }
            }
        },
        None => rsx! {
            button { ..merged, {inner} }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hold_states_and_clamped_progress_percentages() {
        assert_eq!(hold_state_name(PressHoldState::Idle), "idle");
        assert_eq!(hold_state_name(PressHoldState::Holding), "holding");
        assert_eq!(hold_state_name(PressHoldState::Completed), "completed");
        assert_eq!(hold_state_name(PressHoldState::Cancelled), "cancelled");

        assert_eq!(format_progress_pct(0.0), "0%");
        assert_eq!(format_progress_pct(0.456), "46%");
        assert_eq!(format_progress_pct(1.0), "100%");
        assert_eq!(format_progress_pct(2.5), "100%");
        assert_eq!(format_progress_pct(-0.4), "0%");
        assert_eq!(format_progress_pct(f64::NAN), "0%");
    }
}
