//! Login block recipes: centered card login wrapping `LoginBlock` and a split SSO + email login.

use super::Recipe;
use ariadyne_ui::{
    blocks::{LoginAuthState, LoginBlock, LoginCredentials, validate_login_credentials},
    ui::{
        Alert, AlertBody, AlertDescription, AlertIcon, AlertTitle, AlertVariant, Badge, BadgeSize,
        BadgeVariant, Button, ButtonSize, ButtonType, ButtonVariant, Card, CardContent,
        CardDescription, CardHeader, CardTitle, CardVariant, Container, ContainerSize, Field,
        FieldError, FieldLabel, Grid, GridStackBelow, Icon, IconSize, Inline, Input, LayoutAlign,
        LayoutJustify, Separator, Space, Stack, icons,
    },
};
use dioxus::prelude::*;

/// Curated login layout recipes (docs-only editable RSX).
pub(crate) const RECIPES: &[Recipe] = &[
    Recipe {
        id: "login-centered",
        family: "Login",
        title: "Centered card login",
        summary: "Reading-width Container centering LoginBlock with local auth state transitions and error simulation.",
        code: CENTERED_CODE,
    },
    Recipe {
        id: "login-split",
        family: "Login",
        title: "Split brand & SSO login",
        summary: "Two-column Grid pairing an ink brand panel with SSO callback buttons and an email fallback form.",
        code: SPLIT_CODE,
    },
];

/// Renders the live preview for a login recipe by `id`.
pub(crate) fn render(id: &str) -> Element {
    match id {
        "login-centered" => rsx! { CenteredLoginPreview {} },
        "login-split" => rsx! { SplitLoginPreview {} },
        _ => rsx! {},
    }
}

const CENTERED_CODE: &str = r#"use ariadyne_ui::{
    blocks::{LoginAuthState, LoginBlock, LoginCredentials},
    ui::{Container, ContainerSize, LayoutAlign, Space, Stack},
};
use dioxus::prelude::*;

let mut auth = use_signal(LoginAuthState::default);
let on_submit = use_callback(move |creds: LoginCredentials| {
    auth.set(LoginAuthState::Authenticated {
        identifier: creds.identifier,
    });
});
let on_reset = use_callback(move |()| auth.set(LoginAuthState::Idle));

rsx! {
    Container { size: ContainerSize::Reading, padded: false,
        Stack { gap: Space::Md, align: Some(LayoutAlign::Center),
            div { style: "width:min(100%,26rem)",
                LoginBlock {
                    auth_state: auth,
                    on_submit,
                    on_retry: Some(on_reset),
                    on_sign_out: Some(on_reset),
                    identifier_id: "centered-login-email",
                    password_id: "centered-login-password",
                    error_summary_id: "centered-login-errors",
                }
            }
        }
    }
}"#;

const SPLIT_CODE: &str = r#"use ariadyne_ui::{
    blocks::validate_login_credentials,
    ui::{
        Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonType, ButtonVariant, Card,
        CardContent, CardDescription, CardHeader, CardTitle, CardVariant, Field, FieldLabel, Grid,
        GridStackBelow, Icon, IconSize, Inline, Input, LayoutAlign, Separator, Space, Stack, icons,
    },
};
use dioxus::prelude::*;

let mut email = use_signal(String::new);
let mut password = use_signal(String::new);
let mut status = use_signal(String::new);

rsx! {
    Grid {
        columns: Some(2),
        stack_below: Some(GridStackBelow::Md),
        gap: Space::Lg,
        align: Some(LayoutAlign::Stretch),
        Card { variant: CardVariant::Ink,
            CardHeader {
                Stack { gap: Space::Sm,
                    Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Team Workspace" }
                    CardTitle { "Ship calm releases." }
                    CardDescription { "Single sign-on and local-first audit logs out of the box." }
                }
            }
            CardContent {
                Stack { gap: Space::Sm,
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                        Icon { icon: icons::SHIELD_CHECK, size: IconSize::Sm }
                        span { "Hardware key & SSO ready" }
                    }
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                        Icon { icon: icons::KEY_ROUND, size: IconSize::Sm }
                        span { "No credentials written to storage" }
                    }
                }
            }
        }
        Card {
            CardHeader {
                CardTitle { "Welcome back" }
                CardDescription { "Choose a provider or continue with email." }
            }
            CardContent {
                Stack { gap: Space::Md,
                    Grid { columns: Some(2), stack_below: Some(GridStackBelow::Sm), gap: Space::Sm,
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| status.set("GitHub SSO callback simulated.".into()),
                            Icon { icon: icons::GITHUB, size: IconSize::Sm }
                            "GitHub"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| status.set("SAML SSO callback simulated.".into()),
                            Icon { icon: icons::KEY_ROUND, size: IconSize::Sm }
                            "SSO / SAML"
                        }
                    }
                    Separator { decorative: true }
                    form {
                        novalidate: true,
                        onsubmit: move |e: FormEvent| {
                            e.prevent_default();
                            let check = validate_login_credentials(&email(), &password(), 8);
                            if check.is_valid() {
                                status.set(format!("Signed in locally as {}.", email().trim()));
                                password.set(String::new());
                            } else {
                                status.set("Check email and password.".into());
                            }
                        },
                        Stack { gap: Space::Sm,
                            Field { control_id: "split-login-email",
                                FieldLabel { "Work email" }
                                Input {
                                    id: "split-login-email",
                                    r#type: "email",
                                    value: email,
                                    oninput: move |e: FormEvent| email.set(e.value()),
                                }
                            }
                            Field { control_id: "split-login-password",
                                FieldLabel { "Password" }
                                Input {
                                    id: "split-login-password",
                                    r#type: "password",
                                    value: password,
                                    oninput: move |e: FormEvent| password.set(e.value()),
                                }
                            }
                            Button { r#type: ButtonType::Submit, variant: ButtonVariant::Accent, full_width: true, "Continue" }
                        }
                    }
                    if !status().is_empty() {
                        p { role: "status", "{status}" }
                    }
                }
            }
        }
    }
}"#;

#[component]
fn CenteredLoginPreview() -> Element {
    let mut auth = use_signal(LoginAuthState::default);
    let on_submit = use_callback(move |credentials: LoginCredentials| {
        auth.set(LoginAuthState::Authenticated {
            identifier: credentials.identifier,
        });
    });
    let on_reset = use_callback(move |()| auth.set(LoginAuthState::Idle));

    rsx! {
        Container { size: ContainerSize::Reading, padded: false,
            Stack { gap: Space::Md, align: Some(LayoutAlign::Center),
                Inline {
                    gap: Space::Xs,
                    justify: Some(LayoutJustify::Center),
                    align: Some(LayoutAlign::Center),
                    wrap: true,
                    Button {
                        size: ButtonSize::Sm,
                        variant: if matches!(auth(), LoginAuthState::Idle) {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Outline
                        },
                        onclick: move |_| auth.set(LoginAuthState::Idle),
                        "Idle"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: if matches!(auth(), LoginAuthState::Failed { .. }) {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Outline
                        },
                        onclick: move |_| auth.set(LoginAuthState::Failed {
                            message: "Sample invalid credentials state (local only).".to_string(),
                        }),
                        "Simulate error"
                    }
                }
                div { style: "width:min(100%,26rem)",
                    LoginBlock {
                        auth_state: auth,
                        on_submit,
                        on_retry: Some(on_reset),
                        on_sign_out: Some(on_reset),
                        identifier_id: "recipe-login-centered-email",
                        password_id: "recipe-login-centered-password",
                        error_summary_id: "recipe-login-centered-errors",
                    }
                }
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum SplitAuthStatus {
    #[default]
    Idle,
    Error(String),
    SignedIn(String),
}

#[component]
fn SplitLoginPreview() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut email_error = use_signal(|| None::<&'static str>);
    let mut password_error = use_signal(|| None::<&'static str>);
    let mut status = use_signal(SplitAuthStatus::default);

    rsx! {
        Container { size: ContainerSize::Standard, padded: false,
            Grid {
                columns: Some(2),
                stack_below: Some(GridStackBelow::Md),
                gap: Space::Lg,
                align: Some(LayoutAlign::Stretch),
                Card { variant: CardVariant::Ink,
                    CardHeader {
                        Stack { gap: Space::Sm,
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Ariadyne Cloud" }
                            }
                            CardTitle { "Calm authentication for product teams." }
                            CardDescription {
                                "Pairs an editorial brand surface with single sign-on callbacks and accessible email fallback."
                            }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Sm,
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                Icon { icon: icons::SHIELD_CHECK, size: IconSize::Sm }
                                span { style: "font-size:var(--fs-meta)", "Passkey and SAML ready" }
                            }
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                Icon { icon: icons::KEY_ROUND, size: IconSize::Sm }
                                span { style: "font-size:var(--fs-meta)", "Local-only demo; zero network calls" }
                            }
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                Icon { icon: icons::LOCK, size: IconSize::Sm }
                                span { style: "font-size:var(--fs-meta)", "Passwords cleared on simulated sign-in" }
                            }
                        }
                    }
                }
                Card {
                    CardHeader {
                        Stack { gap: Space::Xs,
                            CardTitle { "Sign in to workspace" }
                            CardDescription { "Use a connected identity provider or enter your email." }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Md,
                            Grid {
                                columns: Some(2),
                                stack_below: Some(GridStackBelow::Sm),
                                gap: Space::Sm,
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    full_width: true,
                                    onclick: move |_| {
                                        email_error.set(None);
                                        password_error.set(None);
                                        password.set(String::new());
                                        status.set(SplitAuthStatus::SignedIn(
                                            "GitHub SSO callback simulated locally.".to_string(),
                                        ));
                                    },
                                    Icon { icon: icons::GITHUB, size: IconSize::Sm }
                                    "GitHub"
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    full_width: true,
                                    onclick: move |_| {
                                        email_error.set(None);
                                        password_error.set(None);
                                        password.set(String::new());
                                        status.set(SplitAuthStatus::SignedIn(
                                            "SAML SSO callback simulated locally.".to_string(),
                                        ));
                                    },
                                    Icon { icon: icons::KEY_ROUND, size: IconSize::Sm }
                                    "SSO / SAML"
                                }
                            }
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                Separator { decorative: true, style: "flex:1" }
                                span { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "or email" }
                                Separator { decorative: true, style: "flex:1" }
                            }
                            form {
                                novalidate: true,
                                onsubmit: move |e: FormEvent| {
                                    e.prevent_default();
                                    let trimmed = email().trim().to_string();
                                    let result = validate_login_credentials(&trimmed, &password(), 8);
                                    email_error.set(result.identifier_error);
                                    password_error.set(result.password_error);
                                    if result.is_valid() {
                                        password.set(String::new());
                                        status.set(SplitAuthStatus::SignedIn(format!(
                                            "Signed in locally as {trimmed}."
                                        )));
                                    } else {
                                        status.set(SplitAuthStatus::Error(
                                            "Fix the highlighted fields to continue.".to_string(),
                                        ));
                                    }
                                },
                                Stack { gap: Space::Sm,
                                    Field {
                                        control_id: "recipe-login-split-email",
                                        invalid: email_error().is_some(),
                                        FieldLabel { "Work email" }
                                        Input {
                                            id: "recipe-login-split-email",
                                            r#type: "email",
                                            placeholder: "alex@example.com",
                                            value: email,
                                            oninput: move |e: FormEvent| {
                                                email.set(e.value());
                                                if email_error().is_some() {
                                                    email_error.set(None);
                                                }
                                            },
                                        }
                                        if let Some(err) = email_error() {
                                            FieldError { "{err}" }
                                        }
                                    }
                                    Field {
                                        control_id: "recipe-login-split-password",
                                        invalid: password_error().is_some(),
                                        FieldLabel { "Password" }
                                        Input {
                                            id: "recipe-login-split-password",
                                            r#type: "password",
                                            placeholder: "At least 8 characters",
                                            value: password,
                                            oninput: move |e: FormEvent| {
                                                password.set(e.value());
                                                if password_error().is_some() {
                                                    password_error.set(None);
                                                }
                                            },
                                        }
                                        if let Some(err) = password_error() {
                                            FieldError { "{err}" }
                                        }
                                    }
                                    Button {
                                        r#type: ButtonType::Submit,
                                        variant: ButtonVariant::Accent,
                                        full_width: true,
                                        "Continue with email"
                                    }
                                }
                            }
                            match status() {
                                SplitAuthStatus::Idle => rsx! {},
                                SplitAuthStatus::Error(msg) => rsx! {
                                    Alert { id: "recipe-login-split-status", variant: AlertVariant::Danger,
                                        AlertIcon { Icon { icon: icons::ALERT_CIRCLE, size: IconSize::Sm } }
                                        AlertBody {
                                            AlertTitle { "Validation needed" }
                                            AlertDescription { "{msg}" }
                                        }
                                    }
                                },
                                SplitAuthStatus::SignedIn(msg) => rsx! {
                                    Alert { id: "recipe-login-split-status", variant: AlertVariant::Ok, role: "status",
                                        AlertIcon { Icon { icon: icons::CHECK_CIRCLE, size: IconSize::Sm } }
                                        AlertBody {
                                            AlertTitle { "Local session active" }
                                            AlertDescription { "{msg}" }
                                        }
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}
