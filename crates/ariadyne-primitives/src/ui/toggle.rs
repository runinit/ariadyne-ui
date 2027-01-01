//! Two-state button for a lasting action such as a toolbar tool, bookmark or preference.
//!
//! Exports [`Toggle`], [`ToggleWell`], [`ToggleVariant`] and [`ToggleAppearance`].
//!
//! Per D5, this module uses `Controlled` rather than wrapping
//! `dioxus_primitives::toggle::Toggle`, which emits `data-disabled="false"` when enabled, omits
//! button-specific attribute extension, forces callback props instead of optional event handlers,
//! and does not guard `onclick` against disabled state.

use super::ControlRadius;
use crate::{
    attributes::merge,
    motion::{MorphCategory, use_flow_press, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Visual treatment of a [`Toggle`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToggleVariant {
    /// Resting canvas surface that fills with ink when pressed.
    #[default]
    Default,
    /// Legacy pressed-style modifier (`-pressed`).
    Pressed,
    /// Pink accent fill when pressed.
    Pink,
    /// Circular icon toggle.
    Circle,
}

impl ToggleVariant {
    /// Returns the class list for this variant.
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "v-toggle",
            Self::Pressed => "v-toggle -pressed",
            Self::Pink => "v-toggle -pink",
            Self::Circle => "v-toggle -circle",
        }
    }
}

/// Structural layout of a [`Toggle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToggleAppearance {
    /// Inline toolbar action with horizontal padding and optional divider.
    Tool,
    /// Vertical paper bookmark tile.
    Bookmark,
    /// Full-width descriptive preference row.
    Preference,
}

impl ToggleAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Tool => "tool",
            Self::Bookmark => "bookmark",
            Self::Preference => "preference",
        }
    }
}

/// A button that toggles between pressed (`on`) and unpressed (`off`) states.
#[component]
pub fn Toggle(
    /// Controlled pressed state.
    #[props(default, into)]
    pressed: crate::Controlled<bool>,
    /// Initial pressed state when uncontrolled.
    #[props(default)]
    default_pressed: bool,
    /// Called with the next state when the user activates the toggle.
    #[props(default)]
    on_pressed_change: Callback<bool>,
    /// Disables activation and applies the disabled surface.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Visual treatment variant.
    #[props(default)]
    variant: ToggleVariant,
    /// Optional structural composition (`tool`, `bookmark`, or `preference`).
    appearance: Option<ToggleAppearance>,
    /// Corner radius override. Without one, the toggle inherits the nearest owner's.
    radius: Option<ControlRadius>,
    /// Called when the button mounts, after internal motion setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Called when an enabled toggle is clicked, before toggling state.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Buttons);
    let press = use_flow_press();
    let (current, set_pressed) =
        crate::controlled::use_controlled_state(pressed, default_pressed, on_pressed_change);
    let is_pressed = current();
    let is_disabled = disabled();

    let mut base = attributes!(button {
        class: variant.class(),
        r#type: "button",
        disabled: is_disabled,
        aria_pressed: if is_pressed { "true" } else { "false" },
        "data-slot": "toggle",
        "data-part": "root",
        "data-toggle": "",
        "data-state": if is_pressed { "on" } else { "off" },
        "data-disabled": is_disabled.then_some("true"),
        "data-appearance": appearance.map(ToggleAppearance::as_str),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
        onclick: move |event: MouseEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onclick { handler.call(event.clone()); }
            if !super::event_helpers::is_mouse_default_prevented(&event) {
                let next = !*current.peek();
                set_pressed.call(next);
            }
        },
    });
    if let Some(radius) = radius {
        base.push(radius.style());
    }

    rsx! {
        button { ..merge(vec![base, attributes]), {children} }
    }
}

/// Rounded track that groups related [`Toggle`] buttons.
#[component]
pub fn ToggleWell(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-togglewell",
        "data-slot": "toggle-well",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}
