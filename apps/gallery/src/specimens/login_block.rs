use ariadyne_ui::blocks::{LoginAuthState, LoginBlock, LoginCredentials};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut auth = use_signal(LoginAuthState::default);
    let mut result = use_signal(String::new);
    let submit = use_callback(move |credentials: LoginCredentials| {
        let identifier = credentials.identifier;
        let length = credentials.password.chars().count();
        result.set(format!("{identifier} ({length} characters)"));
        auth.set(LoginAuthState::Authenticated { identifier });
    });
    let reset = use_callback(move |()| {
        auth.set(LoginAuthState::Idle);
        result.set(String::new());
    });

    rsx! {
        LoginBlock {
            auth_state: auth,
            on_submit: submit,
            on_retry: Some(reset),
            on_sign_out: Some(reset),
            identifier_id: "hydrate-login-email",
            password_id: "hydrate-login-password",
            error_summary_id: "hydrate-login-errors",
            test_id_prefix: "hydrate-login",
        }
        p { role: "status", "data-testid": "login-specimen-result", "{result}" }
    }
}
