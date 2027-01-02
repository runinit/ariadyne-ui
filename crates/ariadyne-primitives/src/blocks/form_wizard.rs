//! Accessible multi-step form shell, step indicator, jump-to-field error summary, and review
//! summary list keeping caller drafts above transient step panels.

use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{FlowKind, FlowOptions, MorphCategory, use_flow_group, use_morph},
    surface::SurfaceStyle,
    ui::{
        Alert, AlertBody, AlertDescription, AlertTitle, AlertVariant, Button, ButtonSize,
        ButtonType, ButtonVariant, Progress, ProgressSize,
    },
};
use dioxus::prelude::*;

#[component]
fn StepPill(idx: usize, label: String, current: bool, complete: bool) -> Element {
    let morph = use_morph(MorphCategory::Pills);
    rsx! {
        li {
            class: "v-block-step-pill",
            aria_current: current.then_some("step"),
            "data-complete": complete.then_some("true"),
            onmounted: move |event: MountedEvent| morph.call(event),
            span { class: "v-block-tabular", "{idx + 1}." }
            span { "{label}" }
        }
    }
}

/// Metadata for a single step in a [`FormWizardShell`] or [`StepIndicator`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WizardStep {
    /// Short label shown in the stepper indicator.
    pub label: String,
    /// Optional description for accessibility or summaries.
    pub description: Option<String>,
}

impl WizardStep {
    /// Creates a step with a short display label.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
        }
    }

    /// Attaches an optional step description.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Validation failure mapped to a concrete DOM `id` for jump-to-field focus links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormFieldError {
    /// DOM `id` of the invalid control.
    pub field_id: String,
    /// Human-readable field label shown in the summary link.
    pub label: String,
    /// Actionable validation error message.
    pub message: String,
}

impl FormFieldError {
    /// Creates a validation error pointing at `field_id`.
    #[must_use]
    pub fn new(
        field_id: impl Into<String>,
        label: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            field_id: field_id.into(),
            label: label.into(),
            message: message.into(),
        }
    }
}

/// Label/value row rendered inside [`ReviewSummaryList`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewRow {
    /// Term label (`<dt>`).
    pub label: String,
    /// Display value (`<dd>`).
    pub value: String,
}

impl ReviewRow {
    /// Creates a review summary row.
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// Computes step completion percentage (`0.0..=100.0`).
#[must_use]
pub fn wizard_step_progress(current_step: usize, total_steps: usize, completed: bool) -> f64 {
    if completed || total_steps == 0 || current_step + 1 >= total_steps {
        return 100.0;
    }
    ((current_step + 1) as f64 / total_steps as f64 * 100.0).round()
}

/// Looks up the first validation error message matching `field_id`.
#[must_use]
pub fn field_error_for<'a>(errors: &'a [FormFieldError], field_id: &str) -> Option<&'a str> {
    errors
        .iter()
        .find(|err| err.field_id == field_id)
        .map(|err| err.message.as_str())
}

/// Accessible ordered step indicator with optional progress bar.
#[component]
pub fn StepIndicator(
    /// Ordered wizard step metadata.
    steps: Vec<WizardStep>,
    /// Zero-based active step index.
    current_step: usize,
    /// Marks every step complete when `true`.
    #[props(default)]
    completed: bool,
    /// Renders a progress bar beneath the step pills when `true`.
    #[props(default = true)]
    show_progress: bool,
    /// Accessible label for the `<nav>` landmark.
    #[props(default = "Form progress".to_string(), into)]
    aria_label: String,
    /// Accessible label for the progress bar.
    #[props(default = "Step progress".to_string(), into)]
    progress_label: String,
    /// Optional `data-testid` on the `<nav>` element.
    #[props(default, into)]
    nav_test_id: Option<String>,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
) -> Element {
    let flow = use_flow_group(FlowOptions {
        kind: Some(FlowKind::Pill),
        items: Some(".v-block-step-pill"),
        active: Some(r#"[aria-current="step"]"#),
    });
    let progress = wizard_step_progress(current_step, steps.len(), completed);

    let base = attributes!(nav {
        aria_label: aria_label,
        "data-testid": nav_test_id,
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        nav { ..merged,
            ol {
                class: "v-block-stepper",
                "data-flow-group": "",
                onmounted: move |event: MountedEvent| flow.call(event),
                for (idx, step) in steps.iter().enumerate() {
                    StepPill {
                        key: "{idx}",
                        idx,
                        label: step.label.clone(),
                        current: idx == current_step,
                        complete: idx < current_step || completed,
                    }
                }
            }
        }
        if show_progress {
            Progress {
                value: Some(progress),
                max: 100.0,
                size: ProgressSize::Sm,
                aria_label: progress_label,
            }
        }
    }
}

/// Focusable error summary alert with jump-to-field anchor buttons.
#[component]
pub fn FormErrorSummary(
    /// Active field errors in form order.
    errors: Vec<FormFieldError>,
    /// DOM `id` placed on the alert container.
    #[props(default = "ariadyne-form-error-summary".to_string(), into)]
    id: String,
    /// Alert heading.
    #[props(default = "Please fix the highlighted fields".to_string(), into)]
    title: String,
    /// Increment to move keyboard focus to the summary alert.
    #[props(default)]
    focus_trigger: ReadSignal<u64>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let has_errors = !errors.is_empty();
    let focus_id = id.clone();
    use_effect(move || {
        if focus_trigger() > 0 && has_errors {
            super::focus_element_by_id(&focus_id, true);
        }
    });
    if errors.is_empty() {
        return rsx! {};
    }

    let base = attributes!(div {
        class: "v-block-error-summary",
        id: id,
        tabindex: "-1",
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        Alert {
            variant: AlertVariant::Danger,
            attributes: merged,
            AlertBody {
                AlertTitle { "{title}" }
                AlertDescription {
                    ul { class: "v-block-error-links",
                        for err in errors.iter() {
                            {
                                let target_id = err.field_id.clone();
                                rsx! {
                                    li { key: "{err.field_id}",
                                        Button {
                                            r#type: ButtonType::Button,
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            class: "v-block-error-link",
                                            onclick: move |_| super::focus_element_by_id(&target_id, true),
                                            "{err.label}: {err.message}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Definition-list summary grid used on wizard review steps.
#[component]
pub fn ReviewSummaryList(
    /// Ordered label/value rows.
    rows: Vec<ReviewRow>,
    #[props(extends = GlobalAttributes, extends = dl)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(dl {
        class: "v-block-review-list"
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        dl { ..merged,
            for (idx, row) in rows.iter().enumerate() {
                div { key: "{idx}",
                    dt { "{row.label}" }
                    dd { "{row.value}" }
                }
            }
        }
    }
}

/// Composable multi-step wizard shell owning navigation chrome while callers own draft state.
#[component]
pub fn FormWizardShell(
    /// Ordered wizard step metadata.
    steps: Vec<WizardStep>,
    /// Zero-based active step index.
    current_step: usize,
    /// When `true`, marks all steps complete and hides Back/Next/Submit actions.
    #[props(default)]
    completed: bool,
    /// Active validation errors displayed in the jump-to-field error summary.
    #[props(default)]
    errors: Vec<FormFieldError>,
    /// DOM `id` placed on the error summary alert.
    #[props(default = "ariadyne-wizard-error-summary".to_string(), into)]
    error_summary_id: String,
    /// Increment to move keyboard focus to the error summary alert.
    #[props(default)]
    focus_summary_tick: ReadSignal<u64>,
    /// Explicit override disabling the Back button.
    #[props(default)]
    back_disabled: Option<bool>,
    /// Label for the Back button.
    #[props(default = "Back".to_string(), into)]
    back_label: String,
    /// Label for the Next button.
    #[props(default = "Next step".to_string(), into)]
    next_label: String,
    /// Label for the final Submit button.
    #[props(default = "Submit".to_string(), into)]
    submit_label: String,
    /// Called when the Back button is activated.
    #[props(default)]
    on_back: Option<Callback<()>>,
    /// Called when the Next button is activated.
    #[props(default)]
    on_next: Option<Callback<()>>,
    /// Called when the Submit button is activated on the final step.
    #[props(default)]
    on_submit: Option<Callback<()>>,
    /// Optional [`SurfaceStyle`] applied to the primary Next/Submit button.
    #[props(default)]
    primary_surface: Option<SurfaceStyle>,
    /// Optional `data-testid` prefix (`{prefix}-step-indicator`, `{prefix}-error-summary`, etc.).
    #[props(default, into)]
    test_id_prefix: Option<String>,
    /// Optional custom footer slot replacing default Back/Next/Submit buttons.
    #[props(default)]
    footer: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let prefix = test_id_prefix.as_deref();
    let base = attributes!(div {
        class: "v-block-stack"
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        div { ..merged,
            StepIndicator {
                steps: steps.clone(),
                current_step,
                completed,
                nav_test_id: prefix.map(|prefix| format!("{prefix}-step-indicator")),
            }
            FormErrorSummary {
                errors: errors.clone(),
                id: error_summary_id,
                focus_trigger: focus_summary_tick,
                "data-testid": prefix.map(|prefix| format!("{prefix}-error-summary")),
            }
            {children}
            if !completed {
                if let Some(footer) = footer {
                    {footer}
                } else {
                    div { class: "v-block-row-between",
                        Button {
                            r#type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            disabled: back_disabled.unwrap_or(current_step == 0),
                            "data-testid": prefix.map(|prefix| format!("{prefix}-back")),
                            onclick: move |_| {
                                if let Some(callback) = on_back {
                                    callback.call(());
                                }
                            },
                            "{back_label}"
                        }
                        if current_step + 1 < steps.len() {
                            Button {
                                r#type: ButtonType::Button,
                                variant: ButtonVariant::Accent,
                                surface: primary_surface,
                                "data-testid": prefix.map(|prefix| format!("{prefix}-next")),
                                onclick: move |_| {
                                    if let Some(callback) = on_next {
                                        callback.call(());
                                    }
                                },
                                "{next_label}"
                            }
                        } else {
                            Button {
                                r#type: ButtonType::Button,
                                variant: ButtonVariant::Accent,
                                surface: primary_surface,
                                "data-testid": prefix.map(|prefix| format!("{prefix}-submit")),
                                onclick: move |_| {
                                    if let Some(callback) = on_submit {
                                        callback.call(());
                                    }
                                },
                                "{submit_label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wizard_step_and_review_row_constructors_preserve_metadata() {
        let step = WizardStep::new("Contact");
        assert_eq!(step.label, "Contact");
        assert_eq!(step.description, None);

        let described = step.with_description("Who should we contact?");
        assert_eq!(described.label, "Contact");
        assert_eq!(
            described.description.as_deref(),
            Some("Who should we contact?")
        );

        let row = ReviewRow::new("Email address", "ada@example.com");
        assert_eq!(row.label, "Email address");
        assert_eq!(row.value, "ada@example.com");
    }

    #[test]
    fn form_field_errors_and_lookup_return_first_match() {
        let errors = vec![
            FormFieldError::new("wf-name", "Full name", "Enter your full name."),
            FormFieldError::new("wf-email", "Email", "Enter a valid email."),
            FormFieldError::new("wf-email", "Email", "Duplicate entry."),
        ];
        assert_eq!(
            field_error_for(&errors, "wf-name"),
            Some("Enter your full name.")
        );
        assert_eq!(
            field_error_for(&errors, "wf-email"),
            Some("Enter a valid email.")
        );
        assert_eq!(field_error_for(&errors, "wf-missing"), None);
        assert_eq!(field_error_for(&[], "wf-name"), None);

        let error = FormFieldError::new("id", "Label", "Message");
        assert_eq!(error.field_id, "id");
        assert_eq!(error.label, "Label");
        assert_eq!(error.message, "Message");
    }

    #[test]
    fn wizard_step_progress_computes_bounded_percentages() {
        assert_eq!(wizard_step_progress(0, 3, false), 33.0);
        assert_eq!(wizard_step_progress(1, 3, false), 67.0);
        assert_eq!(wizard_step_progress(2, 3, false), 100.0);
        assert_eq!(wizard_step_progress(0, 3, true), 100.0);
        assert_eq!(wizard_step_progress(0, 0, false), 100.0);
        assert_eq!(wizard_step_progress(0, 4, false), 25.0);
        assert_eq!(wizard_step_progress(1, 4, false), 50.0);
        assert_eq!(wizard_step_progress(2, 4, false), 75.0);
        assert_eq!(wizard_step_progress(3, 4, false), 100.0);
    }

    #[test]
    fn mounted_step_indicator_updates_progress_on_navigation() {
        static STEP: GlobalSignal<usize> = Signal::global(|| 0);
        let mut dom = VirtualDom::new(|| {
            rsx! {
                StepIndicator {
                    steps: vec![WizardStep::new("Contact"), WizardStep::new("Address"), WizardStep::new("Review")],
                    current_step: STEP(),
                }
            }
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains(r#"aria-valuenow="33""#));
        for (step, percent) in [(1, 67), (2, 100)] {
            dom.in_runtime(|| STEP.signal().set(step));
            // Flush StepIndicator diff (which updates Progress's owned ReadSignal) and Progress rerun.
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
            let html = dioxus_ssr::render(&dom);
            assert!(
                html.contains(&format!(r#"aria-valuenow="{percent}""#)),
                "{html}"
            );
        }
    }

    #[test]
    fn wizard_components_render_accessible_markup_and_prefixed_controls() {
        let mut dom = VirtualDom::new(|| {
            let focus_trigger = use_signal(|| 0u64);
            rsx! {
                StepIndicator {
                    steps: vec![WizardStep::new("Contact"), WizardStep::new("Review")],
                    current_step: 1,
                    aria_label: "Wizard",
                    progress_label: "Step progress",
                    nav_test_id: Some("steps".to_string()),
                }
                FormErrorSummary {
                    errors: vec![FormFieldError::new("field-a", "Name", "Required")],
                    id: "summary-id",
                    title: "Fix the form",
                    focus_trigger,
                    "data-testid": "summary",
                }
                ReviewSummaryList {
                    rows: vec![ReviewRow::new("Email", "ada@example.com")],
                }
                FormWizardShell {
                    steps: vec![WizardStep::new("One"), WizardStep::new("Two")],
                    current_step: 1,
                    errors: vec![],
                    error_summary_id: "shell-summary",
                    focus_summary_tick: focus_trigger,
                    test_id_prefix: "wiz",
                    "Body"
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            "v-block-stepper",
            "v-block-step-pill",
            "aria-current=\"step\"",
            "data-complete=\"true\"",
            "data-testid=\"steps\"",
            "aria-label=\"Wizard\"",
            "id=\"summary-id\"",
            "tabindex=\"-1\"",
            "v-block-error-summary",
            "data-testid=\"summary\"",
            "v-block-error-links",
            "v-block-error-link",
            "Name: Required",
            "v-block-review-list",
            "ada@example.com",
            "data-testid=\"wiz-step-indicator\"",
            "data-testid=\"wiz-submit\"",
            "v-block-row-between",
            "Body",
        ] {
            assert!(html.contains(part), "missing {part} in {html}");
        }
        assert!(!html.contains("data-testid=\"wiz-next\""));
    }
}
