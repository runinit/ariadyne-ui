//! Connects a form control with its label, description, and validation message.
//!
//! Because Dioxus does not clone a single child element like Radix `Slot` (D11), [`FieldControl`]
//! and [`FieldGroup`] accept `r#as: Option<AsChild>`. Pass `r#as` to [`FieldControl`] to spread
//! `id`, `aria-invalid`, `aria-describedby`, and `data-part="input"` directly onto the native
//! control:
//!
//! ```ignore
//! Field { control_id: "email",
//!     FieldLabel { "Email" }
//!     FieldControl {
//!         r#as: |slot: Slot| rsx! { input { r#type: "email", ..slot.attributes } },
//!     }
//!     FieldDescription { "We will send receipts here." }
//! }
//! ```
//!
//! `Field`'s `invalid` prop is combined with `variant` (`invalid || variant == FieldVariant::Invalid`).
//! [`FieldError`] takes `errors: Vec<String>` instead of upstream's `Array<{ message?: string }>`
//! and joins non-empty unique messages with `" "` when `children` is omitted.

use super::{ControlRadius, FieldAppearance, Label};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{FlowOptions, use_flow_group},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_FIELD_ID: AtomicUsize = AtomicUsize::new(1);
static NEXT_DESCRIPTION_ID: AtomicUsize = AtomicUsize::new(1);

/// Visual validation variant of a [`Field`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldVariant {
    /// Standard resting appearance.
    #[default]
    Default,
    /// Invalid appearance with error styling.
    Invalid,
}

/// Placement of supporting copy relative to the control inside a [`Field`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldLayout {
    /// Label, control, and message stacked vertically.
    Stacked,
    /// Label and description beside the control on wider viewports.
    Inline,
    /// Label, control, and message collected inside one padded well.
    Integrated,
}

impl FieldLayout {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Stacked => "stacked",
            Self::Inline => "inline",
            Self::Integrated => "integrated",
        }
    }
}

#[derive(Clone, Copy)]
struct FieldContext {
    id: Memo<String>,
    invalid: Memo<bool>,
    descriptions: Signal<Vec<String>>,
}

impl FieldContext {
    fn register(&mut self, id: String) {
        let exists = self
            .descriptions
            .try_peek()
            .is_ok_and(|list| list.iter().any(|existing| existing == &id));
        if !exists && let Ok(mut list) = self.descriptions.try_write() {
            list.push(id);
        }
    }

    fn unregister(&mut self, id: &str) {
        let exists = self
            .descriptions
            .try_peek()
            .is_ok_and(|list| list.iter().any(|existing| existing == id));
        if exists && let Ok(mut list) = self.descriptions.try_write() {
            list.retain(|existing| existing != id);
        }
    }
}

fn attr_text(attributes: &[Attribute], name: &str) -> Option<String> {
    attributes.iter().rev().find_map(|attr| {
        if attr.name != name {
            return None;
        }
        match &attr.value {
            AttributeValue::Text(text) if !text.is_empty() => Some(text.clone()),
            _ => None,
        }
    })
}

/// Joins non-empty unique error messages with a single space.
fn join_unique_errors(errors: &[String]) -> String {
    let mut seen: Vec<&str> = Vec::with_capacity(errors.len());
    for message in errors {
        if !message.is_empty() && !seen.contains(&message.as_str()) {
            seen.push(message.as_str());
        }
    }
    seen.join(" ")
}

/// Coordinates a form control with its [`FieldLabel`], [`FieldDescription`], and [`FieldError`].
#[component]
pub fn Field(
    #[props(default)] variant: FieldVariant,
    /// Marks the field invalid and propagates `aria-invalid="true"` to [`FieldControl`].
    #[props(default)]
    invalid: ReadSignal<bool>,
    /// Explicit control ID shared between [`FieldLabel`] and [`FieldControl`].
    /// When omitted, a unique ID is generated.
    #[props(into)]
    control_id: Option<String>,
    /// Surface treatment inherited by controls inside this field.
    appearance: Option<FieldAppearance>,
    /// Corner radius override inherited via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Arrangement of label, control, and supporting copy.
    layout: Option<FieldLayout>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let generated_id = use_hook(|| {
        let n = NEXT_FIELD_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-field-{n}")
    });
    let id = use_memo(use_reactive((&control_id,), move |(control_id,)| {
        control_id
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| generated_id.clone())
    }));
    let is_invalid = use_memo(use_reactive((&variant,), move |(variant,)| {
        invalid() || variant == FieldVariant::Invalid
    }));
    let descriptions = use_signal(Vec::<String>::new);

    use_context_provider(|| FieldContext {
        id,
        invalid: is_invalid,
        descriptions,
    });

    let invalid_now = is_invalid();
    let mut base = attributes!(div {
        class: if invalid_now { "v-field -invalid" } else { "v-field" },
        "data-slot": "field",
        "data-part": "root",
        "data-state": if invalid_now { "error" } else { "rest" },
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-layout": layout.map(FieldLayout::name),
    });
    base.extend(radius.map(ControlRadius::style));

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Associates a native [`Label`] with the enclosing [`Field`]'s control.
#[component]
pub fn FieldLabel(
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let field = try_use_context::<FieldContext>();
    let base = attributes!(label {
        "data-slot": "field-label",
        "data-part": "label",
        r#for: field.map(|f| (f.id)()),
    });
    rsx! {
        Label { attributes: merge(vec![base, attributes]), {children} }
    }
}

/// Attaches the enclosing [`Field`]'s ID, invalid state, and description IDs to a control.
///
/// Provide `r#as` to spread `slot.attributes` directly onto the native control element.
#[component]
pub fn FieldControl(
    /// Renders the control element with `slot.attributes` (`data-part="input"`, `id`,
    /// `aria-invalid`, and `aria-describedby`).
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let field = try_use_context::<FieldContext>();
    let id = field.map(|f| (f.id)());
    let invalid = field.is_some_and(|f| (f.invalid)());
    let described_by = field.and_then(|f| {
        let list = f.descriptions.read();
        (!list.is_empty()).then(|| list.join(" "))
    });
    let base = attributes!(div {
        "data-part": "input",
        id,
        aria_invalid: invalid.then_some("true"),
        aria_describedby: described_by,
    });
    let merged = merge(vec![base, attributes]);
    let children = children.unwrap_or_else(|| rsx! {});

    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Supporting copy for a [`Field`]. Registers its ID for `aria-describedby` while mounted.
#[component]
pub fn FieldDescription(
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let field = try_use_context::<FieldContext>();
    let supplied_id = attr_text(&attributes, "id");
    let generated_suffix = use_hook(|| {
        let n = NEXT_DESCRIPTION_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-field-desc-{n}")
    });
    let id = match supplied_id.clone() {
        Some(id) => id,
        None => {
            let prefix = field
                .map(|f| (f.id)())
                .unwrap_or_else(|| "field".to_string());
            format!("{prefix}-message-{generated_suffix}")
        }
    };

    let mut registered = use_hook(|| CopyValue::new(None::<String>));
    let effect_suffix = generated_suffix.clone();
    use_effect(use_reactive((&supplied_id,), move |(supplied,)| {
        let Some(mut field) = field else { return };
        let next = supplied.unwrap_or_else(|| format!("{}-message-{effect_suffix}", (field.id)()));
        let prev = registered.peek().clone();
        if prev.as_deref() == Some(next.as_str()) {
            return;
        }
        if let Some(prev) = prev {
            field.unregister(&prev);
        }
        field.register(next.clone());
        registered.set(Some(next));
    }));
    use_drop(move || {
        if let (Some(mut field), Some(prev)) = (field, registered.peek().clone()) {
            field.unregister(&prev);
        }
    });

    let base = attributes!(p {
        class: "v-help",
        "data-slot": "field-description",
        "data-part": "message",
        id,
    });
    rsx! {
        p { ..merge(vec![base, attributes]), {children} }
    }
}

/// Validation message for a [`Field`]. Wraps [`FieldDescription`] with `role="alert"`.
#[component]
pub fn FieldError(
    /// Optional validation messages deduplicated and joined with `" "` when `children` is omitted.
    errors: Option<Vec<String>>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(p { role: "alert" });
    let content = match children {
        Some(children) => children,
        None => {
            let text = errors
                .as_deref()
                .map(join_unique_errors)
                .unwrap_or_default();
            rsx! { "{text}" }
        }
    };
    rsx! {
        FieldDescription { attributes: merge(vec![base, attributes]), {content} }
    }
}

/// Groups related form fields with a [`FieldLegend`] and shared focus-fill motion.
#[component]
pub fn FieldSet(
    #[props(extends = GlobalAttributes, extends = fieldset)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = use_flow_group(FlowOptions::default());
    let base = attributes!(fieldset {
        "data-flow-fields": "",
        "data-slot": "field-set",
        onmounted: flow,
    });
    rsx! {
        fieldset { ..merge(vec![base, attributes]), {children} }
    }
}

/// Heading for a [`FieldSet`].
#[component]
pub fn FieldLegend(
    #[props(extends = GlobalAttributes, extends = legend)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(legend {
        class: "v-label",
        "data-slot": "field-legend",
    });
    rsx! {
        legend { ..merge(vec![base, attributes]), {children} }
    }
}

/// Arranges related [`Field`] elements with shared focus-fill motion.
#[component]
pub fn FieldGroup(
    /// Render as another element, receiving `slot.attributes` and `slot.children`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = use_flow_group(FlowOptions::default());
    let base = attributes!(div {
        "data-flow-fields": "",
        "data-slot": "field-group",
        onmounted: flow,
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

#[cfg(test)]
mod tests {
    use super::join_unique_errors;

    #[test]
    fn error_messages_are_deduplicated_and_filtered() {
        let errors = vec![
            String::new(),
            "Required.".into(),
            "Must be lowercase.".into(),
            "Required.".into(),
            String::new(),
        ];
        assert_eq!(join_unique_errors(&errors), "Required. Must be lowercase.");
    }
}
