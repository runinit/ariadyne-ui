//! Hexadecimal color entry with a non-interactive preview.

use super::{ColorSwatch, Input};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{MorphCategory, use_behaviour, use_morph},
    theme::Rgb,
};
use dioxus::{core::AttributeValue, prelude::*};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement};

const HEX_PATTERN: &str = "#[0-9a-fA-F]{3}([0-9a-fA-F]{3})?";

/// Edits a literal `#RGB` or `#RRGGBB` draft. Only complete colors show a preview.
/// Extra attributes, including form names and descriptions, go to the native input.
#[component]
pub fn ColorField(
    /// Visible field name.
    #[props(into)]
    label: String,
    /// Controlled draft. Echo every edit, including incomplete text and the empty string.
    #[props(default, into)]
    value: crate::Controlled<String>,
    /// Initial draft when uncontrolled.
    #[props(default, into)]
    default_value: Option<String>,
    /// Receives the unmodified text on edits and changes from an uncontrolled form reset.
    #[props(default)]
    on_value_change: Callback<String>,
    /// Prevents editing and form submission.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Treat an empty draft as invalid.
    #[props(default)]
    required: bool,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let initial_default = use_hook(|| default_value);
    let initial = initial_default.clone().unwrap_or_default();
    let is_uncontrolled = value.is_uncontrolled();
    let (current, set_current, reset_controlled) = crate::controlled::use_controlled_resettable(
        value.clone(),
        initial.clone(),
        on_value_change,
    );
    let form_id = attributes.iter().rev().find_map(|attr| match &attr.value {
        AttributeValue::Text(text) if attr.name == "form" => Some(text.clone()),
        _ => None,
    });
    let mut input_el = use_signal(|| None::<HtmlElement>);
    let mount = use_behaviour(move |el| {
        // Preserve native edits made before hydration while updating the preview.
        if is_uncontrolled && let Some(input) = el.dyn_ref::<HtmlInputElement>() {
            let dom_value = input.value();
            if *current.peek() != dom_value {
                set_current.call(dom_value);
            }
        }
        input_el.set(Some(el));
    });
    use_drop(move || {
        let _ = input_el.try_write().map(|mut slot| *slot = None);
    });
    let on_reset = use_callback(move |()| {
        if *current.peek() != initial {
            reset_controlled.call(());
        }
    });
    crate::form::use_form_reset(input_el.into(), form_id, on_reset);
    let preview_morph = use_morph(MorphCategory::Controls);
    let draft = current.read();
    let preview = Rgb::parse_hex(&draft).ok();
    let invalid = preview.is_none() && (required || !draft.is_empty());
    let hint = if invalid {
        "Invalid color. Use #RGB or #RRGGBB."
    } else {
        "Use #RGB or #RRGGBB."
    };
    let base = attributes!(input {
        r#type: "text",
        pattern: HEX_PATTERN,
        required: required,
        spellcheck: "false",
        aria_label: label.clone(),
        "aria-description": hint,
        aria_invalid: invalid.then_some("true"),
        onmounted: move |event| mount.call(event),
    });
    rsx! {
        label {
            class: "v-color-field",
            "data-slot": "color-field",
            "data-invalid": invalid.then_some("true"),
            span { "{label}" }
            span { class: "v-color-field__row",
                Input {
                    disabled,
                    value,
                    default_value: initial_default,
                    oninput: move |event: FormEvent| set_current.call(event.value()),
                    attributes: merge(vec![base, attributes]),
                }
                span {
                    class: "v-color-field__preview",
                    onmounted: move |event: MountedEvent| preview_morph.call(event),
                    if let Some(color) = preview {
                        ColorSwatch { color, aria_hidden: "true" }
                    }
                }
            }
            span { class: "v-color-field__hint", "{hint}" }
        }
    }
}
