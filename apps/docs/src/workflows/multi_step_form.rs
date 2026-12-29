//! Multi-step form reference workflow exercising state preservation, step validation, and live presentation switches.

use ariadyne_ui::{
    surface::SurfaceStyle,
    ui::{
        Alert, AlertActions, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant,
        Button, ButtonSize, ButtonVariant, CalendarDate, CalendarMode, Card, CardContent,
        CardDescription, CardHeader, CardTitle, Checkbox, CheckboxState, DatePicker, Field,
        FieldDescription, FieldLabel, Icon, Input, Progress, ProgressSize, Select, SelectContent,
        SelectItem, SelectTrigger, SelectValue, format_date_default, icons,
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

/// Validation failure mapped to a concrete control ID for error summary focus jumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StepFieldError {
    /// DOM `id` of the invalid control.
    pub field_id: &'static str,
    /// Human-readable field label shown in the summary link.
    pub label: &'static str,
    /// Actionable validation error message.
    pub message: &'static str,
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
pub(crate) fn validate_step(step: usize, draft: &FormDraft) -> Vec<StepFieldError> {
    let mut errors = Vec::new();
    match step {
        0 => {
            if draft.full_name.trim().is_empty() {
                errors.push(StepFieldError {
                    field_id: "wf-msf-name",
                    label: "Full name",
                    message: "Enter your full name.",
                });
            }
            if !is_valid_email(&draft.email) {
                errors.push(StepFieldError {
                    field_id: "wf-msf-email",
                    label: "Email address",
                    message: "Enter a valid email address.",
                });
            }
            if draft.role.trim().is_empty() {
                errors.push(StepFieldError {
                    field_id: "wf-msf-role",
                    label: "Team role",
                    message: "Select a team role.",
                });
            }
        }
        1 => {
            if draft.street.trim().is_empty() {
                errors.push(StepFieldError {
                    field_id: "wf-msf-street",
                    label: "Street address",
                    message: "Enter a street address.",
                });
            }
            if draft.city.trim().is_empty() {
                errors.push(StepFieldError {
                    field_id: "wf-msf-city",
                    label: "City",
                    message: "Enter a city.",
                });
            }
            if draft.region.trim().is_empty() {
                errors.push(StepFieldError {
                    field_id: "wf-msf-region",
                    label: "Region",
                    message: "Select a region.",
                });
            }
        }
        2 => {
            errors.extend(validate_step(0, draft));
            errors.extend(validate_step(1, draft));
            if !draft.confirmed {
                errors.push(StepFieldError {
                    field_id: "wf-msf-confirm",
                    label: "Confirmation",
                    message: "Confirm your details before submitting.",
                });
            }
        }
        _ => {}
    }
    errors
}

/// Computes the completion percentage (`33.0`, `67.0`, `100.0`) for the step progress bar.
pub(crate) fn step_progress(step: usize, submitted: bool) -> f64 {
    if submitted || step >= 2 {
        100.0
    } else if step == 1 {
        67.0
    } else {
        33.0
    }
}

/// Looks up the first validation message matching `field_id`, if any.
fn field_error_message(errors: &[StepFieldError], field_id: &str) -> Option<&'static str> {
    errors
        .iter()
        .find(|err| err.field_id == field_id)
        .map(|err| err.message)
}

/// Moves keyboard focus to the control with `id` without scrolling the viewport.
fn focus_element_by_id(id: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(doc) = web_sys::window().and_then(|w| w.document())
            && let Some(el) = doc.get_element_by_id(id)
            && let Ok(html) = el.dyn_into::<web_sys::HtmlElement>()
        {
            let opts = web_sys::FocusOptions::new();
            opts.set_prevent_scroll(true);
            let _ = html.focus_with_options(&opts);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
    }
}

/// Renders the Multi-step form reference workflow with step validation and state preservation.
#[component]
pub(crate) fn MultiStepFormWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut draft = use_signal(FormDraft::default);
    let mut step = use_signal(|| 0usize);
    let mut errors = use_signal(Vec::<StepFieldError>::new);
    let mut submitted = use_signal(|| false);
    let mut focus_summary_tick = use_signal(|| 0u64);

    let start_date_memo = use_memo(move || draft.read().start_date);
    let progress_value = use_memo(move || Some(step_progress(step(), submitted())));

    use_effect(move || {
        let tick = focus_summary_tick();
        if tick > 0 && !errors.peek().is_empty() {
            focus_element_by_id("wf-msf-error-summary");
        }
    });

    let current_step = step();
    let is_submitted = submitted();
    let current_errors = errors();
    let current_draft = draft.read().clone();
    let current_role = current_draft.role.clone();
    let current_region = current_draft.region.clone();
    let include_onboarding = current_draft.include_onboarding;
    let has_errors = !current_errors.is_empty();

    let name_error = field_error_message(&current_errors, "wf-msf-name");
    let email_error = field_error_message(&current_errors, "wf-msf-email");
    let role_error = field_error_message(&current_errors, "wf-msf-role");
    let street_error = field_error_message(&current_errors, "wf-msf-street");
    let city_error = field_error_message(&current_errors, "wf-msf-city");
    let region_error = field_error_message(&current_errors, "wf-msf-region");
    let confirm_error = field_error_message(&current_errors, "wf-msf-confirm");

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
        div { class: "wf-stack",
            nav {
                aria_label: "Form progress",
                "data-testid": "msf-step-indicator",
                ol { class: "wf-stepper",
                    for (idx, label) in STEP_LABELS.iter().enumerate() {
                        li {
                            key: "{idx}",
                            class: "wf-step-pill",
                            aria_current: (idx == current_step).then_some("step"),
                            "data-complete": (idx < current_step || is_submitted).then_some("true"),
                            span { class: "wf-tabular", "{idx + 1}." }
                            span { "{label}" }
                        }
                    }
                }
            }

            Progress {
                value: progress_value,
                max: 100.0,
                size: ProgressSize::Sm,
                aria_label: "Step progress",
            }

            if has_errors {
                Alert {
                    variant: AlertVariant::Danger,
                    id: "wf-msf-error-summary",
                    tabindex: "-1",
                    class: "wf-error-summary",
                    "data-testid": "msf-error-summary",
                    AlertBody {
                        AlertTitle { "Please fix the highlighted fields" }
                        AlertDescription {
                            ul { class: "wf-error-links",
                                for err in current_errors.iter().copied() {
                                    li { key: "{err.field_id}",
                                        button {
                                            r#type: "button",
                                            class: "wf-error-link",
                                            onclick: move |_| focus_element_by_id(err.field_id),
                                            "{err.label}: {err.message}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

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
                                value: Some(current_draft.full_name.clone()),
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
                                    value: Some(current_draft.email.clone()),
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
                                    on_value_change: move |next: String| {
                                        draft.write().role = next;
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
                                    value: Some(current_draft.street.clone()),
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
                                    value: Some(current_draft.city.clone()),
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
                                    on_value_change: move |next: String| {
                                        draft.write().region = next;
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
                                    mode: CalendarMode::Single,
                                    date: Some(start_date_memo.into()),
                                    on_date_change: move |next| draft.write().start_date = next,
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
                            checked: Some(onboarding_checked),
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
                                    value: Some(current_draft.notes.clone()),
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
                                onclick: move |_| {
                                    errors.set(Vec::new());
                                    step.set(0);
                                },
                                "Edit contact"
                            }
                            Button {
                                "data-testid": "msf-jump-step-1",
                                variant: ButtonVariant::Outline,
                                size: ButtonSize::Sm,
                                onclick: move |_| {
                                    errors.set(Vec::new());
                                    step.set(1);
                                },
                                "Edit address"
                            }
                        }
                    }
                    CardContent { class: "wf-stack",
                        dl { class: "wf-dl",
                            div {
                                dt { "Full name" }
                                dd { "{current_draft.full_name}" }
                            }
                            div {
                                dt { "Email address" }
                                dd { "{current_draft.email}" }
                            }
                            div {
                                dt { "Team role" }
                                dd { "{role_label(&current_draft.role)}" }
                            }
                            div {
                                dt { "Street address" }
                                dd { "{current_draft.street}" }
                            }
                            div {
                                dt { "City" }
                                dd { "{current_draft.city}" }
                            }
                            div {
                                dt { "Region" }
                                dd { "{region_label(&current_draft.region)}" }
                            }
                            div {
                                dt { "Start date" }
                                dd { "{start_date_summary}" }
                            }
                            div {
                                dt { "Onboarding notes" }
                                dd { "{notes_summary}" }
                            }
                        }

                        Checkbox {
                            id: "wf-msf-confirm",
                            "data-testid": "msf-confirm-checkbox",
                            aria_invalid: confirm_error.is_some().then_some("true"),
                            checked: Some(confirm_checked),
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

            if !is_submitted {
                div { class: "wf-row-between",
                    Button {
                        "data-testid": "msf-back",
                        variant: ButtonVariant::Outline,
                        disabled: current_step == 0,
                        onclick: move |_| {
                            errors.set(Vec::new());
                            step.set(current_step.saturating_sub(1));
                        },
                        "Back"
                    }
                    if current_step < 2 {
                        Button {
                            "data-testid": "msf-next",
                            variant: ButtonVariant::Accent,
                            surface: primary_surface,
                            onclick: move |_| {
                                let next_errors = validate_step(current_step, &draft.read());
                                if next_errors.is_empty() {
                                    errors.set(Vec::new());
                                    step.set((current_step + 1).min(2));
                                } else {
                                    errors.set(next_errors);
                                    focus_summary_tick += 1;
                                }
                            },
                            "Next step"
                        }
                    } else {
                        Button {
                            "data-testid": "msf-submit",
                            variant: ButtonVariant::Accent,
                            surface: primary_surface,
                            onclick: move |_| {
                                let next_errors = validate_step(2, &draft.read());
                                if next_errors.is_empty() {
                                    errors.set(Vec::new());
                                    submitted.set(true);
                                } else {
                                    errors.set(next_errors);
                                    focus_summary_tick += 1;
                                }
                            },
                            "Submit application"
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

        // Toggling optional onboarding off and back on retains notes on the persistent draft.
        draft.include_onboarding = false;
        assert_eq!(draft.notes, "Need badge access by 9am");
        draft.include_onboarding = true;
        assert_eq!(draft.notes, "Need badge access by 9am");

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
        assert_eq!(step_progress(0, false), 33.0);
        assert_eq!(step_progress(1, false), 67.0);
        assert_eq!(step_progress(2, false), 100.0);
        assert_eq!(step_progress(0, true), 100.0);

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
