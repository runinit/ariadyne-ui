//! Server-rendered markup of `InputOTP`, `InputOTPGroup`, `InputOTPSlot` and `InputOTPSeparator`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn input_otp_renders_slots_separator_and_input_attributes() {
    let html = render(|| {
        rsx! {
            InputOTP {
                id: "otp",
                max_length: 6,
                default_value: "123",
                "aria-label": "Verification code",
                InputOTPGroup {
                    InputOTPSlot { index: 0 }
                    InputOTPSlot { index: 1 }
                    InputOTPSlot { index: 2 }
                }
                InputOTPSeparator {}
                InputOTPGroup {
                    InputOTPSlot { index: 3 }
                    InputOTPSlot { index: 4 }
                    InputOTPSlot { index: 5 }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<noscript></noscript>"#,
            r#"data-input-otp-container="true""#,
            r#"translate="no""#,
            r#"data-slot="input-otp""#,
            r#"data-part="root""#,
            r#"data-otp="""#,
            r#"data-input-otp="true""#,
            r#"id="otp""#,
            r#"aria-label="Verification code""#,
            r#"autocomplete="one-time-code""#,
            r#"inputmode="numeric""#,
            r#"maxlength="6""#,
            r#"spellcheck="false""#,
            r#"value="123""#,
            r#"data-slot="input-otp-group""#,
            r#"data-flow-fields="auto""#,
            r#"data-slot="input-otp-slot""#,
            r#"data-part="item""#,
            r#"data-state="inactive""#,
            r#"data-slot="input-otp-separator""#,
            r#"role="separator""#,
            "\u{2212}",
        ],
    );
    assert!(
        !html.contains("data-active="),
        "inactive slots must omit data-active: {html}"
    );
    assert!(
        !html.contains("data-input-otp-placeholder-shown"),
        "non-empty input must omit data-input-otp-placeholder-shown: {html}"
    );
}

#[test]
fn controlled_empty_code_overrides_default() {
    let html = render(|| {
        let mut value = use_signal(String::new);
        rsx! {
            InputOTP {
                max_length: 4,
                value,
                default_value: "1234",
                on_value_change: move |next: String| value.set(next),
                aria_label: "Verification code",
            }
        }
    });
    assert_has(
        &html,
        &[r#"value="""#, r#"data-input-otp-placeholder-shown="true""#],
    );
    assert_lacks(&html, &[r#"value="1234""#]);
}

#[test]
fn input_otp_supports_disabled_pattern_placeholder_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            InputOTP {
                max_length: 4,
                disabled: true,
                pattern: REGEXP_ONLY_DIGITS_AND_CHARS,
                input_mode: "text",
                placeholder: Some("ABCD".to_string()),
                container_class: "custom-wrap",
                class: "custom-input",
                autocomplete: "off",
                InputOTPGroup {
                    InputOTPSlot { index: 0, class: "custom-slot" }
                    InputOTPSlot { index: 1 }
                }
                InputOTPSeparator { "/" }
                InputOTPGroup {
                    InputOTPSlot { index: 2 }
                    InputOTPSlot { index: 3 }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-otp custom-wrap""#,
            r#"cursor:default"#,
            r#"class="custom-input""#,
            r#"disabled=true"#,
            r#"inputmode="text""#,
            r#"pattern="^[a-zA-Z0-9]+$""#,
            r#"aria-placeholder="ABCD""#,
            r#"autocomplete="off""#,
            r#"data-input-otp-placeholder-shown="true""#,
            r#"class="custom-slot""#,
            ">/<",
        ],
    );
}

#[test]
fn stylesheet_contains_narrow_viewport_otp_sizing() {
    let css = include_str!("../../../assets/ariadyne.css");
    assert!(
        css.contains(
            "@media (max-width: 360px) {@scope (:root, [data-slot=\"theme-scope\"], [data-slot=\"toast\"]) {\n[data-input-otp-container] {\n    width: 100%;\n    max-width: 100%;\n    padding: 4px;\n    box-sizing: border-box;\n  }\n  .v-otp:where([data-slot=\"input-otp\"], [data-slot^=\"input-otp-\"]) {\n    gap: var(--s-1);\n  }\n  [data-slot=\"input-otp-group\"] {\n    flex: 1 1 0;\n    min-width: 0;\n  }\n  [data-slot=\"input-otp-slot\"] {\n    flex: 1 1 0;\n    min-width: 0;\n    width: auto;\n    max-width: 40px;\n    height: 44px;\n    font-size: var(--fs-lead);\n  }\n}\n\n}"
        ),
        "input-otp stylesheet must include <=360px flexible slot sizing and ring padding"
    );
}
