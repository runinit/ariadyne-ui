use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut code = use_signal(String::new);
    let mut completed = use_signal(|| false);
    let stack = "display:grid;gap:16px;justify-items:start";
    rsx! {
        div { style: stack,
            InputOTP {
                id: "otp",
                max_length: 6,
                "aria-label": "Verification code",
                value: Some(code()),
                on_change: move |next: String| {
                    if next.len() < 6 {
                        completed.set(false);
                    }
                    code.set(next);
                },
                on_complete: move |_| completed.set(true),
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
            InputOTP {
                id: "prefilled",
                max_length: 6,
                "aria-label": "Prefilled code",
                default_value: "123456".to_string(),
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
            InputOTP {
                id: "disabled",
                max_length: 4,
                "aria-label": "Disabled code",
                default_value: "12".to_string(),
                disabled: true,
                InputOTPGroup {
                    InputOTPSlot { index: 0 }
                    InputOTPSlot { index: 1 }
                    InputOTPSlot { index: 2 }
                    InputOTPSlot { index: 3 }
                }
            }
            InputOTP {
                id: "alnum",
                max_length: 4,
                "aria-label": "Alphanumeric code",
                pattern: REGEXP_ONLY_DIGITS_AND_CHARS,
                input_mode: "text",
                default_value: "A1".to_string(),
                InputOTPGroup {
                    InputOTPSlot { index: 0 }
                    InputOTPSlot { index: 1 }
                    InputOTPSlot { index: 2 }
                    InputOTPSlot { index: 3 }
                }
            }
            div {
                id: "otp-status",
                style: "font-size:var(--fs-small);color:var(--v-text-2)",
                "Value: {code} ({completed})"
            }
        }
    }
}
