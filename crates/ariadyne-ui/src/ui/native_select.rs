use super::ControlRadius;
use crate::{
    attributes::merge,
    motion::{MorphCategory, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Surface treatment shared by form controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldAppearance {
    /// Organic morphing outline.
    Contour,
    /// Borderless editorial line without morph motion.
    Editorial,
    /// Recessed inset surface.
    Inset,
}

impl FieldAppearance {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Contour => "contour",
            Self::Editorial => "editorial",
            Self::Inset => "inset",
        }
    }
}

/// Colour emphasis of a [`NativeSelect`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NativeSelectVariant {
    /// Beige surface with subtle edge.
    #[default]
    Default,
    /// High-contrast ink surface.
    Ink,
}

/// Styled wrapper around the browser's native `<select>` control.
#[component]
pub fn NativeSelect(
    #[props(default)] variant: NativeSelectVariant,
    /// Disables native editing and focus.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Surface treatment (`editorial` disables morph motion).
    appearance: Option<FieldAppearance>,
    /// Corner radius override.
    radius: Option<ControlRadius>,
    /// Visible row count when rendered as a native listbox (`size > 1`).
    size: Option<u32>,
    /// Called when the selected option changes.
    onchange: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes, extends = select)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Buttons);
    let mut base = attributes!(select {
        class: match variant {
            NativeSelectVariant::Default => "v-native",
            NativeSelectVariant::Ink => "v-native -ink",
        },
        "data-slot": "native-select",
        "data-stable-hit": "true",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-motion": (appearance == Some(FieldAppearance::Editorial)).then_some("off"),
        "data-part": "root",
        disabled: disabled(),
        "data-disabled": disabled().then_some("true"),
        "data-state": if disabled() { "disabled" } else { "rest" },
        size: size.map(|n| n.to_string()),
        onmounted: morph,
    });
    if let Some(onchange) = onchange {
        base.extend(attributes!(select { onchange }));
    }
    let merged = merge(vec![base, attributes]);
    let merged = match radius {
        Some(radius) => merge(vec![merged, vec![radius.style()]]),
        None => merged,
    };
    rsx! {
        select { ..merged, {children} }
    }
}

/// An `<option>` inside [`NativeSelect`].
#[component]
pub fn NativeSelectOption(
    #[props(extends = GlobalAttributes, extends = option)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(option {
        "data-slot": "native-select-option",
    });
    rsx! {
        option { ..merge(vec![base, attributes]), {children} }
    }
}

/// An `<optgroup>` inside [`NativeSelect`].
#[component]
pub fn NativeSelectOptGroup(
    #[props(extends = GlobalAttributes, extends = optgroup)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(optgroup {
        "data-slot": "native-select-optgroup",
    });
    rsx! {
        optgroup { ..merge(vec![base, attributes]), {children} }
    }
}
