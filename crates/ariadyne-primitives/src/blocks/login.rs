//! Accessible sign-in form shell, password reveal control, credential redaction, and caller-owned
//! authentication state management.

use crate::attributes::attributes;
use crate::{
    Controlled,
    attributes::merge,
    surface::SurfaceStyle,
    ui::{
        Alert, AlertActions, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant,
        AnimatedIcon, Button, ButtonSize, ButtonType, ButtonVariant, Card, CardContent,
        CardDescription, CardHeader, CardTitle, Field, FieldLabel, Icon, IconSize, Input, icons,
    },
};
use dioxus::prelude::*;
use std::fmt;

/// Default DOM `id` of the identifier input inside [`LoginBlock`].
pub const DEFAULT_IDENTIFIER_FIELD_ID: &str = "ariadyne-login-identifier";
/// Default DOM `id` of the password input inside [`LoginBlock`].
pub const DEFAULT_PASSWORD_FIELD_ID: &str = "ariadyne-login-password";
/// Default DOM `id` of the error summary alert inside [`LoginBlock`].
pub const DEFAULT_ERROR_SUMMARY_ID: &str = "ariadyne-login-error-summary";

/// Validated ephemeral credentials emitted by [`LoginBlock`].
///
/// The custom [`fmt::Debug`] implementation always redacts `password`.
#[derive(Clone, PartialEq, Eq)]
pub struct LoginCredentials {
    /// Trimmed account identifier or email address.
    pub identifier: String,
    /// Ephemeral password value; never persisted or printed in debug output.
    pub password: String,
}

impl fmt::Debug for LoginCredentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoginCredentials")
            .field("identifier", &self.identifier)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

/// Client-side field validation outcome for [`LoginBlock`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoginValidation {
    /// Validation message for the identifier field, when invalid.
    pub identifier_error: Option<&'static str>,
    /// Validation message for the password field, when invalid.
    pub password_error: Option<&'static str>,
}

impl LoginValidation {
    /// Returns `true` when both fields pass validation.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        self.identifier_error.is_none() && self.password_error.is_none()
    }

    /// Returns the DOM `id` of the first invalid field using the provided IDs.
    #[must_use]
    pub fn first_error_field<'a>(
        &self,
        identifier_id: &'a str,
        password_id: &'a str,
    ) -> Option<&'a str> {
        if self.identifier_error.is_some() {
            Some(identifier_id)
        } else if self.password_error.is_some() {
            Some(password_id)
        } else {
            None
        }
    }

    /// Returns `(field_id, message)` pairs for all invalid fields in form order.
    #[must_use]
    pub fn errors<'a>(
        &self,
        identifier_id: &'a str,
        password_id: &'a str,
    ) -> Vec<(&'a str, &'static str)> {
        let mut out = Vec::new();
        if let Some(message) = self.identifier_error {
            out.push((identifier_id, message));
        }
        if let Some(message) = self.password_error {
            out.push((password_id, message));
        }
        out
    }
}

/// Validates email identifier and password fields without network or storage side effects.
#[must_use]
pub fn validate_login_credentials(
    identifier: &str,
    password: &str,
    min_password_len: usize,
) -> LoginValidation {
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
    } else if password.chars().count() < min_password_len {
        if min_password_len == 8 {
            Some("Password must be at least 8 characters.")
        } else {
            Some("Password is too short.")
        }
    } else {
        None
    };

    LoginValidation {
        identifier_error,
        password_error,
    }
}

/// Caller-owned authentication lifecycle state. Passwords are never stored in any variant.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum LoginAuthState {
    /// Ready for credential entry.
    #[default]
    Idle,
    /// Waiting for caller authentication to resolve.
    Pending,
    /// Authentication failed with a user-facing error message.
    Failed {
        /// Safe message shown in the error summary.
        message: String,
    },
    /// Authentication succeeded; retains only the verified identifier.
    Authenticated {
        /// Authenticated account identifier.
        identifier: String,
    },
}

fn prefixed_test_id(prefix: Option<&str>, suffix: &str) -> Option<String> {
    prefix.map(|prefix| format!("{prefix}-{suffix}"))
}

/// Password input paired with an accessible show/hide toggle (`aria-pressed`).
#[component]
pub fn PasswordField(
    /// DOM `id` of the underlying `<input>`.
    #[props(into)]
    id: String,
    /// Native form `name` attribute.
    #[props(default = "password".to_string(), into)]
    name: String,
    /// Native `autocomplete` attribute.
    #[props(default = "current-password".to_string(), into)]
    autocomplete: String,
    /// Placeholder text.
    #[props(default = "At least 8 characters".to_string(), into)]
    placeholder: String,
    /// Controlled password value.
    #[props(default, into)]
    value: Controlled<String>,
    /// Disables the input and reveal button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Marks the input invalid via `aria-invalid="true"`.
    #[props(default)]
    invalid: ReadSignal<bool>,
    /// Optional `aria-describedby` target ID.
    #[props(default, into)]
    described_by: Option<String>,
    /// Optional `data-testid` for the password `<input>`.
    #[props(default, into)]
    input_test_id: Option<String>,
    /// Optional `data-testid` for the reveal toggle button.
    #[props(default, into)]
    toggle_test_id: Option<String>,
    /// Called on every input change.
    #[props(default)]
    oninput: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let mut revealed = use_signal(|| false);
    let non_empty = match &value {
        Controlled::Uncontrolled => None,
        Controlled::Value(text) => Some(!text.is_empty()),
        Controlled::Signal(source) => Some(!source.read().is_empty()),
    };
    let uncontrolled = value.is_uncontrolled();
    let mut prev_controlled_non_empty = use_hook(|| CopyValue::new(non_empty));
    let mut prev_uncontrolled_non_empty = use_hook(|| CopyValue::new(false));
    use_effect(use_reactive(&non_empty, move |next| {
        let previous = prev_controlled_non_empty.replace(next);
        if previous == Some(true) && next == Some(false) && *revealed.peek() {
            revealed.set(false);
        }
    }));

    #[cfg(test)]
    if let Some(slot) = try_consume_context::<tests::RevealSlot>() {
        slot.set(Some(revealed));
    }

    let revealed_now = revealed();
    let disabled_now = disabled();
    let invalid_now = invalid();
    let input_type = if revealed_now { "text" } else { "password" };
    let pressed = if revealed_now { "true" } else { "false" };
    let toggle_label = if revealed_now {
        "Hide password"
    } else {
        "Show password"
    };
    let reveal_icon = if revealed_now {
        icons::EYE_OFF
    } else {
        icons::EYE
    };

    let base = attributes!(div {
        class: "v-block-password-row"
    });
    let merged = merge(vec![base, attributes]);
    rsx! {
        div { ..merged,
            Input {
                id: id,
                name: name,
                r#type: input_type,
                autocomplete: autocomplete,
                placeholder: placeholder,
                value,
                disabled: disabled_now,
                aria_invalid: invalid_now.then_some("true"),
                aria_describedby: described_by,
                "data-testid": input_test_id,
                oninput: move |event: FormEvent| {
                    if uncontrolled {
                        let is_non_empty = !event.value().is_empty();
                        let was_non_empty = prev_uncontrolled_non_empty.replace(is_non_empty);
                        if was_non_empty && !is_non_empty && *revealed.peek() {
                            revealed.set(false);
                        }
                    }
                    if let Some(callback) = oninput {
                        callback.call(event);
                    }
                },
            }
            Button {
                r#type: ButtonType::Button,
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                disabled: disabled_now,
                "data-testid": toggle_test_id,
                aria_pressed: pressed,
                aria_label: toggle_label,
                onclick: move |_| revealed.toggle(),
                AnimatedIcon { icon: reveal_icon, size: IconSize::Sm, "aria-hidden": "true" }
            }
        }
    }
}

/// Accessible authentication card shell with replaceable slots and ephemeral credential handling.
///
/// When mounting multiple forms, give each its own `identifier_id`, `password_id` and
/// `error_summary_id` so labels, hydration and focus resolve to the intended fields.
#[component]
pub fn LoginBlock(
    /// Caller-owned auth lifecycle state.
    auth_state: ReadSignal<LoginAuthState>,
    /// Called with validated ephemeral credentials on native `<form>` submit.
    on_submit: Callback<LoginCredentials>,
    /// Optional callback triggered by the retry button on auth failures.
    #[props(default)]
    on_retry: Option<Callback<()>>,
    /// Optional callback triggered by the default sign-out button.
    #[props(default)]
    on_sign_out: Option<Callback<()>>,
    /// Optional [`SurfaceStyle`] applied to the primary submit button.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Replaces the default card header slot.
    #[props(default)]
    header: Option<Element>,
    /// Optional footer slot rendered beneath the auth card.
    #[props(default)]
    footer: Option<Element>,
    /// Optional slot rendered above the auth card (e.g. demo scenario selector).
    #[props(default)]
    above_form: Option<Element>,
    /// Optional banner slot rendered while `auth_state` is [`LoginAuthState::Pending`].
    #[props(default)]
    pending_banner: Option<Element>,
    /// Replaces the default authenticated banner when `auth_state` is [`LoginAuthState::Authenticated`].
    #[props(default)]
    authenticated_content: Option<Element>,
    /// Default card heading.
    #[props(default = "Sign in".to_string(), into)]
    title: String,
    /// Default card description.
    #[props(default = "Enter your email and password to continue.".to_string(), into)]
    description: String,
    /// Label for the identifier input.
    #[props(default = "Email address".to_string(), into)]
    identifier_label: String,
    /// Placeholder for the identifier input.
    #[props(default = "you@example.com".to_string(), into)]
    identifier_placeholder: String,
    /// Label for the password input.
    #[props(default = "Password".to_string(), into)]
    password_label: String,
    /// Placeholder for the password input.
    #[props(default = "At least 8 characters".to_string(), into)]
    password_placeholder: String,
    /// Primary submit button text.
    #[props(default = "Sign in".to_string(), into)]
    submit_label: String,
    /// Submit button text shown while pending.
    #[props(default = "Signing in...".to_string(), into)]
    pending_label: String,
    /// Minimum required password length.
    #[props(default = 8usize)]
    min_password_len: usize,
    /// DOM `id` of the identifier input.
    #[props(default = DEFAULT_IDENTIFIER_FIELD_ID.to_string(), into)]
    identifier_id: String,
    /// DOM `id` of the password input.
    #[props(default = DEFAULT_PASSWORD_FIELD_ID.to_string(), into)]
    password_id: String,
    /// DOM `id` of the focusable error summary alert.
    #[props(default = DEFAULT_ERROR_SUMMARY_ID.to_string(), into)]
    error_summary_id: String,
    /// Optional prefix generating `{prefix}-email`, `{prefix}-password`, `{prefix}-submit`, etc.
    #[props(default, into)]
    test_id_prefix: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut hydrated = use_signal(|| false);
    let mut identifier = use_signal(String::new);
    let mut password = use_signal(String::new);
    let password_value = use_hook(|| ReadSignal::from(password));
    #[cfg(target_arch = "wasm32")]
    let fields = [
        (identifier_id.clone(), identifier),
        (password_id.clone(), password),
    ];
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            // Adopt edits made before hydration without writing to the inputs or moving focus.
            if let Some(doc) = crate::motion::browser::dom::document() {
                for (id, field) in &fields {
                    if field.peek().is_empty()
                        && let Some(input) = doc
                            .get_element_by_id(id)
                            .and_then(|node| node.dyn_into::<web_sys::HtmlInputElement>().ok())
                    {
                        let value = input.value();
                        if !value.is_empty() {
                            let mut field = *field;
                            field.set(value);
                        }
                    }
                }
            }
            hydrated.set(true);
        }
    });
    let mut validation = use_signal(|| None::<LoginValidation>);

    let effect_error_summary_id = error_summary_id.clone();
    use_effect(move || match auth_state() {
        LoginAuthState::Failed { .. } => {
            super::focus_element_by_id(&effect_error_summary_id, false);
        }
        LoginAuthState::Authenticated { .. } => {
            password.set(String::new());
            validation.set(None);
        }
        LoginAuthState::Idle | LoginAuthState::Pending => {}
    });

    let current_auth = auth_state();
    let is_pending = matches!(current_auth, LoginAuthState::Pending);
    let auth_error_message = match &current_auth {
        LoginAuthState::Failed { message } => Some(message.clone()),
        _ => None,
    };
    let authenticated_identifier = match current_auth {
        LoginAuthState::Authenticated { identifier } => Some(identifier),
        _ => None,
    };

    let current_validation = validation();
    let identifier_error = current_validation.and_then(|value| value.identifier_error);
    let password_error = current_validation.and_then(|value| value.password_error);
    let identifier_invalid = identifier_error.is_some();
    let password_invalid = password_error.is_some();
    let validation_errors = current_validation
        .map(|value| value.errors(&identifier_id, &password_id))
        .unwrap_or_default();
    let show_error_summary = !validation_errors.is_empty() || auth_error_message.is_some();
    let prefix = test_id_prefix.as_deref();
    let submit_text = if is_pending {
        pending_label.clone()
    } else {
        submit_label.clone()
    };

    let submit_identifier_id = identifier_id.clone();
    let submit_password_id = password_id.clone();
    let retry_identifier_id = identifier_id.clone();
    let retry_password_id = password_id.clone();

    let base = attributes!(div {
        class: "v-block-login"
    });
    let root_attributes = merge(vec![base, attributes]);

    rsx! {
        div { ..root_attributes,
            if let Some(above_form) = above_form {
                {above_form}
            }
            Card { class: "v-block-card",
                if let Some(header) = header {
                    {header}
                } else {
                    CardHeader {
                        div { style: "display:grid;gap:var(--s-1)",
                            CardTitle { "{title}" }
                            CardDescription { "{description}" }
                        }
                        Icon { icon: icons::LOCK, size: IconSize::Sm }
                    }
                }
                CardContent { class: "v-block-stack",
                    if let Some(authenticated_id) = authenticated_identifier {
                        if let Some(content) = authenticated_content {
                            {content}
                        } else {
                            Alert {
                                variant: AlertVariant::Ok,
                                "data-testid": prefixed_test_id(prefix, "authenticated-banner"),
                                AlertIcon {
                                    Icon { icon: icons::SHIELD_CHECK, size: IconSize::Sm }
                                }
                                AlertBody {
                                    AlertTitle { "Signed in" }
                                    AlertDescription {
                                        "Authenticated as {authenticated_id}. Your session is active and no password was stored."
                                    }
                                    if on_sign_out.is_some() {
                                        AlertActions {
                                            Button {
                                                r#type: ButtonType::Button,
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                "data-testid": prefixed_test_id(prefix, "sign-out"),
                                                onclick: move |_| {
                                                    if let Some(callback) = on_sign_out {
                                                        callback.call(());
                                                    }
                                                },
                                                "Sign out"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        form {
                            method: "post",
                            class: "v-block-stack",
                            novalidate: true,
                            onsubmit: move |event: FormEvent| {
                                event.prevent_default();
                                if matches!(&*auth_state.peek(), LoginAuthState::Pending) {
                                    return;
                                }
                                let current_identifier = identifier.peek().clone();
                                let current_password = password.peek().clone();
                                let result = validate_login_credentials(
                                    &current_identifier,
                                    &current_password,
                                    min_password_len,
                                );
                                if let Some(first_invalid) = result
                                    .first_error_field(&submit_identifier_id, &submit_password_id)
                                {
                                    validation.set(Some(result));
                                    super::focus_element_by_id(first_invalid, false);
                                } else {
                                    validation.set(None);
                                    on_submit.call(LoginCredentials {
                                        identifier: current_identifier.trim().to_string(),
                                        password: current_password,
                                    });
                                }
                            },

                            if show_error_summary {
                                Alert {
                                    variant: AlertVariant::Danger,
                                    id: error_summary_id.clone(),
                                    tabindex: "-1",
                                    class: "v-block-error-summary",
                                    "data-testid": prefixed_test_id(prefix, "error-summary"),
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
                                                ul { class: "v-block-error-links",
                                                    for (target_id , message) in validation_errors.iter().copied() {
                                                        {
                                                            let target_id = target_id.to_string();
                                                            let target_id_click = target_id.clone();
                                                            rsx! {
                                                                li { key: "{target_id}",
                                                                    Button {
                                                                        r#type: ButtonType::Button,
                                                                        variant: ButtonVariant::Ghost,
                                                                        size: ButtonSize::Sm,
                                                                        class: "v-block-error-link",
                                                                        onclick: move |_| super::focus_element_by_id(&target_id_click, false),
                                                                        "{message}"
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if auth_error_message.is_some() {
                                            AlertActions {
                                                Button {
                                                    r#type: ButtonType::Button,
                                                    variant: ButtonVariant::Outline,
                                                    size: ButtonSize::Sm,
                                                    "data-testid": prefixed_test_id(prefix, "retry"),
                                                    onclick: move |_| {
                                                        if let Some(callback) = on_retry {
                                                            callback.call(());
                                                        }
                                                        let target = if identifier.peek().trim().is_empty() {
                                                            retry_identifier_id.clone()
                                                        } else {
                                                            retry_password_id.clone()
                                                        };
                                                        super::focus_element_by_id(&target, false);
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
                                control_id: identifier_id.clone(),
                                FieldLabel { "{identifier_label}" }
                                Input {
                                    id: identifier_id.clone(),
                                    name: "username",
                                    r#type: "email",
                                    autocomplete: "username",
                                    placeholder: identifier_placeholder.clone(),
                                    "data-testid": prefixed_test_id(prefix, "email"),
                                    value: identifier,
                                    disabled: is_pending,
                                    aria_invalid: identifier_invalid.then_some("true"),
                                    aria_describedby: identifier_invalid.then(|| format!("{identifier_id}-error")),
                                    oninput: move |event: FormEvent| {
                                        let next = event.value();
                                        identifier.set(next.clone());
                                        if validation.peek().is_some() {
                                            let updated = validate_login_credentials(
                                                &next,
                                                &password.peek(),
                                                min_password_len,
                                            );
                                            validation.set((!updated.is_valid()).then_some(updated));
                                        }
                                    },
                                }
                                if let Some(message) = identifier_error {
                                    p {
                                        id: "{identifier_id}-error",
                                        class: "v-block-inline-error",
                                        "{message}"
                                    }
                                }
                            }

                            Field {
                                invalid: password_invalid,
                                control_id: password_id.clone(),
                                FieldLabel { "{password_label}" }
                                PasswordField {
                                    id: password_id.clone(),
                                    name: "password",
                                    autocomplete: "current-password",
                                    placeholder: password_placeholder.clone(),
                                    value: password_value,
                                    disabled: is_pending,
                                    invalid: password_invalid,
                                    described_by: password_invalid.then(|| format!("{password_id}-error")),
                                    input_test_id: prefixed_test_id(prefix, "password"),
                                    toggle_test_id: prefixed_test_id(prefix, "reveal-toggle"),
                                    oninput: move |event: FormEvent| {
                                        let next = event.value();
                                        password.set(next.clone());
                                        if validation.peek().is_some() {
                                            let updated = validate_login_credentials(
                                                &identifier.peek(),
                                                &next,
                                                min_password_len,
                                            );
                                            validation.set((!updated.is_valid()).then_some(updated));
                                        }
                                    },
                                }
                                if let Some(message) = password_error {
                                    p {
                                        id: "{password_id}-error",
                                        class: "v-block-inline-error",
                                        "{message}"
                                    }
                                }
                            }

                            Button {
                                r#type: ButtonType::Submit,
                                variant: ButtonVariant::Accent,
                                full_width: true,
                                loading: is_pending,
                                disabled: is_pending || !hydrated(),
                                surface: surface,
                                "data-testid": prefixed_test_id(prefix, "submit"),
                                "{submit_text}"
                            }
                        }
                        if is_pending {
                            if let Some(banner) = pending_banner {
                                {banner}
                            }
                        }
                    }
                }
            }
            if let Some(footer) = footer {
                {footer}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_login_credentials_rejects_empty_invalid_and_short_inputs() {
        let empty = validate_login_credentials("   ", "", 8);
        assert!(!empty.is_valid());
        assert_eq!(empty.identifier_error, Some("Enter your email address."));
        assert_eq!(empty.password_error, Some("Enter your password."));
        assert_eq!(
            empty.first_error_field("email-id", "password-id"),
            Some("email-id")
        );
        assert_eq!(
            empty.errors("email-id", "password-id"),
            vec![
                ("email-id", "Enter your email address."),
                ("password-id", "Enter your password."),
            ]
        );

        for invalid_identifier in [
            "ada.example.com",
            "ada@localhost",
            "ada lovelace@example.com",
            "@example.com",
            "ada@",
            "ada@exa@mple.com",
            "ada@.example.com",
            "ada@example.com.",
        ] {
            let result = validate_login_credentials(invalid_identifier, "correct-horse-8", 8);
            assert!(!result.is_valid(), "{invalid_identifier} should be invalid");
            assert_eq!(
                result.identifier_error,
                Some("Enter a valid email address."),
                "{invalid_identifier}"
            );
            assert_eq!(
                result.first_error_field("email-id", "password-id"),
                Some("email-id")
            );
        }

        let short_password = validate_login_credentials("ada@example.com", "1234567", 8);
        assert!(!short_password.is_valid());
        assert_eq!(short_password.identifier_error, None);
        assert_eq!(
            short_password.password_error,
            Some("Password must be at least 8 characters.")
        );
        assert_eq!(
            short_password.first_error_field("email-id", "password-id"),
            Some("password-id")
        );

        let valid = validate_login_credentials("  ada@example.com ", "12345678", 8);
        assert!(valid.is_valid());
        assert_eq!(valid.first_error_field("email-id", "password-id"), None);
        assert!(valid.errors("email-id", "password-id").is_empty());
    }

    #[test]
    fn validate_login_credentials_supports_custom_password_lengths_and_chars() {
        let custom_short = validate_login_credentials("ada@example.com", "123456789", 10);
        assert_eq!(custom_short.password_error, Some("Password is too short."));

        let custom_valid = validate_login_credentials("ada@example.com", "1234567890", 10);
        assert!(custom_valid.is_valid());

        let unicode_short = validate_login_credentials("ada@example.com", "12345678", 10);
        assert_eq!(unicode_short.password_error, Some("Password is too short."));

        let unicode_valid = validate_login_credentials("ada@example.com", "éééééééé", 8);
        assert!(unicode_valid.is_valid());
    }

    #[test]
    fn login_credentials_debug_redacts_password() {
        let credentials = LoginCredentials {
            identifier: "ada@example.com".to_string(),
            password: "super-secret-password-99".to_string(),
        };
        let debug_output = format!("{credentials:?}");
        assert!(!debug_output.contains("super-secret-password-99"));
        assert!(debug_output.contains("[REDACTED]"));
        assert!(debug_output.contains("ada@example.com"));
    }

    #[test]
    fn login_auth_state_variants_exclude_password() {
        let authenticated = LoginAuthState::Authenticated {
            identifier: "ada@example.com".to_string(),
        };
        let debug_state = format!("{authenticated:?}");
        assert!(debug_state.contains("ada@example.com"));
        assert!(!debug_state.contains("password"));
        assert_eq!(
            authenticated,
            LoginAuthState::Authenticated {
                identifier: "ada@example.com".to_string(),
            }
        );

        let failed = LoginAuthState::Failed {
            message: "Incorrect email or password.".to_string(),
        };
        assert!(!format!("{failed:?}").contains("secret"));
        assert_eq!(LoginAuthState::default(), LoginAuthState::Idle);
    }

    /// Exposes the reveal signal to tests without a serialized mouse event converter.
    pub(super) type RevealSlot = std::rc::Rc<std::cell::Cell<Option<Signal<bool>>>>;

    fn reveal_password(dom: &mut VirtualDom) {
        let slot = RevealSlot::default();
        dom.provide_root_context(slot.clone());
        dom.rebuild_in_place();
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_runtime(|| slot.get().unwrap().toggle());
        assert_password_state(dom, true);
    }

    fn assert_password_state(dom: &mut VirtualDom, revealed: bool) {
        // Flush the render, the async wake + effect it schedules, and the resulting state rerender.
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(dom);
        let kind = if revealed { "text" } else { "password" };
        assert!(html.contains(&format!(r#"type="{kind}""#)), "{html}");
        assert!(
            html.contains(&format!(r#"aria-pressed="{revealed}""#)),
            "{html}"
        );
    }

    #[test]
    fn uncontrolled_password_stays_revealed_across_effects_and_rerenders() {
        static INVALID: GlobalSignal<bool> = Signal::global(|| false);
        let mut dom =
            VirtualDom::new(|| rsx! { PasswordField { id: "standalone", invalid: INVALID() } });
        reveal_password(&mut dom);
        dom.in_runtime(|| INVALID.signal().set(true));
        assert_password_state(&mut dom, true);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"aria-invalid="true""#));
        assert!(!html.contains(" value="), "{html}");
    }

    #[test]
    fn controlled_password_hides_only_when_cleared() {
        static VALUE: GlobalSignal<String> = Signal::global(|| "secret".into());
        let mut dom =
            VirtualDom::new(|| rsx! { PasswordField { id: "controlled", value: VALUE.signal() } });
        reveal_password(&mut dom);
        dom.in_runtime(|| VALUE.signal().set("changed".into()));
        assert_password_state(&mut dom, true);
        dom.in_runtime(|| VALUE.signal().set(String::new()));
        assert_password_state(&mut dom, false);
        assert!(dioxus_ssr::render(&dom).contains(r#"value="""#));
    }

    #[test]
    fn login_block_renders_idle_authenticated_and_failed_states() {
        let mut dom = VirtualDom::new(|| {
            let idle = use_signal(LoginAuthState::default);
            let authenticated = use_signal(|| LoginAuthState::Authenticated {
                identifier: "ada@example.com".to_string(),
            });
            let failed = use_signal(|| LoginAuthState::Failed {
                message: "Incorrect email or password.".to_string(),
            });
            rsx! {
                LoginBlock {
                    auth_state: idle,
                    on_submit: Callback::new(move |_: LoginCredentials| {}),
                    on_sign_out: Some(Callback::new(move |()| {})),
                    identifier_id: "login-email",
                    password_id: "login-password",
                    error_summary_id: "login-error-summary",
                    test_id_prefix: "login",
                }
                LoginBlock {
                    auth_state: authenticated,
                    on_submit: Callback::new(move |_: LoginCredentials| {}),
                    on_sign_out: Some(Callback::new(move |()| {})),
                    test_id_prefix: "auth",
                }
                LoginBlock {
                    auth_state: failed,
                    on_submit: Callback::new(move |_: LoginCredentials| {}),
                    on_retry: Some(Callback::new(move |()| {})),
                    error_summary_id: "failed-error-summary",
                    test_id_prefix: "fail",
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            "v-block-login",
            "v-block-card",
            "data-testid=\"login-email\"",
            "data-testid=\"login-password\"",
            "data-testid=\"login-reveal-toggle\"",
            "data-testid=\"login-submit\"",
            "id=\"login-email\"",
            "id=\"login-password\"",
            "type=\"password\"",
            "aria-pressed=\"false\"",
            "data-testid=\"auth-authenticated-banner\"",
            "data-testid=\"auth-sign-out\"",
            "Authenticated as ada@example.com",
            "data-testid=\"fail-error-summary\"",
            "id=\"failed-error-summary\"",
            "data-testid=\"fail-retry\"",
            "Incorrect email or password.",
        ] {
            assert!(html.contains(part), "missing {part} in {html}");
        }
        assert!(!html.contains("auth-submit"));
        assert_eq!(html.matches("<form ").count(), 2);
        assert_eq!(html.matches(r#"method="post""#).count(), 2);
        assert!(!html.contains(r#"method="get""#));
        assert!(!html.contains("username=") && !html.contains("password="));
        for id in ["login-submit", "fail-submit"] {
            let button = html
                .split("<button ")
                .skip(1)
                .filter_map(|s| s.split_once('>'))
                .map(|(attrs, _)| attrs)
                .find(|attrs| attrs.contains(id))
                .unwrap();
            assert!(button.contains(r#"type="submit""#), "{button}");
            assert!(
                button
                    .split_ascii_whitespace()
                    .any(|attr| attr == "disabled" || attr.starts_with("disabled=")),
                "{button}"
            );
            assert!(button.contains(r#"aria-disabled="true""#), "{button}");
        }
    }
}
