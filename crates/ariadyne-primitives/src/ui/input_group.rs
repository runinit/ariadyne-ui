//! Composes a text input or textarea with adjacent addons, text, and actions in one surface,
//! alongside the [`InputSearch`] bar composition.
//!
//! Reuses [`FieldAppearance`], [`ControlRadius`], [`Button`], [`InputControl`], and [`Textarea`].
//! Upstream's `inputGroupVariants` CVA helper is omitted because the shell has no variants.

use super::{
    Button, ButtonShape, ButtonSize, ButtonType, ButtonVariant, ControlRadius, FieldAppearance,
    InputControl, Textarea,
};
use crate::{
    attributes::{AsChild, merge},
    motion::{MorphCategory, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Shared surface grouping an input or textarea with addons, text, and action buttons.
#[component]
pub fn InputGroup(
    /// Surface treatment (`editorial` turns off morph motion).
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Inputs);
    let mut base = attributes!(div {
        class: "v-igroup",
        "data-slot": "input-group",
        "data-stable-hit": "",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-motion": (appearance == Some(FieldAppearance::Editorial)).then_some("off"),
        "data-part": "root",
        onmounted: morph,
    });
    base.extend(radius.map(ControlRadius::style));

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Container for a leading or trailing prefix, icon, badge, or button inside an [`InputGroup`].
#[component]
pub fn InputGroupAddon(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-addon",
        "data-slot": "input-group-addon",
        "data-part": "addon",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Borderless native `<input>` placed inside an [`InputGroup`].
#[component]
pub fn InputGroupInput(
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
    let base = attributes!(input {
        "data-slot": "input-group-input",
    });

    rsx! {
        InputControl {
            disabled,
            value,
            default_value,
            oninput,
            onchange,
            onfocus,
            onblur,
            onkeydown,
            attributes: merge(vec![base, attributes]),
        }
    }
}

/// Multiline `<textarea>` placed inside an [`InputGroup`].
#[component]
pub fn InputGroupTextarea(
    /// Disables native editing and focus.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Surface treatment (`contour`, `editorial`, or `inset`).
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Controlled text value. Omit for an uncontrolled `<textarea>`.
    #[props(default, into)]
    value: crate::Controlled<String>,
    /// Called on every input edit.
    oninput: Option<EventHandler<FormEvent>>,
    /// Called when the textarea commits a change.
    onchange: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes, extends = textarea)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(textarea {
        "data-slot": "input-group-textarea",
    });

    rsx! {
        Textarea {
            disabled,
            appearance,
            radius,
            value,
            oninput,
            onchange,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Action [`Button`] sized for placement inside an [`InputGroup`].
#[component]
pub fn InputGroupButton(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    shape: Option<ButtonShape>,
    /// Corners, when they should differ from the shape's.
    radius: Option<ControlRadius>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows an indicator and ignores clicks while keeping the button focusable.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    #[props(default)] disabled: ReadSignal<bool>,
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Does not run while the button is disabled or loading.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(button {
        "data-slot": "input-group-button",
    });

    rsx! {
        Button {
            variant,
            size,
            shape,
            radius,
            full_width,
            loading,
            loading_indicator,
            disabled,
            r#type,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Inline prefix, suffix, or unit text inside an [`InputGroup`].
#[component]
pub fn InputGroupText(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": "input-group-text",
    });

    rsx! {
        span { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Row combining a search disk icon, input field, and optional scope badges.
#[component]
pub fn InputSearch(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-search",
        "data-slot": "input-search",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Trailing scope indicator (such as filter badges) inside an [`InputSearch`].
#[component]
pub fn InputSearchScope(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-scope",
        "data-slot": "input-search-scope",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Circular pink icon badge leading an [`InputSearch`] bar.
#[component]
pub fn InputSearchDisk(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Icons);
    let base = attributes!(span {
        class: "v-search__disk",
        "data-slot": "input-search-disk",
        "data-part": "icon",
        onmounted: morph,
    });

    rsx! {
        span { ..merge(vec![base, attributes]),
            {children}
        }
    }
}
