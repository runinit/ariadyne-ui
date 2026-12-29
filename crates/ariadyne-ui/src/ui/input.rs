//! Single-line text input with optional composed wrapper, addons, affixes, and clear button.
//!
//! Reuses [`FieldAppearance`] and [`ControlRadius`] from sibling controls so appearance and corner
//! overrides share one contract across forms. Upstream's `nativeSize` prop is named `native_size`.
//! [`InputWrapper`] uses [`InputWrapperAs`] instead of a string tag prop, and [`Input`] /
//! [`InputControl`] separate controlled `value` from uncontrolled `default_value` so omitted
//! `value` never clears native editing state.

use super::{Button, ButtonType, ButtonVariant, ControlRadius, FieldAppearance, Icon, icons};
use crate::{
    attributes::merge,
    motion::{MorphCategory, use_morph},
    surface::{SurfaceRole, SurfaceStyle, render_surface_face, use_control_surface},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;

/// Surface fill variant of an [`Input`] or [`InputWrapper`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputVariant {
    /// Standard muted field fill.
    #[default]
    Default,
    /// Lighter canvas surface with subtle border.
    Cream,
}

/// Height and text density of an [`Input`] or [`InputWrapper`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputSize {
    /// Standard control height (`--ctl-lg`).
    #[default]
    Default,
    /// Compact 40px control height.
    Sm,
}

/// Host element rendered by [`InputWrapper`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum InputWrapperAs {
    /// Neutral container (`<div>`).
    #[default]
    Div,
    /// Native label container (`<label>`) so clicking anywhere focuses the control.
    Label,
}

fn input_class(variant: InputVariant, size: InputSize) -> String {
    let classes = [
        "v-input",
        match variant {
            InputVariant::Default => "",
            InputVariant::Cream => "-cream",
        },
        match size {
            InputSize::Default => "",
            InputSize::Sm => "-sm",
        },
    ];
    classes
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn attr_is_true(attributes: &[Attribute], name: &str) -> bool {
    attributes
        .iter()
        .rev()
        .find(|attr| attr.name == name)
        .is_some_and(|attr| match &attr.value {
            AttributeValue::Bool(value) => *value,
            AttributeValue::Text(text) => text == "true" || (name == "disabled" && text.is_empty()),
            _ => false,
        })
}

pub(super) fn controlled_text(value: crate::Controlled<String>) -> Option<String> {
    match value {
        crate::Controlled::Uncontrolled => None,
        crate::Controlled::Value(text) => Some(text),
        crate::Controlled::Signal(source) => Some(source()),
    }
}

struct NativeInputProps {
    disabled: bool,
    current_value: Option<String>,
    default_value: Option<String>,
    oninput: Option<EventHandler<FormEvent>>,
    onchange: Option<EventHandler<FormEvent>>,
    onfocus: Option<EventHandler<FocusEvent>>,
    onblur: Option<EventHandler<FocusEvent>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
}

fn apply_input_props(base: &mut Vec<Attribute>, props: NativeInputProps) {
    if props.disabled {
        base.extend(attributes!(input { disabled: true }));
    }
    if let Some(text) = props.current_value {
        #[cfg(target_arch = "wasm32")]
        base.extend(attributes!(input {
            initial_value: text.clone()
        }));
        base.extend(attributes!(input { value: text }));
    } else if let Some(text) = props.default_value {
        #[cfg(target_arch = "wasm32")]
        base.extend(attributes!(input {
            initial_value: text
        }));
        #[cfg(not(target_arch = "wasm32"))]
        base.push(Attribute::new("value", text, None, false));
    }
    if let Some(oninput) = props.oninput {
        base.extend(attributes!(input { oninput }));
    }
    if let Some(onchange) = props.onchange {
        base.extend(attributes!(input { onchange }));
    }
    if let Some(onfocus) = props.onfocus {
        base.extend(attributes!(input { onfocus }));
    }
    if let Some(onblur) = props.onblur {
        base.extend(attributes!(input { onblur }));
    }
    if let Some(onkeydown) = props.onkeydown {
        base.extend(attributes!(input { onkeydown }));
    }
}

/// Styled native `<input>` control with optional variant, size, appearance, and corner radius.
#[component]
pub fn Input(
    /// Surface fill variant.
    #[props(default)]
    variant: InputVariant,
    /// Height and horizontal padding preset.
    #[props(default)]
    size: InputSize,
    /// Native HTML `size` attribute (character width).
    native_size: Option<u32>,
    /// Surface treatment (`contour`, `editorial`, or `inset`).
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Disables editing and marks `data-state="disabled"`.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Controlled text value. Omit for an uncontrolled `<input>`.
    #[props(default, into)]
    value: crate::Controlled<String>,
    /// Initial value when uncontrolled.
    #[props(into)]
    default_value: Option<String>,
    /// Called on every input edit.
    oninput: Option<EventHandler<FormEvent>>,
    /// Called when the input commits a change.
    onchange: Option<EventHandler<FormEvent>>,
    /// Called when the input receives focus.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called when the input loses focus.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Called on key press inside the input.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let wrap_surface = crate::surface::use_field_surface_wrapper(surface);
    let (surface_attrs, has_cut_face) = use_control_surface(surface, radius, SurfaceRole::Field);
    let disabled = disabled();
    let is_disabled = disabled || attr_is_true(&attributes, "disabled");
    let is_invalid = attr_is_true(&attributes, "aria-invalid");
    let data_state = if is_disabled {
        "disabled"
    } else if is_invalid {
        "error"
    } else {
        "rest"
    };

    let mut base = attributes!(input {
        class: input_class(variant, size),
        "data-slot": "input",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-part": "root",
        "data-state": data_state,
        size: native_size.map(|n| n.to_string()),
    });
    apply_input_props(
        &mut base,
        NativeInputProps {
            disabled,
            current_value: controlled_text(value),
            default_value,
            oninput,
            onchange,
            onfocus,
            onblur,
            onkeydown,
        },
    );
    if !wrap_surface {
        return rsx! { input { ..merge(vec![base, surface_attrs, attributes]) } };
    }

    let wrapper = attributes!(span { class: "v-field-surface", "data-slot": "input-surface" });
    let wrapper_attrs = merge(vec![wrapper, surface_attrs]);
    let merged = merge(vec![base, attributes]);
    rsx! {
        span { ..wrapper_attrs,
            input { ..merged }
            {render_surface_face(has_cut_face)}
        }
    }
}

/// Composed shell around an [`InputControl`] and optional addons, affixes, or [`InputClear`].
#[component]
pub fn InputWrapper(
    /// Surface fill variant.
    #[props(default)]
    variant: InputVariant,
    /// Height and horizontal padding preset.
    #[props(default)]
    size: InputSize,
    /// Surface treatment (`editorial` turns off morph motion).
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Host element (`div` or `label`).
    #[props(default)]
    r#as: InputWrapperAs,
    /// Associates a `label` wrapper with a specific control ID.
    #[props(into)]
    r#for: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (surface_attrs, has_cut_face) = use_control_surface(surface, radius, SurfaceRole::Field);
    let morph = use_morph(MorphCategory::Inputs);
    let mut base = attributes!(div {
        class: input_class(variant, size),
        "data-slot": "input",
        "data-stable-hit": "",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-motion": (appearance == Some(FieldAppearance::Editorial)).then_some("off"),
        "data-part": "root",
        onmounted: morph,
    });
    if r#as == InputWrapperAs::Label
        && let Some(target) = r#for
    {
        base.push(Attribute::new("for", target, None, false));
    }
    let merged = merge(vec![base, surface_attrs, attributes]);
    let children = rsx! { {render_surface_face(has_cut_face)} {children} };

    match r#as {
        InputWrapperAs::Div => rsx! { div { ..merged, {children} } },
        InputWrapperAs::Label => rsx! { label { ..merged, {children} } },
    }
}

/// Borderless native `<input>` placed inside an [`InputWrapper`].
#[component]
pub fn InputControl(
    /// Disables editing on the inner input.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Controlled text value. Omit for an uncontrolled `<input>`.
    #[props(default, into)]
    value: crate::Controlled<String>,
    /// Initial value when uncontrolled.
    #[props(into)]
    default_value: Option<String>,
    /// Called on every input edit.
    oninput: Option<EventHandler<FormEvent>>,
    /// Called when the input commits a change.
    onchange: Option<EventHandler<FormEvent>>,
    /// Called when the input receives focus.
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Called when the input loses focus.
    onblur: Option<EventHandler<FocusEvent>>,
    /// Called on key press inside the input.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let mut base = attributes!(input {
        "data-slot": "input-control",
        "data-part": "input",
    });
    apply_input_props(
        &mut base,
        NativeInputProps {
            disabled: disabled(),
            current_value: controlled_text(value),
            default_value,
            oninput,
            onchange,
            onfocus,
            onblur,
            onkeydown,
        },
    );

    rsx! {
        input { ..merge(vec![base, attributes]) }
    }
}

/// Organic disk backdrop for an icon inside an [`InputWrapper`].
#[component]
pub fn InputAddon(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-disk",
        "data-slot": "input-addon",
        "data-part": "addon",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Inline prefix or suffix text (or `-pill` tag) inside an [`InputWrapper`].
#[component]
pub fn InputAffix(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-affix",
        "data-slot": "input-affix",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Touch-sized ghost [`Button`] that clears an [`InputWrapper`]'s value.
#[component]
pub fn InputClear(
    /// Disables the clear button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called after `onclick` unless `event.prevent_default()` was invoked.
    on_clear: Option<EventHandler<()>>,
    /// Called when the button is activated.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let handle_click = use_callback(move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        if !super::event_helpers::is_mouse_default_prevented(&event)
            && let Some(on_clear) = on_clear
        {
            on_clear.call(());
        }
    });
    let base = attributes!(button {
        class: "v-clear",
        "data-slot": "input-clear",
        "data-part": "clear",
        "data-stable-hit": "",
        aria_label: "Clear input",
    });
    let content = children.unwrap_or_else(|| rsx! { Icon { icon: icons::X } });

    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            r#type: ButtonType::Button,
            disabled,
            onclick: handle_click,
            attributes: merge(vec![base, attributes]),
            {content}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Controlled,
        ui::{NumberInput, Textarea},
    };

    #[test]
    fn native_editors_distinguish_omitted_and_controlled_empty() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Input {}
                InputControl { value: "", default_value: "ignored" }
                Textarea {}
                Textarea { value: Controlled::Value(String::new()) }
                NumberInput {}
                NumberInput { value: Controlled::Value(None), default_value: 3.0 }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let editors: Vec<_> = html
            .split('<')
            .filter(|tag| tag.starts_with("input ") || tag.starts_with("textarea "))
            .map(|tag| {
                tag.split(" value=\"")
                    .nth(1)
                    .and_then(|s| s.split('"').next())
            })
            .collect();
        assert_eq!(
            editors,
            [None, Some(""), None, Some(""), None, Some("")],
            "{html}"
        );
        assert!(!html.contains("ignored") && !html.contains("aria-valuenow=\"3\""));
    }
}
