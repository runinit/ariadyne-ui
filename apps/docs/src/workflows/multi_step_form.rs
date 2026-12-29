//! Multi-step form reference workflow exercising state preservation, step validation, and live presentation switches.

use ariadyne_ui::{
    blocks::form_wizard::{
        FormFieldError, FormWizardShell, ReviewRow, ReviewSummaryList, WizardStep, field_error_for,
    },
    surface::SurfaceStyle,
    ui::{
        Alert, AlertActions, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant,
        Button, ButtonSize, ButtonVariant, CalendarDate, CalendarSelection, Card, CardContent,
        CardDescription, CardHeader, CardTitle, Checkbox, CheckboxState, DatePicker, Field,
        FieldDescription, FieldLabel, Icon, Input, Select, SelectContent, SelectItem,
        SelectTrigger, SelectValue, format_date_default, icons,
    },
};
use dioxus::prelude::*;

/// Ordered labels for the three wizard steps.
pub(crate) const STEP_LABELS: [&str; 3] = ["Contact", "Address & Schedule", "Review & Confirm"];

/// Persistent multi-step form draft owned above transient step panels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FormDraft {
    /// Applicant full name (Step 0).
    pub full_name: String,
    /// Applicant email address (Step 0).
    pub email: String,
    /// Selected team role key (Step 0).
    pub role: String,
    /// Street address line (Step 1).
    pub street: String,
    /// City name (Step 1).
    pub city: String,
    /// Selected region key (Step 1).
    pub region: String,
    /// Optional preferred start date (Step 1).
    pub start_date: Option<CalendarDate>,
    /// Whether optional onboarding notes are expanded (Step 1).
    pub include_onboarding: bool,
    /// Optional onboarding kickoff notes preserved across toggles and steps (Step 1).
    pub notes: String,
    /// Final confirmation checkbox state (Step 2).
    pub confirmed: bool,
}

impl Default for FormDraft {
    fn default() -> Self {
        Self {
            full_name: String::new(),
            email: String::new(),
            role: "engineering".to_string(),
            street: String::new(),
            city: String::new(),
            region: "us".to_string(),
            start_date: None,
            include_onboarding: false,
            notes: String::new(),
            confirmed: false,
        }
    }
}

/// Maps a stored team role value to its human-readable label.
pub(crate) fn role_label(value: &str) -> &'static str {
    match value {
        "engineering" => "Engineering",
        "design" => "Design",
        "operations" => "Operations",
        "product" => "Product",
        _ => "Not selected",
    }
}

/// Maps a stored region value to its human-readable label.
pub(crate) fn region_label(value: &str) -> &'static str {
    match value {
        "us" => "United States",
        "eu" => "European Union",
        "uk" => "United Kingdom",
        "apac" => "Asia-Pacific",
        _ => "Not selected",
    }
}

/// Returns whether `email` contains no whitespace, one `@`, and a non-edge `.` after `@`.
fn is_valid_email(email: &str) -> bool {
    if email.is_empty() || email.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
}

/// Validates the given step (`0`, `1`, or `2`) against `draft`.
pub(crate) fn validate_step(step: usize, draft: &FormDraft) -> Vec<FormFieldError> {
    let mut errors = Vec::new();
    match step {
        0 => {
            if draft.full_name.trim().is_empty() {
                errors.push(FormFieldError::new(
                    "wf-msf-name",
                    "Full name",
                    "Enter your full name.",
                ));
            }
            if !is_valid_email(&draft.email) {
                errors.push(FormFieldError::new(
                    "wf-msf-email",
                    "Email address",
                    "Enter a valid email address.",
                ));
            }
            if draft.role.trim().is_empty() {
                errors.push(FormFieldError::new(
                    "wf-msf-role",
                    "Team role",
                    "Select a team role.",
                ));
            }
        }
        1 => {
            if draft.street.trim().is_empty() {
                errors.push(FormFieldError::new(
                    "wf-msf-street",
                    "Street address",
                    "Enter a street address.",
                ));
            }
            if draft.city.trim().is_empty() {
                errors.push(FormFieldError::new("wf-msf-city", "City", "Enter a city."));
            }
            if draft.region.trim().is_empty() {
                errors.push(FormFieldError::new(
                    "wf-msf-region",
                    "Region",
                    "Select a region.",
                ));
            }
        }
        2 => {
            errors.extend(validate_step(0, draft));
            errors.extend(validate_step(1, draft));
            if !draft.confirmed {
                errors.push(FormFieldError::new(
                    "wf-msf-confirm",
                    "Confirmation",
                    "Confirm your details before submitting.",
                ));
            }
        }
        _ => {}
    }
    errors
}

/// Invalidates review confirmation when returning to an editable step.
pub(crate) fn navigate_back_to_step(
    draft: &mut FormDraft,
    current_step: usize,
    target_step: usize,
) -> usize {
    if current_step == 2 && target_step < 2 {
        draft.confirmed = false;
    }
    target_step
}

/// Renders the Multi-step form reference workflow with step validation and state preservation.
#[component]
pub(crate) fn MultiStepFormWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut draft = use_signal(FormDraft::default);
    let mut step = use_signal(|| 0usize);
    let mut errors = use_signal(Vec::<FormFieldError>::new);
    let mut submitted = use_signal(|| false);
    let mut focus_summary_tick = use_signal(|| 0u64);

    let edit_step = use_callback(move |target: usize| {
        errors.set(Vec::new());
        let current = *step.peek();
        step.set(navigate_back_to_step(&mut draft.write(), current, target));
    });
    let on_back = use_callback(move |()| {
        let target = step.peek().saturating_sub(1);
        edit_step.call(target);
    });
    let on_next = use_callback(move |()| {
        let current = *step.peek();
        let next_errors = validate_step(current, &draft.read());
        if next_errors.is_empty() {
            errors.set(Vec::new());
            step.set((current + 1).min(2));
        } else {
            errors.set(next_errors);
            focus_summary_tick += 1;
        }
    });
    let on_submit = use_callback(move |()| {
        let next_errors = validate_step(2, &draft.read());
        if next_errors.is_empty() {
            errors.set(Vec::new());
            submitted.set(true);
        } else {
            errors.set(next_errors);
            focus_summary_tick += 1;
        }
    });

    let current_step = step();
    let is_submitted = submitted();
    let current_errors = errors();
    let current_draft = draft.read().clone();
    let current_role = current_draft.role.clone();
    let current_region = current_draft.region.clone();
    let include_onboarding = current_draft.include_onboarding;
    let wizard_steps = STEP_LABELS
        .iter()
        .map(|label| WizardStep::new(*label))
        .collect::<Vec<_>>();

    let name_error = field_error_for(&current_errors, "wf-msf-name");
    let email_error = field_error_for(&current_errors, "wf-msf-email");
    let role_error = field_error_for(&current_errors, "wf-msf-role");
    let street_error = field_error_for(&current_errors, "wf-msf-street");
    let city_error = field_error_for(&current_errors, "wf-msf-city");
    let region_error = field_error_for(&current_errors, "wf-msf-region");
    let confirm_error = field_error_for(&current_errors, "wf-msf-confirm");

    let start_date_summary = current_draft
        .start_date
        .map(format_date_default)
        .unwrap_or_else(|| "Not scheduled".to_string());
    let notes_summary = if current_draft.include_onboarding {
        if current_draft.notes.trim().is_empty() {
            "Enabled (no notes added)".to_string()
        } else {
            current_draft.notes.clone()
        }
    } else {
        "Not requested".to_string()
    };
    let review_rows = vec![
        ReviewRow::new("Full name", current_draft.full_name.clone()),
        ReviewRow::new("Email address", current_draft.email.clone()),
        ReviewRow::new("Team role", role_label(&current_draft.role)),
        ReviewRow::new("Street address", current_draft.street.clone()),
        ReviewRow::new("City", current_draft.city.clone()),
        ReviewRow::new("Region", region_label(&current_draft.region)),
        ReviewRow::new("Start date", start_date_summary),
        ReviewRow::new("Onboarding notes", notes_summary),
    ];
    let primary_surface = cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0));
    let confirm_checked = if current_draft.confirmed {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    };
    let onboarding_checked = if include_onboarding {
        CheckboxState::Checked
    } else {
        CheckboxState::Unchecked
    };

    rsx! {
        FormWizardShell {
            steps: wizard_steps,
            current_step,
            completed: is_submitted,
            errors: current_errors.clone(),
            error_summary_id: "wf-msf-error-summary",
            focus_summary_tick,
            on_back: Some(on_back),
            on_next: Some(on_next),
            on_submit: Some(on_submit),
            primary_surface,
            test_id_prefix: "msf",
            if is_submitted {
                Alert {
                    variant: AlertVariant::Ok,
                    role: "status",
                    "data-testid": "msf-submitted-banner",
                    AlertIcon { Icon { icon: icons::CHECK } }
                    AlertBody {
                        AlertTitle { "Workspace request submitted" }
                        AlertDescription {
                            "Onboarding details were recorded for {current_draft.full_name} ({current_draft.email})."
                        }
                        AlertActions {
                            Button {
                                "data-testid": "msf-reset",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    draft.set(FormDraft::default());
                                    step.set(0);
                                    errors.set(Vec::new());
                                    submitted.set(false);
                                },
                                "Start over"
                            }
                        }
                    }
                }
            } else if current_step == 0 {
                Card { class: "wf-card",
                    CardHeader {
                        CardTitle { "Contact details" }
                        CardDescription { "Step 1 of 3 · Tell us who will administer this workspace." }
                    }
                    CardContent { class: "wf-stack",
                        Field {
                            control_id: "wf-msf-name",
                            invalid: name_error.is_some(),
                            FieldLabel { "Full name" }
                            Input {
                                id: "wf-msf-name",
                                "data-testid": "msf-name",
                                autocomplete: "name",
                                placeholder: "Ada Lovelace",
                                aria_invalid: name_error.is_some().then_some("true"),
                                value: current_draft.full_name.clone(),
                                oninput: move |event: FormEvent| {
                                    draft.write().full_name = event.value();
                                    if !errors.peek().is_empty() {
                                        errors.set(validate_step(0, &draft.read()));
                                    }
                                },
                            }
                            if let Some(msg) = name_error {
                                p { class: "wf-inline-error", "{msg}" }
                            }
                        }

                        div { class: "wf-form-grid",
                            Field {
                                control_id: "wf-msf-email",
                                invalid: email_error.is_some(),
                                FieldLabel { "Email address" }
                                Input {
                                    id: "wf-msf-email",
                                    "data-testid": "msf-email",
                                    r#type: "email",
                                    autocomplete: "email",
                                    placeholder: "ada@example.com",
                                    aria_invalid: email_error.is_some().then_some("true"),
                                    value: current_draft.email.clone(),
                                    oninput: move |event: FormEvent| {
                                        draft.write().email = event.value();
                                        if !errors.peek().is_empty() {
                                            errors.set(validate_step(0, &draft.read()));
                                        }
                                    },
                                }
                                if let Some(msg) = email_error {
                                    p { class: "wf-inline-error", "{msg}" }
                                }
                            }

                            Field {
                                control_id: "wf-msf-role",
                                invalid: role_error.is_some(),
                                FieldLabel { "Team role" }
                                Select {
                                    value: Some(current_role.clone()),
                                    on_value_change: move |next: Option<String>| {
                                        draft.write().role = next.unwrap_or_default();
                                        if !errors.peek().is_empty() {
                                            errors.set(validate_step(0, &draft.read()));
                                        }
                                    },
                                    SelectTrigger {
                                        id: "wf-msf-role",
                                        "data-testid": "msf-role-trigger",
                                        aria_invalid: role_error.is_some().then_some("true"),
                                        SelectValue {
                                            placeholder: "Select role",
                                            "{role_label(&current_role)}"
                                        }
                                    }
                                    SelectContent {
                                        SelectItem { value: "engineering", "Engineering" }
                                        SelectItem { value: "design", "Design" }
                                        SelectItem { value: "operations", "Operations" }
                                        SelectItem { value: "product", "Product" }
                                    }
                                }
                                if let Some(msg) = role_error {
                                    p { class: "wf-inline-error", "{msg}" }
                                }
                            }
                        }
                    }
                }
            } else if current_step == 1 {
                Card { class: "wf-card",
                    CardHeader {
                        CardTitle { "Address & schedule" }
                        CardDescription { "Step 2 of 3 · Provide an office address and optional kickoff date." }
                    }
                    CardContent { class: "wf-stack",
                        div { class: "wf-form-grid",
                            Field {
                                control_id: "wf-msf-street",
                                invalid: street_error.is_some(),
                                FieldLabel { "Street address" }
                                Input {
                                    id: "wf-msf-street",
                                    "data-testid": "msf-street",
                                    autocomplete: "street-address",
                                    placeholder: "1450 Market St",
                                    aria_invalid: street_error.is_some().then_some("true"),
                                    value: current_draft.street.clone(),
                                    oninput: move |event: FormEvent| {
                                        draft.write().street = event.value();
                                        if !errors.peek().is_empty() {
                                            errors.set(validate_step(1, &draft.read()));
                                        }
                                    },
                                }
                                if let Some(msg) = street_error {
                                    p { class: "wf-inline-error", "{msg}" }
                                }
                            }

                            Field {
                                control_id: "wf-msf-city",
                                invalid: city_error.is_some(),
                                FieldLabel { "City" }
                                Input {
                                    id: "wf-msf-city",
                                    "data-testid": "msf-city",
                                    autocomplete: "address-level2",
                                    placeholder: "San Francisco",
                                    aria_invalid: city_error.is_some().then_some("true"),
                                    value: current_draft.city.clone(),
                                    oninput: move |event: FormEvent| {
                                        draft.write().city = event.value();
                                        if !errors.peek().is_empty() {
                                            errors.set(validate_step(1, &draft.read()));
                                        }
                                    },
                                }
                                if let Some(msg) = city_error {
                                    p { class: "wf-inline-error", "{msg}" }
                                }
                            }
                        }

                        div { class: "wf-form-grid",
                            Field {
                                control_id: "wf-msf-region",
                                invalid: region_error.is_some(),
                                FieldLabel { "Region" }
                                Select {
                                    value: Some(current_region.clone()),
                                    on_value_change: move |next: Option<String>| {
                                        draft.write().region = next.unwrap_or_default();
                                        if !errors.peek().is_empty() {
                                            errors.set(validate_step(1, &draft.read()));
                                        }
                                    },
                                    SelectTrigger {
                                        id: "wf-msf-region",
                                        "data-testid": "msf-region-trigger",
                                        aria_invalid: region_error.is_some().then_some("true"),
                                        SelectValue {
                                            placeholder: "Select region",
                                            "{region_label(&current_region)}"
                                        }
                                    }
                                    SelectContent {
                                        SelectItem { value: "us", "United States" }
                                        SelectItem { value: "eu", "European Union" }
                                        SelectItem { value: "uk", "United Kingdom" }
                                        SelectItem { value: "apac", "Asia-Pacific" }
                                    }
                                }
                                if let Some(msg) = region_error {
                                    p { class: "wf-inline-error", "{msg}" }
                                }
                            }

                            Field {
                                control_id: "wf-msf-start-date",
                                FieldLabel { "Preferred start date" }
                                DatePicker {
                                    selection: CalendarSelection::Single(current_draft.start_date),
                                    on_selection_change: move |next: CalendarSelection| {
                                        draft.write().start_date = next.as_single();
                                    },
                                    placeholder: Some("Optional start date".to_string()),
                                    trigger_attributes: vec![Attribute::new(
                                        "id",
                                        "wf-msf-start-date",
                                        None,
                                        false,
                                    )],
                                    "data-testid": "msf-date-picker",
                                }
                                FieldDescription { "Optional — leave blank if your rollout window is flexible." }
                            }
                        }

                        Checkbox {
                            "data-testid": "msf-optional-toggle",
                            checked: onboarding_checked,
                            on_checked_change: move |next| {
                                draft.write().include_onboarding = next == CheckboxState::Checked;
                            },
                            "Add optional onboarding notes"
                        }

                        if include_onboarding {
                            Field {
                                control_id: "wf-msf-notes",
                                FieldLabel { "Onboarding notes" }
                                Input {
                                    id: "wf-msf-notes",
                                    "data-testid": "msf-notes",
                                    placeholder: "Optional kickoff notes...",
                                    value: current_draft.notes.clone(),
                                    oninput: move |event: FormEvent| {
                                        draft.write().notes = event.value();
                                    },
                                }
                            }
                        }
                    }
                }
            } else {
                Card {
                    class: "wf-card",
                    "data-testid": "msf-review-summary",
                    CardHeader { class: "wf-row-between",
                        CardTitle { "Review & confirm" }
                        div { class: "wf-row",
                            Button {
                                "data-testid": "msf-jump-step-0",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| edit_step.call(0),
                                "Edit contact"
                            }
                            Button {
                                "data-testid": "msf-jump-step-1",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| edit_step.call(1),
                                "Edit address"
                            }
                        }
                    }
                    CardContent { class: "wf-stack",
                        ReviewSummaryList { rows: review_rows }

                        Checkbox {
                            id: "wf-msf-confirm",
                            "data-testid": "msf-confirm-checkbox",
                            aria_invalid: confirm_error.is_some().then_some("true"),
                            checked: confirm_checked,
                            on_checked_change: move |next| {
                                draft.write().confirmed = next == CheckboxState::Checked;
                                if !errors.peek().is_empty() {
                                    errors.set(validate_step(2, &draft.read()));
                                }
                            },
                            "I confirm these workspace details are accurate"
                        }
                        if let Some(msg) = confirm_error {
                            p { class: "wf-inline-error", "{msg}" }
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
    fn validate_step_checks_required_fields_and_allows_optional_step1_fields() {
        let mut draft = FormDraft::default();

        let step0_errors = validate_step(0, &draft);
        assert_eq!(step0_errors.len(), 2);
        assert_eq!(step0_errors[0].field_id, "wf-msf-name");
        assert_eq!(step0_errors[1].field_id, "wf-msf-email");

        draft.role.clear();
        let step0_all_errors = validate_step(0, &draft);
        assert_eq!(step0_all_errors.len(), 3);
        assert_eq!(step0_all_errors[2].field_id, "wf-msf-role");

        draft.full_name = "Ada Lovelace".to_string();
        draft.email = "invalid email@example.com".to_string();
        draft.role = "engineering".to_string();
        assert_eq!(validate_step(0, &draft)[0].field_id, "wf-msf-email");

        draft.email = "ada@example".to_string();
        assert_eq!(validate_step(0, &draft)[0].field_id, "wf-msf-email");

        draft.email = "ada@example.com".to_string();
        assert!(validate_step(0, &draft).is_empty());

        let step1_errors = validate_step(1, &draft);
        assert_eq!(step1_errors.len(), 2);
        assert_eq!(step1_errors[0].field_id, "wf-msf-street");
        assert_eq!(step1_errors[1].field_id, "wf-msf-city");

        draft.region.clear();
        assert_eq!(validate_step(1, &draft)[2].field_id, "wf-msf-region");

        // Optional start_date and notes remain None / empty and must not block advancement.
        draft.street = "1450 Market St".to_string();
        draft.city = "San Francisco".to_string();
        draft.region = "us".to_string();
        assert!(draft.start_date.is_none());
        assert!(draft.notes.is_empty());
        assert!(validate_step(1, &draft).is_empty());

        let step2_errors = validate_step(2, &draft);
        assert_eq!(step2_errors.len(), 1);
        assert_eq!(step2_errors[0].field_id, "wf-msf-confirm");

        draft.confirmed = true;
        assert!(validate_step(2, &draft).is_empty());
        assert_eq!(
            field_error_for(&validate_step(2, &draft), "wf-msf-confirm"),
            None
        );
    }

    #[test]
    fn back_forward_and_jump_edit_preserve_draft_values_and_notes() {
        let mut draft = FormDraft {
            full_name: "Grace Hopper".to_string(),
            email: "grace@navy.mil".to_string(),
            role: "operations".to_string(),
            ..Default::default()
        };
        assert!(validate_step(0, &draft).is_empty());

        // Step 1: populate address, optional date, and onboarding notes.
        draft.street = "100 Harbor Way".to_string();
        draft.city = "Arlington".to_string();
        draft.region = "us".to_string();
        draft.start_date = CalendarDate::new(2026, 9, 15);
        draft.include_onboarding = true;
        draft.notes = "Need badge access by 9am".to_string();
        assert!(validate_step(1, &draft).is_empty());

        // Failing step 2 validation must not clear earlier fields.
        let step2_errors = validate_step(2, &draft);
        assert_eq!(step2_errors.len(), 1);
        assert_eq!(step2_errors[0].field_id, "wf-msf-confirm");
        assert_eq!(
            field_error_for(&step2_errors, "wf-msf-confirm"),
            Some("Confirm your details before submitting.")
        );

        // Toggling optional onboarding off and back on retains notes on the persistent draft.
        draft.include_onboarding = false;
        assert_eq!(draft.notes, "Need badge access by 9am");
        draft.include_onboarding = true;
        assert_eq!(draft.notes, "Need badge access by 9am");

        let unconfirmed = draft.clone();
        for target in [1, 0] {
            draft.confirmed = true;
            assert_eq!(navigate_back_to_step(&mut draft, 2, target), target);
            assert_eq!(draft, unconfirmed);
            assert_eq!(validate_step(2, &draft), step2_errors);
        }

        // Simulating jump-back to Step 0 to edit role keeps Step 1 values intact.
        draft.role = "product".to_string();
        assert_eq!(draft.street, "100 Harbor Way");
        assert_eq!(draft.city, "Arlington");
        assert_eq!(draft.start_date, CalendarDate::new(2026, 9, 15));
        assert_eq!(draft.notes, "Need badge access by 9am");

        draft.confirmed = true;
        assert!(validate_step(2, &draft).is_empty());
    }

    #[test]
    fn step_progress_and_label_helpers_return_expected_values() {
        use ariadyne_ui::blocks::form_wizard::wizard_step_progress;
        assert_eq!(wizard_step_progress(0, 3, false), 33.0);
        assert_eq!(wizard_step_progress(1, 3, false), 67.0);
        assert_eq!(wizard_step_progress(2, 3, false), 100.0);
        assert_eq!(wizard_step_progress(0, 3, true), 100.0);

        assert_eq!(role_label("engineering"), "Engineering");
        assert_eq!(role_label("design"), "Design");
        assert_eq!(role_label("operations"), "Operations");
        assert_eq!(role_label("product"), "Product");
        assert_eq!(role_label("unknown"), "Not selected");

        assert_eq!(region_label("us"), "United States");
        assert_eq!(region_label("eu"), "European Union");
        assert_eq!(region_label("uk"), "United Kingdom");
        assert_eq!(region_label("apac"), "Asia-Pacific");
        assert_eq!(region_label("unknown"), "Not selected");
    }
}
