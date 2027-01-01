//! Server-rendered integration tests composing `form_state` with `FormWizardShell` and `Field`.

use crate::common::{assert_has, assert_lacks};
use ariadyne_ui::blocks::form_wizard::{
    FormErrorSummary, FormFieldError, FormWizardShell, StepIndicator, WizardStep,
};
use ariadyne_ui::form_state::{
    FormFieldSpec, FormHandle, FormState, focus_first_invalid, use_form_state,
};
use ariadyne_ui::ui::{Button, ButtonType, ButtonVariant, Field, FieldError, FieldLabel, Input};
use dioxus::prelude::*;

fn wizard_specs() -> Vec<FormFieldSpec> {
    vec![
        FormFieldSpec::new("recipient-name", "Recipient name")
            .with_initial("Ada Lovelace")
            .required(true),
        FormFieldSpec::new("postal-code", "Postal code")
            .with_initial("00123")
            .required(true),
        FormFieldSpec::new("delivery-note", "Delivery note"),
    ]
}

fn to_wizard_errors(state: &FormState) -> Vec<FormFieldError> {
    state
        .errors()
        .into_iter()
        .map(|(id, label, message)| FormFieldError::new(id, label, message))
        .collect()
}

#[component]
fn TwoStepWizardHarness(current_step: ReadSignal<usize>, form: FormHandle) -> Element {
    let snapshot = form.state();
    let wizard_errors = to_wizard_errors(&snapshot);
    let steps = vec![
        WizardStep::new("Recipient").with_description("Who receives the parcel"),
        WizardStep::new("Destination").with_description("Postal code and delivery note"),
    ];
    let postal_error = snapshot
        .field("postal-code")
        .and_then(|field| field.error())
        .map(str::to_string);
    let postal_invalid = postal_error.is_some();

    rsx! {
        FormWizardShell {
            steps,
            current_step: current_step(),
            errors: wizard_errors,
            error_summary_id: "shipping-error-summary",
            test_id_prefix: "shipping",
            if current_step() == 0 {
                Field { control_id: "recipient-name",
                    FieldLabel { "Recipient name" }
                    Input {
                        id: "recipient-name",
                        value: snapshot.raw("recipient-name").to_string(),
                        oninput: move |event: FormEvent| {
                            form.set_value("recipient-name", event.value());
                        },
                    }
                }
            } else {
                Field {
                    invalid: postal_invalid,
                    control_id: "postal-code",
                    FieldLabel { "Postal code" }
                    Input {
                        id: "postal-code",
                        value: snapshot.raw("postal-code").to_string(),
                        aria_invalid: postal_invalid.then_some("true"),
                        oninput: move |event: FormEvent| {
                            form.set_value("postal-code", event.value());
                        },
                    }
                    if let Some(message) = postal_error {
                        FieldError { "{message}" }
                    }
                }
                Field { control_id: "delivery-note",
                    FieldLabel { "Delivery note" }
                    Input {
                        id: "delivery-note",
                        value: snapshot.raw("delivery-note").to_string(),
                        oninput: move |event: FormEvent| {
                            form.set_value("delivery-note", event.value());
                        },
                    }
                }
            }
            Button {
                r#type: ButtonType::Button,
                variant: ButtonVariant::Outline,
                "data-testid": "shipping-reset",
                onclick: move |_| form.reset(),
                "Reset draft"
            }
        }
    }
}

#[test]
fn two_step_wizard_preserves_leading_zero_optional_note_and_server_error_links() {
    let mut dom = VirtualDom::new(|| {
        let step = use_signal(|| 0usize);
        let form = use_form_state(wizard_specs);
        use_context_provider(|| (step, form));
        rsx! {
            TwoStepWizardHarness { current_step: step, form }
        }
    });
    dom.rebuild_in_place();

    let step1_html = dioxus_ssr::render(&dom);
    assert_has(
        &step1_html,
        &[
            r#"data-testid="shipping-step-indicator""#,
            r#"data-testid="shipping-next""#,
            r#"for="recipient-name""#,
            r#"id="recipient-name""#,
            r#"value="Ada Lovelace""#,
            r#"data-testid="shipping-reset""#,
        ],
    );
    assert_lacks(&step1_html, &["shipping-error-summary"]);

    let (mut step, form) =
        dom.in_scope(ScopeId::APP, consume_context::<(Signal<usize>, FormHandle)>);

    dom.in_runtime(|| {
        step.set(1);
        let snapshot = form.state();
        assert_eq!(snapshot.raw("postal-code"), "00123");
        assert_eq!(snapshot.optional_value("postal-code"), Some("00123"));
        assert_eq!(snapshot.optional_value("delivery-note"), None);
        assert!(!focus_first_invalid(&snapshot));

        assert!(form.begin_submit());
        form.apply_server_errors(vec![(
            "postal-code".to_string(),
            "Postal code is outside the delivery zone.".to_string(),
        )]);
        let rejected = form.state();
        assert_eq!(rejected.raw("postal-code"), "00123");
        assert_eq!(rejected.optional_value("delivery-note"), None);
        assert_eq!(rejected.first_invalid_id(), Some("postal-code"));
        assert!(!focus_first_invalid(&rejected));
    });

    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let step2_html = dioxus_ssr::render(&dom);
    assert_has(
        &step2_html,
        &[
            r#"id="shipping-error-summary""#,
            r#"data-testid="shipping-error-summary""#,
            "Postal code: Postal code is outside the delivery zone.",
            r#"for="postal-code""#,
            r#"id="postal-code""#,
            r#"value="00123""#,
            r#"aria-invalid="true""#,
            r#"role="alert""#,
            r#"for="delivery-note""#,
            r#"id="delivery-note""#,
            r#"value="""#,
            r#"data-testid="shipping-submit""#,
        ],
    );
}

#[test]
fn step_indicator_and_error_summary_render_direct_form_state_errors() {
    let mut state = FormState::new(wizard_specs());
    state.apply_server_errors(vec![(
        "postal-code".to_string(),
        "Verify postal code.".to_string(),
    )]);
    assert!(!focus_first_invalid(&state));

    let errors = to_wizard_errors(&state);
    let mut dom = VirtualDom::new_with_props(
        |errors: Vec<FormFieldError>| {
            let steps = vec![WizardStep::new("Recipient"), WizardStep::new("Destination")];
            rsx! {
                StepIndicator {
                    steps,
                    current_step: 1,
                    nav_test_id: "direct-steps",
                }
                FormErrorSummary {
                    errors,
                    id: "direct-summary",
                }
            }
        },
        errors,
    );
    dom.rebuild_in_place();
    let html = dioxus_ssr::render(&dom);
    assert_has(
        &html,
        &[
            r#"data-testid="direct-steps""#,
            r#"aria-valuenow="100""#,
            r#"id="direct-summary""#,
            "Postal code: Verify postal code.",
        ],
    );
}
