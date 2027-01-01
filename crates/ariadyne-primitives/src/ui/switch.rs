//! Binary toggle switch with capsule, rocker, and latch appearances.
//!
//! Uses `Controlled` directly instead of wrapping
//! `dioxus_primitives::switch::Switch` because the primitive emits `data-disabled="false"`,
//! unconditionally renders a sibling hidden `<input>`, suppresses Enter-key toggling, and drops
//! duplicate listeners via `merge_attributes` (decisions D5/D6 and D12).

use super::ControlRadius;
use crate::{
    attributes::merge,
    motion::{
        BROWSER, MorphCategory,
        browser::dom::{self, Listener},
        use_behaviour, use_choreography, use_morph,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use wasm_bindgen::JsCast;
use web_sys::{EventTarget, KeyboardEventInit};

const FACE_MODIFIERS: [&str; 5] = ["-olive", "-blue", "-yellow", "-ink", "-sm"];
const FORWARDED_EVENTS: [&str; 6] = [
    "pointerenter",
    "pointerleave",
    "pointerdown",
    "pointercancel",
    "focusin",
    "focusout",
];
const FORWARDED_KEY_EVENTS: [&str; 2] = ["keydown", "keyup"];

/// Visual form of a [`Switch`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SwitchAppearance {
    /// Sliding circular thumb inside a pill track.
    #[default]
    Capsule,
    /// Two-sided rocker face displaying `O` and `I`.
    Rocker,
    /// Explicit stamped face displaying `OFF` and `ON`.
    Latch,
}

impl SwitchAppearance {
    fn name(self) -> &'static str {
        match self {
            Self::Capsule => "capsule",
            Self::Rocker => "rocker",
            Self::Latch => "latch",
        }
    }
}

/// Filters modifier classes that must be mirrored onto the decorative `switch-face`.
fn face_modifier_classes(raw: &str) -> Vec<&str> {
    raw.split_whitespace()
        .filter(|name| FACE_MODIFIERS.contains(name))
        .collect()
}

/// Builds the `class` string for the decorative `switch-face` span.
fn face_class(attributes: &[Attribute]) -> String {
    let mut classes = String::from("v-switch");
    for attr in attributes {
        if attr.name != "class" {
            continue;
        }
        let AttributeValue::Text(text) = &attr.value else {
            continue;
        };
        for name in face_modifier_classes(text) {
            if !classes.split_whitespace().any(|existing| existing == name) {
                classes.push(' ');
                classes.push_str(name);
            }
        }
    }
    classes
}

/// Turns a named binary setting on or off.
#[component]
pub fn Switch(
    /// Controlled checked state.
    #[props(default, into)]
    checked: crate::Controlled<bool>,
    /// Initial checked state when uncontrolled.
    #[props(default)]
    default_checked: bool,
    /// Called when the user toggles the switch.
    #[props(default)]
    on_checked_change: Callback<bool>,
    /// Disables pointer, keyboard, and form interaction.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Marks the control as required for assistive technology.
    #[props(default)]
    required: bool,
    /// Form field name; when set, renders a hidden checkbox input for native `FormData`.
    #[props(default, into)]
    name: Option<String>,
    /// ID of an external form to associate with.
    #[props(default, into)]
    form: Option<String>,
    /// Form submission value (defaults to `"on"`).
    #[props(default = "on".to_string(), into)]
    value: String,
    /// Face composition: `capsule`, `rocker`, or `latch`.
    #[props(default)]
    appearance: SwitchAppearance,
    /// Corner radius override.
    radius: Option<ControlRadius>,
    /// Does not run while the switch is disabled.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
) -> Element {
    let (checked, set_checked, reset) =
        crate::controlled::use_controlled_resettable(checked, default_checked, on_checked_change);
    let mut host = use_signal(|| None);
    let mount = use_behaviour(move |el| host.set(Some(el)));
    crate::form::use_form_reset(host.into(), form.clone(), reset);
    let choreography = use_choreography();
    let morph = use_morph(MorphCategory::Controls);
    let forward = use_behaviour(move |surface| -> Option<Vec<Listener>> {
        if !BROWSER {
            return None;
        }
        let owner = surface.parent_element()?;
        let mut listeners = Vec::with_capacity(FORWARDED_EVENTS.len() + FORWARDED_KEY_EVENTS.len());
        for name in FORWARDED_EVENTS {
            let target = surface.clone();
            let owner_check = owner.clone();
            listeners.push(dom::listen(&owner, name, move |event: web_sys::Event| {
                if event.target().as_deref() == Some(target.unchecked_ref::<EventTarget>())
                    || owner_check.matches(":disabled").unwrap_or(false)
                {
                    return;
                }
                if let Ok(copy) = web_sys::Event::new(name) {
                    let _ = target.dispatch_event(&copy);
                }
            }));
        }
        for name in FORWARDED_KEY_EVENTS {
            let target = surface.clone();
            let owner_check = owner.clone();
            listeners.push(dom::listen(
                &owner,
                name,
                move |event: web_sys::KeyboardEvent| {
                    if event.target().as_deref() == Some(target.unchecked_ref::<EventTarget>())
                        || owner_check.matches(":disabled").unwrap_or(false)
                    {
                        return;
                    }
                    let init = KeyboardEventInit::new();
                    init.set_key(&event.key());
                    if let Ok(copy) =
                        web_sys::KeyboardEvent::new_with_keyboard_event_init_dict(name, &init)
                    {
                        let _ = target.dispatch_event(&copy);
                    }
                },
            ));
        }
        Some(listeners)
    });

    let is_checked = checked();
    let is_disabled = disabled();
    let quiet = choreography().quiet;
    let state = if is_checked { "checked" } else { "unchecked" };
    let appearance_name = appearance.name();
    let face_classes = face_class(&attributes);

    let mut base = attributes!(button {
        class: "v-switch",
        r#type: "button",
        role: "switch",
        value: value.clone(),
        form: form.clone(),
        onmounted: mount,
        "aria-checked": if is_checked { "true" } else { "false" },
        "aria-required": required.then_some("true"),
        "data-slot": "switch",
        "data-part": "root",
        "data-appearance": appearance_name,
        "data-state": state,
        "data-disabled": is_disabled.then_some("true"),
        "data-motion-quiet": quiet.then_some("true"),
        disabled: is_disabled,
        onclick: move |event: MouseEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onclick { handler.call(event.clone()); }
            if !super::event_helpers::is_mouse_default_prevented(&event) {
                set_checked.call(!*checked.peek());
            }
        },
    });
    if let Some(radius) = radius {
        base.push(radius.style());
    }
    let mut face_base = attributes!(span {
        class: face_classes,
        "data-slot": "switch-face",
        "data-appearance": appearance_name,
        "data-state": state,
        "data-disabled": is_disabled.then_some("true"),
        "aria-hidden": "true",
        "aria-disabled": is_disabled.then_some("true"),
        "data-motion": (quiet || is_disabled).then_some("off"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            forward.call(event);
        },
    });
    if let Some(radius) = radius {
        face_base.push(radius.style());
    }

    rsx! {
        button { ..merge(vec![base, attributes]),
            span { ..face_base,
                match appearance {
                    SwitchAppearance::Capsule => rsx! {
                        span {
                            "data-slot": "switch-thumb",
                            "data-part": "thumb",
                            "data-state": state,
                            "data-disabled": is_disabled.then_some("true"),
                        }
                    },
                    SwitchAppearance::Rocker => rsx! {
                        span { "data-slot": "switch-rocker", "aria-hidden": "true",
                            span { "O" }
                            span { "I" }
                        }
                    },
                    SwitchAppearance::Latch => rsx! {
                        span { "data-slot": "switch-latch", "aria-hidden": "true",
                            span { "data-mark": "off", "OFF" }
                            span { "data-mark": "on", "ON" }
                        }
                    },
                }
            }
        }
        if let Some(name) = name {
            input {
                r#type: "checkbox",
                "aria-hidden": "true",
                tabindex: -1,
                name,
                value,
                checked: is_checked,
                initial_checked: cfg!(target_arch = "wasm32").then_some(is_checked),
                form,
                required,
                disabled: is_disabled,
                style: "transform: translateX(-100%); position: absolute; pointer-events: none; opacity: 0; margin: 0; width: 0; height: 0;",
            }
        }
    }
}

/// Arranges a [`Switch`] beside its label text and optional description.
#[component]
pub fn SwitchRow(
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(label {
        class: "v-switchrow",
        "data-slot": "switch-row",
    });
    rsx! {
        label { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn face_modifier_classes_filters_supported_modifiers_in_order() {
        assert_eq!(
            face_modifier_classes("custom -olive foo -sm -ink -bar -blue -yellow"),
            vec!["-olive", "-sm", "-ink", "-blue", "-yellow"]
        );
        assert!(face_modifier_classes("rounded -lg custom").is_empty());
    }

    #[test]
    fn face_class_deduplicates_modifiers() {
        let attrs = vec![
            Attribute::new("class", "-olive custom -sm -olive", None, false),
            Attribute::new("data-test", "1", None, false),
        ];
        assert_eq!(face_class(&attrs), "v-switch -olive -sm");
    }
}
