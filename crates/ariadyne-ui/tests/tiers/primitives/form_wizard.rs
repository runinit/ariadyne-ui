//! Server-rendered markup and helper tests for the `form_wizard` workflow block.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::blocks::form_wizard::{
    FormErrorSummary, FormFieldError, FormWizardShell, ReviewRow, ReviewSummaryList, StepIndicator,
    WizardStep, field_error_for, wizard_step_progress,
};
use dioxus::prelude::*;

#[test]
fn step_indicator_and_progress_bar_mark_current_and_completed_steps() {
    let html = render(|| {
        rsx! {
            StepIndicator {
                steps: vec![
                    WizardStep::new("Contact").with_description("Name and email"),
                    WizardStep::new("Address"),
                    WizardStep::new("Review"),
                ],
                current_step: 1,
                aria_label: "Onboarding steps",
                progress_label: "Onboarding progress",
                nav_test_id: "steps-nav",
            }
            StepIndicator {
                steps: vec![WizardStep::new("Only")],
                current_step: 0,
                completed: true,
                show_progress: false,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Onboarding steps""#,
            r#"data-testid="steps-nav""#,
            "v-block-stepper",
            "v-block-step-pill",
            r#"aria-current="step""#,
            r#"data-complete="true""#,
            "Contact",
            "Address",
            "Review",
            r#"aria-label="Onboarding progress""#,
            r#"aria-valuenow="67""#,
        ],
    );
    assert_eq!(html.matches(r#"role="progressbar""#).count(), 1, "{html}");
}

#[test]
fn form_error_summary_omits_empty_and_renders_jump_links() {
    let empty_html = render(|| {
        rsx! {
            FormErrorSummary {
                errors: Vec::new(),
                id: "empty-summary",
            }
        }
    });
    assert_lacks(&empty_html, &["empty-summary", "v-block-error-summary"]);

    let html = render(|| {
        let focus_trigger = use_signal(|| 0u64);
        rsx! {
            FormErrorSummary {
                errors: vec![
                    FormFieldError::new("field-name", "Full name", "Enter your name."),
                    FormFieldError::new("field-email", "Email", "Enter a valid address."),
                ],
                id: "wizard-errors",
                title: "Check highlighted fields",
                focus_trigger,
                "data-testid": "error-summary",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="wizard-errors""#,
            r#"tabindex="-1""#,
            r#"data-testid="error-summary""#,
            "v-block-error-summary",
            "Check highlighted fields",
            "v-block-error-links",
            "v-block-error-link",
            "Full name: Enter your name.",
            "Email: Enter a valid address.",
        ],
    );
}

#[test]
fn review_summary_list_and_wizard_shell_switch_next_and_submit() {
    let html = render(|| {
        let steps = vec![WizardStep::new("Details"), WizardStep::new("Confirm")];
        rsx! {
            ReviewSummaryList {
                rows: vec![
                    ReviewRow::new("Owner", "Ada Lovelace"),
                    ReviewRow::new("Workspace", "Analytical"),
                ],
            }
            FormWizardShell {
                steps: steps.clone(),
                current_step: 0,
                test_id_prefix: "step0",
                div { "Step zero body" }
            }
            FormWizardShell {
                steps: steps.clone(),
                current_step: 1,
                test_id_prefix: "step1",
                div { "Step one body" }
            }
            FormWizardShell {
                steps,
                current_step: 1,
                completed: true,
                test_id_prefix: "done",
                div { "Submitted" }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-review-list",
            "Owner",
            "Ada Lovelace",
            "Workspace",
            "Analytical",
            r#"data-testid="step0-step-indicator""#,
            r#"data-testid="step0-back""#,
            r#"data-testid="step0-next""#,
            "Step zero body",
            r#"data-testid="step1-submit""#,
            "Step one body",
            "Submitted",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-testid="step0-submit""#,
            r#"data-testid="step1-next""#,
            r#"data-testid="done-next""#,
            r#"data-testid="done-submit""#,
        ],
    );
}

#[test]
fn wizard_helpers_bound_progress_and_lookup_errors() {
    let errors = [
        FormFieldError::new("a", "Field A", "First error"),
        FormFieldError::new("a", "Field A", "Second error"),
    ];
    assert_eq!(field_error_for(&errors, "a"), Some("First error"));
    assert_eq!(field_error_for(&errors, "missing"), None);
    assert_eq!(wizard_step_progress(0, 4, false), 25.0);
    assert_eq!(wizard_step_progress(3, 4, false), 100.0);
    assert_eq!(wizard_step_progress(0, 4, true), 100.0);
    assert_eq!(wizard_step_progress(0, 0, false), 100.0);
}
