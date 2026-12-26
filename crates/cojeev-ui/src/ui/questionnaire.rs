//! Guided questions with living organic choice marks, completion progress and weekday toggles.
//!
//! [`QuestionnaireOption`] keeps the native `<input type="radio">` as the focus and form owner
//! while painting the shared [`SelectorGlyph`] contour. [`QuestionnaireOptions`] listens to its
//! owning `<form>`'s `reset` event so native checked properties match either the controlled value
//! or the uncontrolled default after an accepted reset.

pub use super::button::ControlRadius;
pub use super::selector::{SelectorIndicator, SelectorShape, SelectorSize, SelectorTone};
use super::{
    Label, Progress,
    selector::{SelectorGlyph, SelectorKind, SelectorState, selector_styles},
};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        BROWSER, FlowOptions, MorphCategory,
        browser::{
            dom::{self, Listener},
            timer::{self, Timer},
        },
        use_behaviour, use_flow_group, use_morph,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{Event, HtmlElement, HtmlInputElement};

static NEXT_GROUP_ID: AtomicUsize = AtomicUsize::new(1);

/// Layout composition for a [`Questionnaire`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestionnairePresentation {
    /// Full-width stacked cards.
    Stacked,
    /// Step-guided rail presentation.
    Journey,
    /// Two-column worksheet layout on wider viewports.
    Worksheet,
}

impl QuestionnairePresentation {
    fn name(self) -> &'static str {
        match self {
            Self::Stacked => "stacked",
            Self::Journey => "journey",
            Self::Worksheet => "worksheet",
        }
    }
}

/// Computes clamped `(current, maximum, percentage)` for [`QuestionnaireProgress`].
pub(crate) fn progress_bounds(value: f64, total: f64) -> (f64, f64, f64) {
    let maximum = if total.is_finite() {
        let m = total.max(0.0);
        if m == 0.0 { 0.0 } else { m }
    } else {
        0.0
    };
    let current = if value.is_finite() {
        let c = value.clamp(0.0, maximum);
        if c == 0.0 { 0.0 } else { c }
    } else {
        0.0
    };
    let percent = if maximum > 0.0 {
        (current / maximum) * 100.0
    } else {
        0.0
    };
    (current, maximum, percent)
}

fn attr_bool(attributes: &[Attribute], name: &str) -> bool {
    attributes
        .iter()
        .rev()
        .find_map(|attr| {
            if attr.name != name {
                return None;
            }
            match &attr.value {
                AttributeValue::Bool(v) => Some(*v),
                AttributeValue::Text(t) => Some(!t.is_empty() && t != "false"),
                AttributeValue::None => Some(false),
                _ => Some(true),
            }
        })
        .unwrap_or(false)
}

fn sync_owned_radios(group: &HtmlElement, expected: Option<&str>) {
    if let Ok(inputs) = group.query_selector_all(r#"[data-slot="questionnaire-option-input"]"#) {
        for i in 0..inputs.length() {
            if let Some(input) = inputs
                .item(i)
                .and_then(|n| n.dyn_into::<HtmlInputElement>().ok())
            {
                let should_check = expected == Some(input.value().as_str());
                input.set_checked(should_check);
            }
        }
    }
}

/// Root container for a guided set of questions and options.
#[component]
pub fn Questionnaire(
    /// Optional composition layout (`stacked`, `journey`, or `worksheet`). Omit for the legacy layout.
    presentation: Option<QuestionnairePresentation>,
    /// Corner radius override for questions and options (not the selection glyph).
    radius: Option<ControlRadius>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut base = attributes!(div {
        class: "v-quest",
        "data-slot": "questionnaire",
        "data-part": "root",
        "data-presentation": presentation.map(QuestionnairePresentation::name),
    });
    if let Some(radius) = radius {
        base.push(radius.style());
    }
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Displays completion count alongside a [`Progress`] bar.
#[component]
pub fn QuestionnaireProgress(
    /// Number of answered questions.
    value: f64,
    /// Total number of questions.
    total: f64,
    /// Accessible label for the inner progress bar.
    #[props(into, default = "Questions answered".to_string())]
    label: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Replaces the default count text and [`Progress`] bar when provided.
    children: Option<Element>,
) -> Element {
    let (current, maximum, percent) = progress_bounds(value, total);
    let base = attributes!(div {
        class: "v-quest__progress",
        "data-slot": "questionnaire-progress",
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(custom) = children {
                {custom}
            } else {
                b { "{current}", " of ", "{maximum}" }
                Progress { aria_label: label, value: Some(percent) }
            }
        }
    }
}

/// Fieldset grouping one question's legend and choices.
#[component]
pub fn QuestionnaireQuestion(
    #[props(extends = GlobalAttributes, extends = fieldset)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(fieldset {
        class: "v-quest__q",
        "data-slot": "questionnaire-question",
    });
    rsx! {
        fieldset { ..merge(vec![base, attributes]), {children} }
    }
}

/// Lead-sized label for a question prompt.
#[component]
pub fn QuestionnaireLabel(
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(label {
        "data-slot": "questionnaire-label",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        Label { attributes: merged, {children} }
    }
}

#[derive(Clone, Copy)]
struct ChoiceContext {
    name: Memo<String>,
    selector_shape: SelectorShape,
    selector_tone: SelectorTone,
    selector_size: SelectorSize,
    selector_indicator: SelectorIndicator,
    show_selector_indicator: bool,
    value: Memo<Option<String>>,
    controlled: ReadSignal<Option<String>>,
    group_node: Signal<Option<HtmlElement>>,
    change: Callback<String>,
}

struct ResetGuard {
    _listener: Listener,
    pending: Rc<RefCell<Option<Timer>>>,
    group_node: Signal<Option<HtmlElement>>,
}

impl Drop for ResetGuard {
    fn drop(&mut self) {
        self.pending.borrow_mut().take();
        if self.group_node.try_peek().is_ok() {
            self.group_node.set(None);
        }
    }
}

/// Radio group container sharing selector defaults and form-reset restoration across options.
#[component]
pub fn QuestionnaireOptions(
    /// Native radio `name` attribute. Defaults to a unique generated name per group.
    name: ReadSignal<Option<String>>,
    #[props(default)] selector_shape: SelectorShape,
    #[props(default)] selector_tone: SelectorTone,
    #[props(default)] selector_size: SelectorSize,
    #[props(default)] selector_indicator: SelectorIndicator,
    #[props(default = true)] show_selector_indicator: bool,
    /// Controlled selected value.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    /// Initial selected value when uncontrolled.
    default_value: Option<String>,
    /// Called when the user selects an option.
    #[props(default)]
    on_value_change: Callback<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let generated_name = use_hook(|| {
        format!(
            "cojeev-quest-{}",
            NEXT_GROUP_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let default_copy = use_hook(|| CopyValue::new(default_value.clone()));
    let mut local = use_signal(|| default_value);
    let mut group_node = use_signal(|| None::<HtmlElement>);

    let resolved_name = use_memo(move || name().unwrap_or_else(|| generated_name.clone()));
    let current = use_memo(move || value().or_else(&*local));

    let change = use_callback(move |next: String| {
        if value.peek().is_none() {
            local.set(Some(next.clone()));
        }
        on_value_change.call(next);
    });

    let reset_local = use_callback(move |()| {
        if value.peek().is_none() {
            local.set(default_copy.peek().clone());
        }
    });

    let flow = use_flow_group(FlowOptions::default());
    let watch_reset = use_behaviour(move |node| -> Option<ResetGuard> {
        if !BROWSER {
            return None;
        }
        group_node.set(Some(node.clone()));
        let input = node
            .query_selector("input")
            .ok()
            .flatten()
            .and_then(|el| el.dyn_into::<HtmlInputElement>().ok())?;
        let form = input.form()?;
        let pending: Rc<RefCell<Option<Timer>>> = Rc::new(RefCell::new(None));
        let pending_cb = pending.clone();
        let node_cb = node.clone();
        let listener = dom::listen(&form, "reset", move |event: Event| {
            let pending_run = pending_cb.clone();
            let node_run = node_cb.clone();
            let timer = timer::after(0.0, move || {
                pending_run.borrow_mut().take();
                if event.default_prevented() {
                    return;
                }
                let controlled = value.try_peek().ok().and_then(|v| v.clone());
                let next = match controlled {
                    Some(v) => Some(v),
                    None => {
                        reset_local.call(());
                        default_copy.peek().clone()
                    }
                };
                // The browser resets native checked properties even if props did not change.
                // Restore only this group's owned radios after dispatch.
                sync_owned_radios(&node_run, next.as_deref());
            });
            *pending_cb.borrow_mut() = Some(timer);
        });
        Some(ResetGuard {
            _listener: listener,
            pending,
            group_node,
        })
    });

    use_context_provider(|| ChoiceContext {
        name: resolved_name,
        selector_shape,
        selector_tone,
        selector_size,
        selector_indicator,
        show_selector_indicator,
        value: current,
        controlled: value,
        group_node,
        change,
    });

    let base = attributes!(div {
        class: "v-quest__opts",
        "data-slot": "questionnaire-options",
        role: "radiogroup",
        onmounted: move |event: MountedEvent| {
            flow.call(event.clone());
            watch_reset.call(event);
        },
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Selectable radio option row with morphing surface and organic [`SelectorGlyph`].
#[component]
pub fn QuestionnaireOption(
    /// Value submitted for this option when selected.
    value: String,
    #[props(default)] disabled: bool,
    selector_shape: Option<SelectorShape>,
    selector_tone: Option<SelectorTone>,
    selector_size: Option<SelectorSize>,
    selector_indicator: Option<SelectorIndicator>,
    show_selector_indicator: Option<bool>,
    /// Extra attributes merged onto the underlying native `<input type="radio">`.
    #[props(default)]
    input_attributes: Vec<Attribute>,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_context::<ChoiceContext>();
    let morph = use_morph(MorphCategory::Cards);
    let mut sync_timer = use_hook(|| CopyValue::new(None::<Timer>));

    let shape = selector_shape.unwrap_or(context.selector_shape);
    let tone = selector_tone.unwrap_or(context.selector_tone);
    let size = selector_size.unwrap_or(context.selector_size);
    let indicator = selector_indicator.unwrap_or(context.selector_indicator);
    let show_indicator = show_selector_indicator.unwrap_or(context.show_selector_indicator);
    let input_disabled = disabled || attr_bool(&input_attributes, "disabled");
    let checked = (context.value)().as_deref() == Some(value.as_str());
    let initial_checked = use_hook(|| checked);
    let mount_input = use_behaviour(move |node| {
        if BROWSER
            && initial_checked
            && let Some(input) = node.dyn_ref::<HtmlInputElement>()
        {
            input.set_default_checked(true);
        }
    });

    let mut base = attributes!(label {
        class: "v-quest__opt",
        "data-selector-shape": shape.name(),
        "data-stable-hit": "",
        "data-slot": "questionnaire-option",
        "data-state": if checked { "checked" } else { "unchecked" },
        onmounted: move |event: MountedEvent| morph.call(event),
    });
    base.extend(selector_styles(tone, size));

    let opt_value = value.clone();
    let base_input = attributes!(input {
        "data-slot": "questionnaire-option-input",
        r#type: "radio",
        name: (context.name)(),
        value: value.clone(),
        checked: checked,
        disabled: disabled,
        onmounted: move |event: MountedEvent| mount_input.call(event),
        onchange: move |event: FormEvent| {
            // Dioxus 0.7's FormData::checked() only special-cases checkboxes, not radios.
            let is_checked = if BROWSER {
                event
                    .data()
                    .downcast::<Event>()
                    .and_then(Event::target)
                    .and_then(|target| target.dyn_into::<HtmlInputElement>().ok())
                    .is_some_and(|input| input.checked())
            } else {
                event.data().checked()
            };
            if !is_checked {
                return;
            }
            context.change.call(opt_value.clone());
            // Keep native radio properties aligned if a controlled caller declines the change.
            if BROWSER
                && context
                    .controlled
                    .try_peek()
                    .ok()
                    .is_some_and(|v| v.is_some())
                && let Some(group) = context.group_node.try_peek().ok().and_then(|g| g.clone())
            {
                let controlled = context.controlled;
                let timer = timer::after(0.0, move || {
                    if let Ok(expected) = controlled.try_peek() {
                        sync_owned_radios(&group, expected.as_deref());
                    }
                });
                sync_timer.set(Some(timer));
            }
        },
    });
    let merged_input = merge(vec![base_input, input_attributes]);

    let merged_label = merge(vec![base, attributes]);
    let content = rsx! {
        input { ..merged_input }
        span { "data-slot": "questionnaire-selector",
            SelectorGlyph {
                shape,
                tone,
                state: if checked {
                    SelectorState::Checked
                } else {
                    SelectorState::Unchecked
                },
                kind: SelectorKind::Radio,
                disabled: input_disabled,
                indicator,
                show_indicator,
            }
        }
        {children}
    };
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged_label,
            children: content,
        }),
        None => rsx! { label { ..merged_label, {content} } },
    }
}

/// Primary label and description wrapper inside a [`QuestionnaireOption`].
#[component]
pub fn QuestionnaireOptionBody(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-quest__opt-body",
        "data-slot": "questionnaire-option-body",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Flowing row of circular weekday toggle controls.
#[component]
pub fn QuestionnaireWeekdays(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = use_flow_group(FlowOptions::default());
    let base = attributes!(div {
        class: "v-weekdays",
        "data-slot": "questionnaire-weekdays",
        onmounted: move |event: MountedEvent| flow.call(event),
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Circular toggle label wrapping a checkbox or radio weekday input.
#[component]
pub fn QuestionnaireWeekday(
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(label {
        "data-slot": "questionnaire-weekday",
    });
    rsx! {
        label { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_bounds_clamps_non_finite_negative_and_overflow() {
        assert_eq!(progress_bounds(1.0, 4.0), (1.0, 4.0, 25.0));
        assert_eq!(progress_bounds(0.0, 0.0), (0.0, 0.0, 0.0));
        assert_eq!(progress_bounds(2.0, -5.0), (0.0, 0.0, 0.0));
        assert_eq!(progress_bounds(-3.0, 4.0), (0.0, 4.0, 0.0));
        assert_eq!(progress_bounds(-0.0, 4.0), (0.0, 4.0, 0.0));
        assert_eq!(progress_bounds(9.0, 4.0), (4.0, 4.0, 100.0));
        assert_eq!(progress_bounds(f64::NAN, 4.0), (0.0, 4.0, 0.0));
        assert_eq!(progress_bounds(f64::INFINITY, 4.0), (0.0, 4.0, 0.0));
        assert_eq!(progress_bounds(2.0, f64::NAN), (0.0, 0.0, 0.0));
        assert_eq!(progress_bounds(2.0, f64::INFINITY), (0.0, 0.0, 0.0));
        assert_eq!(progress_bounds(2.0, f64::NEG_INFINITY), (0.0, 0.0, 0.0));
    }
}
