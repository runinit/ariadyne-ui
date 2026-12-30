//! A bounded measurement, such as storage usage or quota.

use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Displays a bounded measurement with a visible label and value.
///
/// Invalid ranges fall back to 0–100. A non-finite value becomes the minimum,
/// and finite values are clamped to the range. An empty `value_text` displays
/// the normalized value and maximum.
#[component]
pub fn Meter(
    /// Accessible and visible name for the measurement.
    #[props(into)]
    label: String,
    /// Current measurement.
    value: ReadSignal<f64>,
    /// Minimum of the measurement range.
    #[props(default = 0.0)]
    min: ReadSignal<f64>,
    /// Maximum of the measurement range.
    #[props(default = 100.0)]
    max: ReadSignal<f64>,
    /// Optional human-readable value including units, used visibly and by assistive technology.
    #[props(default, into)]
    value_text: ReadSignal<String>,
    #[props(extends = GlobalAttributes, extends = meter)] attributes: Vec<Attribute>,
) -> Element {
    let (min, max) = match (min(), max()) {
        (min, max) if min.is_finite() && max.is_finite() && max > min => (min, max),
        _ => (0.0, 100.0),
    };
    let value = value();
    let value = if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    };
    let value_text = value_text();
    let value_text = if value_text.is_empty() {
        format!("{value} / {max}")
    } else {
        value_text
    };
    let base = attributes!(meter {
        class: "v-meter__control",
        "data-slot": "meter",
        aria_label: label.clone(),
        aria_valuetext: value_text.clone(),
        min: min.to_string(),
        max: max.to_string(),
        value: value.to_string(),
    });
    rsx! {
        div { class: "v-meter",
            div { class: "v-meter__heading",
                span { "{label}" }
                span { "{value_text}" }
            }
            meter { ..merge(vec![base, attributes]) }
        }
    }
}
