//! Login reference workflow with accessible validation, ephemeral password handling, and
//! deterministic caller-owned auth scenarios.

use ariadyne_ui::ui::{
    Alert, AlertActions, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant, Button,
    ButtonGroup, ButtonGroupItem, ButtonSize, ButtonVariant, Card, CardContent, CardDescription,
    CardHeader, CardTitle, Field, FieldLabel, Icon, IconSize, Input, SurfaceStyle, icons,
};
use dioxus::prelude::*;

/// DOM ID of the email address input.
pub(crate) const EMAIL_FIELD_ID: &str = "wf-login-email";
/// DOM ID of the password input.
pub(crate) const PASSWORD_FIELD_ID: &str = "wf-login-password";
/// DOM ID of the accessible error summary alert.
pub(crate) const ERROR_SUMMARY_ID: &str = "wf-login-error-summary";

const EMAIL_ERROR_ID: &str = "wf-login-email-error";
const PASSWORD_ERROR_ID: &str = "wf-login-password-error";

/// Validated credential payload emitted by [`LoginForm`].
///
/// The [`std::fmt::Debug`] implementation redacts `password` so credentials cannot leak into logs.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct LoginSubmission {
    /// Trimmed email address or account identifier.
    pub(crate) identifier: String,
    /// Ephemeral password value; never persisted or formatted in debug output.
    pub(crate) password: String,
}

impl std::fmt::Debug for LoginSubmission {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoginSubmission")
            .field("identifier", &self.identifier)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

/// Client-side field validation outcome for [`LoginForm`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LoginValidation {
    /// Validation message for the email address field, when invalid.
    pub(crate) identifier_error: Option<&'static str>,
    /// Validation message for the password field, when invalid.
    pub(crate) password_error: Option<&'static str>,
}

impl LoginValidation {
    /// Returns `true` when neither field has a validation error.
    pub(crate) fn is_valid(&self) -> bool {
        self.identifier_error.is_none() && self.password_error.is_none()
    }

    /// Returns the DOM ID of the first invalid field in form order, if any.
    pub(crate) fn first_error_field(&self) -> Option<&'static str> {
        if self.identifier_error.is_some() {
            Some(EMAIL_FIELD_ID)
        } else if self.password_error.is_some() {
            Some(PASSWORD_FIELD_ID)
        } else {
            None
        }
    }

    /// Returns `(field_id, message)` pairs for all invalid fields in form order.
    pub(crate) fn errors(&self) -> Vec<(&'static str, &'static str)> {
        let mut out = Vec::new();
        if let Some(message) = self.identifier_error {
            out.push((EMAIL_FIELD_ID, message));
        }
        if let Some(message) = self.password_error {
            out.push((PASSWORD_FIELD_ID, message));
        }
        out
    }
}

/// Validates email identifier and password fields without network side effects.
pub(crate) fn validate_login(identifier: &str, password: &str) -> LoginValidation {
    let trimmed = identifier.trim();
    let identifier_error = if trimmed.is_empty() {
        Some("Enter your email address.")
    } else if trimmed.chars().any(char::is_whitespace) {
        Some("Enter a valid email address.")
    } else if let Some((local, domain)) = trimmed.split_once('@') {
        if local.is_empty()
            || domain.is_empty()
            || domain.contains('@')
            || !domain.contains('.')
            || domain.starts_with('.')
            || domain.ends_with('.')
        {
            Some("Enter a valid email address.")
        } else {
            None
        }
    } else {
        Some("Enter a valid email address.")
    };

    let password_error = if password.is_empty() {
        Some("Enter your password.")
    } else if password.chars().count() < 8 {
        Some("Password must be at least 8 characters.")
    } else {
        None
    };

    LoginValidation {
        identifier_error,
        password_error,
    }
}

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

/// Caller-owned authentication lifecycle state.
///
/// By construction, passwords are never stored in any variant of this enum.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum LoginAuthState {
    /// Ready for credential entry.
    #[default]
    Idle,
    /// Waiting on authentication resolution.
    Pending,
    /// Authentication failed with a safe user-facing message.
    Failed {
        /// User-facing failure reason.
        message: String,
    },
    /// Authentication succeeded; retains only the authenticated identifier.
    Authenticated {
        /// Authenticated email address or account identifier.
        identifier: String,
    },
}

/// Returns the DOM element ID to focus when server-side authentication fails.
pub(crate) fn focus_target_for_auth_failure() -> &'static str {
    ERROR_SUMMARY_ID
}

/// Moves keyboard focus to the element matching `id` in browser builds.
fn focus_element_by_id(id: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        if let Some(el) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(id))
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = el.focus();
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
    }
}

/// Credential form owning only ephemeral input state, reveal toggle, and validation feedback.
#[component]
fn LoginForm(
    on_authenticate: Callback<LoginSubmission>,
    auth_state: ReadSignal<LoginAuthState>,
    on_retry: Callback<()>,
    cut_primary: ReadSignal<bool>,
) -> Element {
    let mut identifier = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut revealed = use_signal(|| false);
    let mut validation = use_signal(|| None::<LoginValidation>);

    use_effect(move || match auth_state() {
        LoginAuthState::Failed { .. } => {
            focus_element_by_id(focus_target_for_auth_failure());
        }
        LoginAuthState::Authenticated { .. } => {
            password.set(String::new());
            revealed.set(false);
        }
        LoginAuthState::Idle | LoginAuthState::Pending => {}
    });

    let current_auth = auth_state();
    let is_pending = matches!(current_auth, LoginAuthState::Pending);
    let auth_error_message = match &current_auth {
        LoginAuthState::Failed { message } => Some(message.clone()),
        _ => None,
    };
    let current_validation = validation();
    let identifier_error = current_validation.and_then(|v| v.identifier_error);
    let password_error = current_validation.and_then(|v| v.password_error);
    let identifier_invalid = identifier_error.is_some();
    let password_invalid = password_error.is_some();
    let validation_errors = current_validation.map(|v| v.errors()).unwrap_or_default();
    let show_error_summary = !validation_errors.is_empty() || auth_error_message.is_some();
    let submit_surface = cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0));
    let password_input_type = if revealed() { "text" } else { "password" };
    let reveal_pressed = if revealed() { "true" } else { "false" };
    let reveal_label = if revealed() {
        "Hide password"
    } else {
        "Show password"
    };
    let reveal_icon = if revealed() {
        icons::EYE_OFF
    } else {
        icons::EYE
    };
    let submit_label = if is_pending {
        "Signing in..."
    } else {
        "Sign in"
    };

    rsx! {
        form {
            class: "wf-stack",
            novalidate: true,
            onsubmit: move |event: FormEvent| {
                event.prevent_default();
                if matches!(&*auth_state.peek(), LoginAuthState::Pending) {
                    return;
                }
                let current_identifier = identifier.peek().clone();
                let current_password = password.peek().clone();
                let result = validate_login(&current_identifier, &current_password);
                if let Some(first_invalid) = result.first_error_field() {
                    validation.set(Some(result));
                    focus_element_by_id(first_invalid);
                } else {
                    validation.set(None);
                    on_authenticate.call(LoginSubmission {
                        identifier: current_identifier.trim().to_string(),
                        password: current_password,
                    });
                }
            },

            if show_error_summary {
                Alert {
                    variant: AlertVariant::Danger,
                    id: ERROR_SUMMARY_ID,
                    tabindex: "-1",
                    class: "wf-error-summary",
                    "data-testid": "login-error-summary",
                    AlertIcon {
                        Icon { icon: icons::LOCK, size: IconSize::Sm }
                    }
                    AlertBody {
                        AlertTitle { "Sign-in problem" }
                        AlertDescription {
                            if let Some(message) = auth_error_message.as_ref() {
                                p { style: "margin:0", "{message}" }
                            }
                            if !validation_errors.is_empty() {
                                ul { class: "wf-error-links",
                                    for (target_id , message) in validation_errors.iter().copied() {
                                        li { key: "{target_id}",
                                            button {
                                                r#type: "button",
                                                class: "wf-error-link",
                                                onclick: move |_| focus_element_by_id(target_id),
                                                "{message}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        if auth_error_message.is_some() {
                            AlertActions {
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    "data-testid": "login-retry",
                                    onclick: move |_| {
                                        on_retry.call(());
                                        let target = if identifier.peek().trim().is_empty() {
                                            EMAIL_FIELD_ID
                                        } else {
                                            PASSWORD_FIELD_ID
                                        };
                                        focus_element_by_id(target);
                                    },
                                    "Try again"
                                }
                            }
                        }
                    }
                }
            }

            Field {
                invalid: identifier_invalid,
                control_id: EMAIL_FIELD_ID,
                FieldLabel { "Email address" }
                Input {
                    id: EMAIL_FIELD_ID,
                    name: "username",
                    r#type: "email",
                    autocomplete: "username",
                    placeholder: "you@example.com",
                    "data-testid": "login-email",
                    value: Some(identifier()),
                    disabled: is_pending,
                    aria_invalid: identifier_invalid.then_some("true"),
                    aria_describedby: identifier_invalid.then_some(EMAIL_ERROR_ID),
                    oninput: move |event: FormEvent| {
                        let next = event.value();
                        identifier.set(next.clone());
                        if validation.peek().is_some() {
                            let updated = validate_login(&next, &password.peek());
                            validation.set((!updated.is_valid()).then_some(updated));
                        }
                    },
                }
                if let Some(message) = identifier_error {
                    p {
                        id: EMAIL_ERROR_ID,
                        class: "wf-inline-error",
                        "{message}"
                    }
                }
            }

            Field {
                invalid: password_invalid,
                control_id: PASSWORD_FIELD_ID,
                FieldLabel { "Password" }
                div { class: "wf-password-row",
                    Input {
                        id: PASSWORD_FIELD_ID,
                        name: "password",
                        r#type: password_input_type,
                        autocomplete: "current-password",
                        placeholder: "At least 8 characters",
                        "data-testid": "login-password",
                        value: Some(password()),
                        disabled: is_pending,
                        aria_invalid: password_invalid.then_some("true"),
                        aria_describedby: password_invalid.then_some(PASSWORD_ERROR_ID),
                        oninput: move |event: FormEvent| {
                            let next = event.value();
                            password.set(next.clone());
                            if validation.peek().is_some() {
                                let updated = validate_login(&identifier.peek(), &next);
                                validation.set((!updated.is_valid()).then_some(updated));
                            }
                        },
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: is_pending,
                        "data-testid": "login-reveal-toggle",
                        aria_pressed: reveal_pressed,
                        aria_label: reveal_label,
                        onclick: move |_| revealed.toggle(),
                        Icon { icon: reveal_icon, size: IconSize::Sm }
                    }
                }
                if let Some(message) = password_error {
                    p {
                        id: PASSWORD_ERROR_ID,
                        class: "wf-inline-error",
                        "{message}"
                    }
                }
            }

            Button {
                r#type: "submit",
                "data-testid": "login-submit",
                variant: ButtonVariant::Accent,
                full_width: true,
                loading: is_pending,
                disabled: is_pending,
                surface: submit_surface,
                "{submit_label}"
            }
        }
    }
}

/// Renders the Login reference workflow with a deterministic auth scenario selector.
#[component]
pub(crate) fn LoginWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut scenario = use_signal(LoginScenario::default);
    let mut auth_state = use_signal(LoginAuthState::default);
    let mut pending_identifier = use_signal(String::new);

    let on_authenticate = use_callback(move |submission: LoginSubmission| {
        let LoginSubmission {
            identifier,
            password,
        } = submission;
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

    let current_auth = auth_state();
    let is_pending = matches!(current_auth, LoginAuthState::Pending);
    let authenticated_identifier = match current_auth {
        LoginAuthState::Authenticated { identifier } => Some(identifier),
        _ => None,
    };

    rsx! {
        div { class: "wf-login-shell", "data-testid": "login-workflow",
            div { class: "wf-row-between",
                span { class: "wf-status-line", "Simulated auth responder" }
                ButtonGroup {
                    value: Some(scenario().as_str().to_string()),
                    on_value_change: move |next: String| {
                        scenario.set(LoginScenario::from_str(&next));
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

            Card { class: "wf-card",
                CardHeader {
                    div { style: "display:grid;gap:var(--s-1)",
                        CardTitle { "Sign in" }
                        CardDescription {
                            "Enter your email and password to continue."
                        }
                    }
                    Icon { icon: icons::LOCK, size: IconSize::Sm }
                }
                CardContent {
                    if let Some(authenticated_id) = authenticated_identifier {
                        Alert {
                            variant: AlertVariant::Ok,
                            "data-testid": "login-authenticated-banner",
                            AlertIcon {
                                Icon { icon: icons::SHIELD_CHECK, size: IconSize::Sm }
                            }
                            AlertBody {
                                AlertTitle { "Signed in" }
                                AlertDescription {
                                    "Authenticated as {authenticated_id}. Your session is active and no password was stored."
                                }
                                AlertActions {
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        "data-testid": "login-sign-out",
                                        onclick: move |_| {
                                            pending_identifier.set(String::new());
                                            auth_state.set(LoginAuthState::Idle);
                                        },
                                        "Sign out"
                                    }
                                }
                            }
                        }
                    } else {
                        LoginForm {
                            on_authenticate,
                            auth_state,
                            on_retry,
                            cut_primary,
                        }
                        if is_pending {
                            Alert {
                                variant: AlertVariant::Info,
                                "data-testid": "login-pending-banner",
                                AlertIcon {
                                    Icon { icon: icons::LOCK, size: IconSize::Sm }
                                }
                                AlertBody {
                                    AlertTitle { "Authentication pending" }
                                    AlertDescription {
                                        "Resolve the simulated request deterministically below."
                                    }
                                    AlertActions {
                                        Button {
                                            r#type: "button",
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
                                            r#type: "button",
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
                        }
                    }
                }
            }

            p { class: "wf-status-line",
                "Passwords stay strictly ephemeral in memory and are never written to browser storage, URL, or ThemePreferences."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_login_handles_empty_invalid_and_valid_inputs() {
        let empty = validate_login("   ", "");
        assert!(!empty.is_valid());
        assert_eq!(empty.identifier_error, Some("Enter your email address."));
        assert_eq!(empty.password_error, Some("Enter your password."));
        assert_eq!(empty.first_error_field(), Some(EMAIL_FIELD_ID));
        assert_eq!(
            empty.errors(),
            vec![
                (EMAIL_FIELD_ID, "Enter your email address."),
                (PASSWORD_FIELD_ID, "Enter your password."),
            ]
        );

        let bad_email_no_at = validate_login("ada.example.com", "correct-horse-8");
        assert!(!bad_email_no_at.is_valid());
        assert_eq!(
            bad_email_no_at.identifier_error,
            Some("Enter a valid email address.")
        );
        assert_eq!(bad_email_no_at.first_error_field(), Some(EMAIL_FIELD_ID));

        let bad_email_no_dot = validate_login("ada@localhost", "correct-horse-8");
        assert!(!bad_email_no_dot.is_valid());
        assert_eq!(
            bad_email_no_dot.identifier_error,
            Some("Enter a valid email address.")
        );
        assert_eq!(bad_email_no_dot.first_error_field(), Some(EMAIL_FIELD_ID));

        let bad_email_space = validate_login("ada lovelace@example.com", "correct-horse-8");
        assert!(!bad_email_space.is_valid());
        assert_eq!(
            bad_email_space.identifier_error,
            Some("Enter a valid email address.")
        );
        assert_eq!(bad_email_space.first_error_field(), Some(EMAIL_FIELD_ID));

        let short_password = validate_login("ada@example.com", "1234567");
        assert!(!short_password.is_valid());
        assert_eq!(short_password.identifier_error, None);
        assert_eq!(
            short_password.password_error,
            Some("Password must be at least 8 characters.")
        );
        assert_eq!(short_password.first_error_field(), Some(PASSWORD_FIELD_ID));

        let valid = validate_login("  ada@example.com ", "12345678");
        assert!(valid.is_valid());
        assert_eq!(valid.first_error_field(), None);
        assert!(valid.errors().is_empty());
    }

    #[test]
    fn login_submission_debug_redacts_password() {
        let submission = LoginSubmission {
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
