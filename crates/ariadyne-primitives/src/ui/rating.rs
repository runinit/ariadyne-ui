//! A five-star, single-choice rating.

use super::{AnimatedIcon, Direction, Icon, IconMotion, RadioGroup, RadioGroupItem, icons};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{MorphCategory, use_behaviour, use_flow_press, use_morph},
};
use dioxus::prelude::*;
use web_sys::HtmlElement;

#[component]
fn RatingStarItem(index: u8, filled: bool, aria_label: String) -> Element {
    let morph = use_morph(MorphCategory::Controls);
    let press = use_flow_press();
    let item_attrs = attributes!(button {
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event);
        },
    });
    rsx! {
        RadioGroupItem {
            value: index.to_string(),
            class: "v-rating__item",
            aria_label,
            attributes: item_attrs,
            AnimatedIcon {
                icon: icons::STAR,
                preset: IconMotion::Pulse,
                "data-filled": filled.then_some("true"),
            }
        }
    }
}

/// Selects or displays a rating from one to five stars. Zero means no selection.
/// Values above five display as five. A named editable rating submits through
/// the radio group only when a selection exists and the group is enabled.
#[component]
pub fn Rating(
    /// Visible and accessible name of the rating.
    #[props(into)]
    label: String,
    /// Controlled score. Pass `0` to clear it or omit to use local state.
    #[props(default, into)]
    value: crate::Controlled<u8>,
    /// Initial uncontrolled score.
    #[props(default)]
    default_value: u8,
    /// Called when a different score is selected or an uncontrolled form resets.
    #[props(default)]
    on_value_change: Callback<u8>,
    /// Prevents selection and form submission.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Displays a non-interactive summary.
    #[props(default)]
    read_only: bool,
    /// Optional form field name.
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
    // The rating owns the default across switches to and from the read-only summary.
    let initial = use_hook(|| default_value.min(5));
    let (current, set_current, reset_controlled) =
        crate::controlled::use_controlled_resettable(value, initial, on_value_change);
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let mount = use_behaviour(move |el| root_el.set(Some(el)));
    use_drop(move || {
        let _ = root_el.try_write().map(|mut slot| *slot = None);
    });
    let on_reset = use_callback(move |()| {
        if *current.peek() != initial {
            reset_controlled.call(());
        }
    });
    crate::form::use_form_reset(root_el.into(), form.clone(), on_reset);
    let group_value = use_memo(move || {
        let score = current().min(5);
        (score != 0).then(|| score.to_string())
    });
    let selected = current().min(5);
    let base = attributes!(div {
        class: "v-rating",
        "data-slot": "rating",
        "data-disabled": disabled().then_some("true"),
        "data-readonly": read_only.then_some("true"),
        onmounted: move |event| mount.call(event),
    });
    let star = |index: u8| {
        rsx! {
            Icon { icon: icons::STAR, feedback: false, "data-filled": (index <= selected).then_some("true") }
        }
    };
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-rating__heading",
                span { "{label}" }
                span { class: "v-rating__summary",
                    if selected == 0 { "Not rated" } else { "{selected} out of 5 stars" }
                }
            }
            if read_only {
                div { class: "v-rating__stars", aria_hidden: "true",
                    for index in 1..=5 { {star(index)} }
                }
            } else {
                RadioGroup {
                    class: "v-rating__group",
                    "data-flow": "",
                    "data-flow-group": "",
                    aria_label: label,
                    aria_disabled: disabled().then_some("true"),
                    disabled,
                    dir,
                    form,
                    show_indicator: false,
                    name,
                    value: group_value,
                    on_value_change: move |next: Option<String>| {
                        set_current.call(next.and_then(|s| s.parse::<u8>().ok()).unwrap_or(0).min(5));
                    },
                    for index in 1..=5u8 {
                        RatingStarItem {
                            key: "{index}",
                            index,
                            filled: index <= selected,
                            aria_label: if index == 1 { "1 star".to_string() } else { format!("{index} stars") },
                        }
                    }
                }
            }
        }
    }
}
