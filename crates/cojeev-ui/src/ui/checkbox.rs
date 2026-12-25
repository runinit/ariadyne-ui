//! Binary and tri-state checkbox control with shared organic selector glyphs.
//!
//! Uses [`dioxus_primitives::use_controlled`] and re-exports [`CheckboxState`] so callers share the
//! primitive's state type, while rendering the exact single-button DOM structure upstream expects.

pub use super::selector::{SelectorIndicator, SelectorShape, SelectorSize, SelectorTone};
use super::{
    ControlRadius,
    selector::{SelectorGlyph, SelectorKind, SelectorState, selector_styles},
};
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};

pub use dioxus_primitives::checkbox::CheckboxState;

/// Layout composition of a [`Checkbox`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxAppearance {
    /// Full-width bottom-ruled list row.
    Row,
    /// Bordered card surface.
    Card,
    /// Compact pill chip.
    Chip,
}

impl CheckboxAppearance {
    fn name(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Card => "card",
            Self::Chip => "chip",
        }
    }
}

fn to_selector_state(state: CheckboxState) -> SelectorState {
    match state {
        CheckboxState::Unchecked => SelectorState::Unchecked,
        CheckboxState::Checked => SelectorState::Checked,
        CheckboxState::Indeterminate => SelectorState::Indeterminate,
    }
}

/// Captures a binary or indeterminate choice with keyboard and ARIA support.
#[component]
pub fn Checkbox(
    /// Controlled checked state.
    checked: ReadSignal<Option<CheckboxState>>,
    /// Initial state when uncontrolled.
    #[props(default = CheckboxState::Unchecked)]
    default_checked: CheckboxState,
    /// Called when the user toggles the checkbox.
    #[props(default)]
    on_checked_change: Callback<CheckboxState>,
    #[props(default)] disabled: bool,
    /// Optional composition layout (`row`, `card`, or `chip`).
    appearance: Option<CheckboxAppearance>,
    /// Corner radius override.
    radius: Option<ControlRadius>,
    #[props(default)] shape: SelectorShape,
    #[props(default)] tone: SelectorTone,
    #[props(default)] size: SelectorSize,
    #[props(default)] indicator: SelectorIndicator,
    #[props(default = true)] show_indicator: bool,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (state, set_state) = use_controlled(checked, default_checked, on_checked_change);
    let current = state();
    let aria_checked = match current {
        CheckboxState::Checked => "true",
        CheckboxState::Indeterminate => "mixed",
        CheckboxState::Unchecked => "false",
    };
    let data_state = match current {
        CheckboxState::Checked => "checked",
        CheckboxState::Indeterminate => "indeterminate",
        CheckboxState::Unchecked => "unchecked",
    };

    let mut base = attributes!(button {
        class: "v-check",
        r#type: "button",
        role: "checkbox",
        value: "on",
        "aria-checked": aria_checked,
        "data-state": data_state,
        "data-disabled": disabled,
        disabled: disabled,
        "data-slot": "checkbox",
        "data-part": "root",
        "data-appearance": appearance.map(CheckboxAppearance::name),
        "data-selector-shape": shape.name(),
        onclick: move |_| {
            if !disabled {
                let next = match state() {
                    CheckboxState::Checked => CheckboxState::Unchecked,
                    CheckboxState::Unchecked | CheckboxState::Indeterminate => {
                        CheckboxState::Checked
                    }
                };
                set_state.call(next);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            // ARIA checkbox pattern: Space toggles; Enter does not submit or toggle.
            if event.key() == Key::Enter {
                event.prevent_default();
            }
        },
    });
    base.extend(selector_styles(tone, size));
    if let Some(radius) = radius {
        base.push(radius.style());
    }
    rsx! {
        button { ..merge(vec![base, attributes]),
            span { "data-slot": "checkbox-indicator", "data-part": "indicator",
                SelectorGlyph {
                    shape,
                    tone,
                    state: to_selector_state(current),
                    kind: SelectorKind::Checkbox,
                    disabled,
                    indicator,
                    show_indicator,
                }
            }
            {children}
        }
    }
}

/// Vertical stack of related [`Checkbox`] controls.
#[component]
pub fn CheckboxGroup(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-checks",
        "data-slot": "checkbox-group",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Structured label and description beside a [`Checkbox`] indicator.
#[component]
pub fn CheckboxBody(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-check__body",
        "data-slot": "checkbox-body",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}
