//! Login reference workflow with accessible validation, ephemeral password handling, and
//! deterministic caller-owned auth scenarios.

use ariadyne_ui::{
    blocks::login::{LoginAuthState, LoginBlock, LoginCredentials},
    ui::{
        Alert, AlertActions, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant,
        Button, ButtonGroup, ButtonGroupItem, ButtonSize, ButtonType, ButtonVariant, Icon,
        IconSize, SurfaceStyle, icons,
    },
};
use dioxus::prelude::*;

/// DOM ID of the email address input.
pub(crate) const EMAIL_FIELD_ID: &str = "wf-login-email";
/// DOM ID of the password input.
pub(crate) const PASSWORD_FIELD_ID: &str = "wf-login-password";
/// DOM ID of the accessible error summary alert.
pub(crate) const ERROR_SUMMARY_ID: &str = "wf-login-error-summary";

/// Deterministic caller-owned response mode for the simulated sign-in flow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum LoginScenario {
    /// Immediately authenticates valid submissions.
    #[default]
    Success,
    /// Immediately fails with an invalid-credentials error.
    InvalidCredentials,
    /// Enters a pending state resolved manually by deterministic control buttons.
    PendingManual,
}

impl LoginScenario {
    /// Returns the stable value string for the scenario selector [`ButtonGroup()`].
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::InvalidCredentials => "invalid",
            Self::PendingManual => "pending",
        }
    }

    /// Parses a [`LoginScenario`] from a selector item value.
    fn from_str(value: &str) -> Self {
        match value {
            "invalid" => Self::InvalidCredentials,
            "pending" => Self::PendingManual,
            _ => Self::Success,
        }
    }
}

/// Returns the DOM element ID to focus when server-side authentication fails.
#[cfg(test)]
pub(crate) fn focus_target_for_auth_failure() -> &'static str {
    ERROR_SUMMARY_ID
}

/// Renders the Login reference workflow with a deterministic auth scenario selector.
#[component]
pub(crate) fn LoginWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut scenario = use_signal(LoginScenario::default);
    let mut auth_state = use_signal(LoginAuthState::default);
    let mut pending_identifier = use_signal(String::new);

    let on_submit = use_callback(move |credentials: LoginCredentials| {
        let LoginCredentials {
            identifier,
            password,
        } = credentials;
        // Drop the ephemeral password immediately; never persist or store it in auth state.
        drop(password);
        match *scenario.peek() {
            LoginScenario::Success => {
                pending_identifier.set(String::new());
                auth_state.set(LoginAuthState::Authenticated { identifier });
            }
            LoginScenario::InvalidCredentials => {
                pending_identifier.set(String::new());
                auth_state.set(LoginAuthState::Failed {
                    message: "Incorrect email or password. Please try again.".to_string(),
                });
            }
            LoginScenario::PendingManual => {
                pending_identifier.set(identifier);
                auth_state.set(LoginAuthState::Pending);
            }
        }
    });

    let on_retry = use_callback(move |()| {
        pending_identifier.set(String::new());
        auth_state.set(LoginAuthState::Idle);
    });
    let on_sign_out = use_callback(move |()| {
        pending_identifier.set(String::new());
        auth_state.set(LoginAuthState::Idle);
    });

    let above_form = rsx! {
        div { class: "wf-row-between",
            span { class: "wf-status-line", "Simulated auth responder" }
            ButtonGroup {
                value: Some(scenario().as_str().to_string()),
                on_value_change: move |next: Option<String>| {
                    if let Some(next) = next {
                        scenario.set(LoginScenario::from_str(&next));
                    }
                },
                aria_label: "Simulated authentication scenario",
                ButtonGroupItem {
                    value: "success",
                    "data-testid": "login-scenario-success",
                    "Success"
                }
                ButtonGroupItem {
                    value: "invalid",
                    "data-testid": "login-scenario-invalid",
                    "Invalid credentials"
                }
                ButtonGroupItem {
                    value: "pending",
                    "data-testid": "login-scenario-pending",
                    "Pending"
                }
            }
        }
    };

    let is_pending = matches!(auth_state(), LoginAuthState::Pending);
    let pending_banner = if is_pending {
        Some(rsx! {
            Alert {
                variant: AlertVariant::Info,
                "data-testid": "login-pending-banner",
                AlertIcon { Icon { icon: icons::LOCK, size: IconSize::Sm } }
                AlertBody {
                    AlertTitle { "Authentication pending" }
                    AlertDescription {
                        "Resolve the simulated request deterministically below."
                    }
                    AlertActions {
                        Button {
                            r#type: ButtonType::Button,
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            "data-testid": "login-resolve-fail",
                            onclick: move |_| {
                                pending_identifier.set(String::new());
                                auth_state.set(LoginAuthState::Failed {
                                    message: "Incorrect email or password. Please try again.".to_string(),
                                });
                            },
                            "Simulate auth failure"
                        }
                        Button {
                            r#type: ButtonType::Button,
                            variant: ButtonVariant::Accent,
                            size: ButtonSize::Sm,
                            "data-testid": "login-resolve-ok",
                            onclick: move |_| {
                                let resolved_id = pending_identifier.peek().clone();
                                pending_identifier.set(String::new());
                                auth_state.set(LoginAuthState::Authenticated {
                                    identifier: resolved_id,
                                });
                            },
                            "Simulate auth success"
                        }
                    }
                }
            }
        })
    } else {
        None
    };

    let footer = rsx! {
        p { class: "wf-status-line",
            "Passwords stay strictly ephemeral in memory and are never written to browser storage, URL, or ThemePreferences."
        }
    };
    let primary_surface = cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0));

    rsx! {
        div { class: "wf-login-shell", "data-testid": "login-workflow",
            LoginBlock {
                auth_state,
                on_submit,
                on_retry: Some(on_retry),
                on_sign_out: Some(on_sign_out),
                surface: primary_surface,
                above_form: Some(above_form),
                pending_banner,
                footer: Some(footer),
                identifier_id: EMAIL_FIELD_ID,
                password_id: PASSWORD_FIELD_ID,
                error_summary_id: ERROR_SUMMARY_ID,
                test_id_prefix: "login",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ariadyne_ui::blocks::login::{LoginValidation, validate_login_credentials};

    #[test]
    fn validate_login_handles_empty_invalid_and_valid_inputs() {
        let empty: LoginValidation = validate_login_credentials("   ", "", 8);
        assert!(!empty.is_valid());
        assert_eq!(empty.identifier_error, Some("Enter your email address."));
        assert_eq!(empty.password_error, Some("Enter your password."));
        assert_eq!(
            empty.first_error_field(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            Some(EMAIL_FIELD_ID)
        );
        assert_eq!(
            empty.errors(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            vec![
                (EMAIL_FIELD_ID, "Enter your email address."),
                (PASSWORD_FIELD_ID, "Enter your password."),
            ]
        );

        let bad_email_no_at = validate_login_credentials("ada.example.com", "correct-horse-8", 8);
        assert!(!bad_email_no_at.is_valid());
        assert_eq!(
            bad_email_no_at.identifier_error,
            Some("Enter a valid email address.")
        );
        assert_eq!(
            bad_email_no_at.first_error_field(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            Some(EMAIL_FIELD_ID)
        );

        let bad_email_no_dot = validate_login_credentials("ada@localhost", "correct-horse-8", 8);
        assert!(!bad_email_no_dot.is_valid());
        assert_eq!(
            bad_email_no_dot.identifier_error,
            Some("Enter a valid email address.")
        );
        assert_eq!(
            bad_email_no_dot.first_error_field(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            Some(EMAIL_FIELD_ID)
        );

        let bad_email_space =
            validate_login_credentials("ada lovelace@example.com", "correct-horse-8", 8);
        assert!(!bad_email_space.is_valid());
        assert_eq!(
            bad_email_space.identifier_error,
            Some("Enter a valid email address.")
        );
        assert_eq!(
            bad_email_space.first_error_field(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            Some(EMAIL_FIELD_ID)
        );

        let short_password = validate_login_credentials("ada@example.com", "1234567", 8);
        assert!(!short_password.is_valid());
        assert_eq!(short_password.identifier_error, None);
        assert_eq!(
            short_password.password_error,
            Some("Password must be at least 8 characters.")
        );
        assert_eq!(
            short_password.first_error_field(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            Some(PASSWORD_FIELD_ID)
        );

        let valid = validate_login_credentials("  ada@example.com ", "12345678", 8);
        assert!(valid.is_valid());
        assert_eq!(
            valid.first_error_field(EMAIL_FIELD_ID, PASSWORD_FIELD_ID),
            None
        );
        assert!(valid.errors(EMAIL_FIELD_ID, PASSWORD_FIELD_ID).is_empty());
        assert!(LoginValidation::default().is_valid());
    }

    #[test]
    fn login_submission_debug_redacts_password() {
        let submission = LoginCredentials {
            identifier: "ada@example.com".to_string(),
            password: "super-secret-password-99".to_string(),
        };
        let debug_output = format!("{submission:?}");
        assert!(!debug_output.contains("super-secret-password-99"));
        assert!(debug_output.contains("[REDACTED]"));
        assert!(debug_output.contains("ada@example.com"));
    }

    #[test]
    fn auth_failure_focus_target_and_authenticated_state_exclude_password() {
        assert_eq!(focus_target_for_auth_failure(), ERROR_SUMMARY_ID);
        assert_eq!(LoginScenario::Success.as_str(), "success");
        assert_eq!(LoginScenario::InvalidCredentials.as_str(), "invalid");
        assert_eq!(LoginScenario::PendingManual.as_str(), "pending");

        let state = LoginAuthState::Authenticated {
            identifier: "ada@example.com".to_string(),
        };
        let debug_state = format!("{state:?}");
        assert!(debug_state.contains("ada@example.com"));
        assert_eq!(
            state,
            LoginAuthState::Authenticated {
                identifier: "ada@example.com".to_string(),
            }
        );
    }
}
