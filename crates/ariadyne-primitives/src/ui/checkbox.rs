//! Binary and tri-state checkbox control with shared organic selector glyphs.
//!
//! Uses `Controlled` and exports [`CheckboxState`] with a native form proxy for
//! named fields.

pub use super::selector::{SelectorIndicator, SelectorShape, SelectorSize, SelectorTone};
use super::{
    ControlRadius,
    selector::{SelectorGlyph, SelectorKind, SelectorState, selector_styles},
};
use crate::attributes::{attributes, merge};
use dioxus::prelude::*;
use std::ops::Not;

/// The state of a [`Checkbox`] or menu checkbox item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CheckboxState {
    /// The checkbox is checked.
    Checked,
    /// The checkbox is in an indeterminate state, neither checked nor unchecked.
    Indeterminate,
    /// The checkbox is unchecked.
    #[default]
    Unchecked,
}

impl From<CheckboxState> for bool {
    fn from(value: CheckboxState) -> Self {
        !matches!(value, CheckboxState::Unchecked)
    }
}

impl Not for CheckboxState {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            Self::Unchecked => Self::Checked,
            Self::Checked | Self::Indeterminate => Self::Unchecked,
        }
    }
}

/// Layout composition of a [`Checkbox`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    #[props(default, into)]
    checked: crate::Controlled<CheckboxState>,
    /// Initial state when uncontrolled.
    #[props(default = CheckboxState::Unchecked)]
    default_checked: CheckboxState,
    /// Called when the user toggles the checkbox.
    #[props(default)]
    on_checked_change: Callback<CheckboxState>,
    #[props(default)] disabled: ReadSignal<bool>,
    /// Form field name. Omit to render only the button.
    #[props(default, into)]
    name: Option<String>,
    /// Submitted value for a checked box.
    #[props(default = "on".to_string(), into)]
    value: String,
    /// ID of an external form to associate with.
    #[props(default, into)]
    form: Option<String>,
    /// Require a checked value for form submission.
    #[props(default)]
    required: bool,
    /// Runs before toggling. Prevent the default action to veto the change.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Runs before handling Enter.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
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
    let (state, set_state, reset) =
        crate::controlled::use_controlled_resettable(checked, default_checked, on_checked_change);
    let mut host = use_signal(|| None);
    let mount = crate::motion::use_behaviour(move |el| host.set(Some(el)));
    crate::form::use_form_reset(host.into(), form.clone(), reset);
    let current = state();
    let is_disabled = disabled();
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
        value: value.clone(),
        form: form.clone(),
        onmounted: mount,
        "aria-required": required.then_some("true"),
        "aria-checked": aria_checked,
        "data-state": data_state,
        "data-disabled": is_disabled,
        disabled: is_disabled,
        "data-slot": "checkbox",
        "data-part": "root",
        "data-appearance": appearance.map(CheckboxAppearance::name),
        "data-selector-shape": shape.name(),
        onclick: move |event: MouseEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onclick { handler.call(event.clone()); }
            if !super::event_helpers::is_mouse_default_prevented(&event) {
                let next = match *state.peek() {
                    CheckboxState::Checked => CheckboxState::Unchecked,
                    CheckboxState::Unchecked | CheckboxState::Indeterminate => {
                        CheckboxState::Checked
                    }
                };
                set_state.call(next);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            if *disabled.peek() { return; }
            if let Some(handler) = onkeydown { handler.call(event.clone()); }
            if super::event_helpers::is_key_default_prevented(&event) { return; }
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
                    disabled: is_disabled,
                    indicator,
                    show_indicator,
                }
            }
            {children}
        }
        if let Some(name) = name {
            input {
                r#type: "checkbox",
                "aria-hidden": "true",
                tabindex: -1,
                name,
                form,
                value,
                required,
                checked: current == CheckboxState::Checked,
                initial_checked: cfg!(target_arch = "wasm32").then_some(current == CheckboxState::Checked),
                disabled: is_disabled,
                style: "position:absolute;pointer-events:none;opacity:0;margin:0;width:0;height:0;transform:translateX(-100%)",
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_proxies_follow_checked_and_reactive_disabled_state() {
        let mut dom = VirtualDom::new(|| {
            let disabled = use_signal(|| false);
            provide_context(disabled);
            rsx! {
                Checkbox { name: "policy", value: "accepted", form: "settings", required: true,
                    default_checked: CheckboxState::Checked, disabled, "Policy" }
                crate::ui::Switch { name: "alerts", form: "settings", disabled }
                Checkbox { "Not submitted" }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches("type=\"checkbox\"").count(), 2, "{html}");
        let proxy = html
            .split("<input")
            .nth(1)
            .unwrap()
            .split('>')
            .next()
            .unwrap();
        for attr in [
            "name=\"policy\"",
            "form=\"settings\"",
            "value=\"accepted\"",
            "checked",
            "required",
        ] {
            assert!(proxy.contains(attr), "{proxy}");
        }
        assert!(!proxy.contains("disabled"));
        let mut disabled = dom.in_scope(ScopeId::APP, consume_context::<Signal<bool>>);
        dom.in_runtime(|| disabled.set(true));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        for tag in html.split("<input").skip(1) {
            assert!(
                tag.split('>').next().unwrap().contains("disabled"),
                "{html}"
            );
        }
    }

    #[test]
    fn checkbox_state_traits_match_contract() {
        assert_eq!(CheckboxState::default(), CheckboxState::Unchecked);
        assert!(!bool::from(CheckboxState::Unchecked));
        assert!(bool::from(CheckboxState::Checked));
        assert!(bool::from(CheckboxState::Indeterminate));
        assert_eq!(!CheckboxState::Unchecked, CheckboxState::Checked);
        assert_eq!(!CheckboxState::Checked, CheckboxState::Unchecked);
        assert_eq!(!CheckboxState::Indeterminate, CheckboxState::Unchecked);
    }
}
