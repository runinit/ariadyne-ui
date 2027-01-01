//! Server-rendered markup and helper tests for the `login` workflow block.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::blocks::login::{
    DEFAULT_IDENTIFIER_FIELD_ID, DEFAULT_PASSWORD_FIELD_ID, LoginAuthState, LoginBlock,
    LoginCredentials, PasswordField, validate_login_credentials,
};
use dioxus::prelude::*;

#[test]
fn login_block_renders_idle_form_and_prefixed_test_ids() {
    let html = render(|| {
        let auth_state = use_signal(LoginAuthState::default);
        let on_submit = use_callback(|_creds: LoginCredentials| {});
        rsx! {
            LoginBlock {
                auth_state,
                on_submit,
                title: "Welcome back",
                description: "Sign in to your workspace.",
                above_form: rsx! { div { "Demo banner" } },
                footer: rsx! { div { "Need help?" } },
                test_id_prefix: "auth",
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-login",
            "Demo banner",
            "Welcome back",
            "Sign in to your workspace.",
            r#"method="post""#,
            "novalidate",
            &format!(r#"id="{DEFAULT_IDENTIFIER_FIELD_ID}""#),
            &format!(r#"id="{DEFAULT_PASSWORD_FIELD_ID}""#),
            r#"data-testid="auth-email""#,
            r#"data-testid="auth-password""#,
            r#"data-testid="auth-reveal-toggle""#,
            r#"data-testid="auth-submit""#,
            r#"type="password""#,
            r#"aria-pressed="false""#,
            r#"aria-label="Show password""#,
            "Need help?",
        ],
    );
}

#[test]
fn login_block_renders_pending_failed_and_authenticated_states() {
    let pending_html = render(|| {
        let auth_state = use_signal(|| LoginAuthState::Pending);
        let on_submit = use_callback(|_creds: LoginCredentials| {});
        rsx! {
            LoginBlock {
                auth_state,
                on_submit,
                pending_label: "Checking...",
                pending_banner: rsx! { div { "Verifying credentials" } },
            }
        }
    });
    assert_has(&pending_html, &["Checking...", "Verifying credentials"]);

    let failed_html = render(|| {
        let auth_state = use_signal(|| LoginAuthState::Failed {
            message: "Invalid credentials.".to_string(),
        });
        let on_submit = use_callback(|_creds: LoginCredentials| {});
        rsx! {
            LoginBlock {
                auth_state,
                on_submit,
                error_summary_id: "login-err",
                test_id_prefix: "fail",
            }
        }
    });
    assert_has(
        &failed_html,
        &[
            r#"id="login-err""#,
            r#"data-testid="fail-error-summary""#,
            r#"data-testid="fail-retry""#,
            "Invalid credentials.",
        ],
    );

    let auth_html = render(|| {
        let auth_state = use_signal(|| LoginAuthState::Authenticated {
            identifier: "ada@example.com".to_string(),
        });
        let on_submit = use_callback(|_creds: LoginCredentials| {});
        let on_sign_out = use_callback(|()| {});
        rsx! {
            LoginBlock {
                auth_state,
                on_submit,
                on_sign_out: Some(on_sign_out),
                test_id_prefix: "ok",
            }
        }
    });
    assert_has(
        &auth_html,
        &[
            r#"data-testid="ok-authenticated-banner""#,
            r#"data-testid="ok-sign-out""#,
            "ada@example.com",
            "Sign out",
        ],
    );
    assert_lacks(&auth_html, &[r#"type="password""#, r#"method="post""#]);
}

#[test]
fn password_field_and_credentials_redact_secrets() {
    let html = render(|| {
        rsx! {
            PasswordField {
                id: "pw-demo",
                input_test_id: "pw-input",
                toggle_test_id: "pw-toggle",
                value: "secret-value",
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-password-row",
            r#"id="pw-demo""#,
            r#"data-testid="pw-input""#,
            r#"data-testid="pw-toggle""#,
            r#"type="password""#,
            r#"aria-pressed="false""#,
        ],
    );

    let creds = LoginCredentials {
        identifier: "ada@example.com".to_string(),
        password: "super-secret-value".to_string(),
    };
    let debug = format!("{creds:?}");
    assert_has(&debug, &["ada@example.com", "[REDACTED]"]);
    assert_lacks(&debug, &["super-secret-value"]);

    assert!(!validate_login_credentials("bad", "", 8).is_valid());
    assert!(validate_login_credentials("ada@example.com", "12345678", 8).is_valid());
}
