//! Single selection from a small palette of opaque colours.

use super::{ColorSwatch, Direction, RadioGroup, RadioGroupItem};
use crate::{Controlled, attributes::merge, theme::Rgb};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::collections::HashSet;

/// One named choice in a [`ColorSwatchPicker`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwatchOption {
    /// Visible and accessible option name.
    pub label: String,
    /// Display colour and selection identity.
    pub color: Rgb,
    /// Whether to skip this option during selection.
    pub disabled: bool,
}

impl SwatchOption {
    /// Creates an enabled choice.
    #[must_use]
    pub fn new(label: impl Into<String>, color: Rgb) -> Self {
        Self {
            label: label.into(),
            color,
            disabled: false,
        }
    }
}

/// Chooses one colour using radio controls. Only the first occurrence of each
/// colour is displayed. A value outside the palette leaves all radios unchecked.
#[component]
pub fn ColorSwatchPicker(
    /// Visible and accessible group name.
    #[props(into)]
    label: String,
    /// Choices in keyboard navigation order.
    options: ReadSignal<Vec<SwatchOption>>,
    /// Controlled selection. Omit for internal selection.
    #[props(default, into)]
    value: Controlled<Option<Rgb>>,
    /// Initial uncontrolled selection.
    #[props(default)]
    default_value: Option<Rgb>,
    /// Called when the user chooses a different colour.
    #[props(default)]
    on_value_change: Callback<Option<Rgb>>,
    /// Disables all choices and prevents form submission of the colour.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Field name for the selected lowercase hexadecimal colour.
    #[props(default, into)]
    name: Option<String>,
    /// ID of the associated form when outside it.
    #[props(default, into)]
    form: Option<String>,
    /// Override the inherited reading direction for keyboard navigation.
    #[props(default)]
    dir: Option<Direction>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let is_uncontrolled = value.is_uncontrolled();
    let mut prop_sync = use_signal(|| value.clone());
    if *prop_sync.peek() != value {
        prop_sync.set(value);
    }
    let group_hex = use_memo(move || {
        let color = match &*prop_sync.read() {
            Controlled::Uncontrolled => None,
            Controlled::Signal(source) => source(),
            Controlled::Value(color) => *color,
        };
        color.map(Rgb::to_hex)
    });
    let group_value = if is_uncontrolled {
        Controlled::Uncontrolled
    } else {
        Controlled::signal(group_hex)
    };
    let base = attributes!(div {
        class: "v-color-swatch-picker",
        "data-slot": "color-swatch-picker",
        "data-disabled": disabled().then_some("true"),
    });
    let choices = use_memo(move || {
        let mut seen = HashSet::new();
        let mut choices = options();
        choices.retain(|item| seen.insert(item.color));
        for item in &mut choices {
            if item.label.trim().is_empty() {
                item.label = item.color.to_hex();
            }
        }
        choices
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            span { "{label}" }
            RadioGroup {
                class: "v-color-swatch-picker__group",
                aria_label: label,
                aria_disabled: disabled().then_some("true"),
                disabled,
                dir,
                form,
                show_indicator: false,
                name,
                value: group_value,
                default_value: default_value.map(Rgb::to_hex),
                on_value_change: move |next: Option<String>| match next {
                    None => on_value_change.call(None),
                    Some(hex) => {
                        if let Ok(color) = Rgb::parse_hex(&hex) {
                            on_value_change.call(Some(color));
                        }
                    }
                },
                for item in choices.read().iter() {
                    RadioGroupItem {
                        key: "{item.color}",
                        class: "v-color-swatch-picker__item",
                        value: item.color.to_hex(),
                        disabled: item.disabled,
                        aria_label: item.label.clone(),
                        ColorSwatch { color: item.color, aria_hidden: "true" }
                        span { "{item.label}" }
                    }
                }
            }
        }
    }
}
