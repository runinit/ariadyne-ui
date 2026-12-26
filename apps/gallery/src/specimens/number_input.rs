use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut amount = use_signal(|| Some(24.5));
    let usd = NumberFormatOptions {
        style: Some(NumberFormatStyle::Currency),
        currency: Some("USD".into()),
        ..Default::default()
    };
    let de_frac = NumberFormatOptions {
        minimum_fraction_digits: Some(2),
        ..Default::default()
    };
    let grid = "display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:12px;max-width:760px";
    let field = "display:grid;gap:4px;min-width:0";
    let lbl = "font-size:12px;color:var(--v-text-2)";
    let controls = "display:flex;flex-wrap:wrap;gap:8px;margin-bottom:12px";

    rsx! {
        div { style: controls,
            button {
                id: "add-five",
                r#type: "button",
                onclick: move |_| {
                    let next = amount().unwrap_or(0.0) + 5.0;
                    amount.set(Some(next.min(500.0)));
                },
                "+5"
            }
            button {
                id: "reset-val",
                r#type: "button",
                onclick: move |_| amount.set(Some(24.5)),
                "Reset"
            }
            button {
                id: "clear-val",
                r#type: "button",
                onclick: move |_| amount.set(None),
                "Clear"
            }
        }
        div { style: grid,
            div { style: field,
                label { style: lbl, r#for: "stepper", "Stepper" }
                NumberInput {
                    id: "stepper",
                    appearance: FieldAppearance::Contour,
                    value: Some(amount()),
                    on_value_change: move |next| amount.set(next),
                    min: 0.0,
                    max: 500.0,
                    step: 0.5,
                    format: usd.clone(),
                }
            }
            div { style: field,
                label { style: lbl, r#for: "quantity", "Quantity" }
                NumberInput {
                    id: "quantity",
                    presentation: NumberInputPresentation::Quantity,
                    appearance: FieldAppearance::Inset,
                    radius: ControlRadius::Round,
                    default_value: 12.0,
                    min: 0.0,
                    max: 20.0,
                    step: 1.0,
                }
            }
            div { style: field,
                label { style: lbl, r#for: "scrub", "Scrub" }
                NumberInput {
                    id: "scrub",
                    presentation: NumberInputPresentation::Scrub,
                    appearance: FieldAppearance::Contour,
                    value: Some(amount()),
                    on_value_change: move |next| amount.set(next),
                    min: 0.0,
                    max: 500.0,
                    step: 0.5,
                    format: usd,
                }
            }
            div { style: field,
                label { style: lbl, r#for: "de-input", "Editorial (de-DE)" }
                NumberInput {
                    id: "de-input",
                    appearance: FieldAppearance::Editorial,
                    default_value: 1250.5,
                    locale: "de-DE",
                    step: 0.5,
                    format: de_frac,
                }
            }
            div { style: field,
                label { style: lbl, r#for: "disabled-input", "Disabled" }
                NumberInput {
                    id: "disabled-input",
                    value: Some(Some(0.2)),
                    disabled: true,
                }
            }
            div { style: field,
                label { style: lbl, r#for: "readonly-input", "Readonly" }
                NumberInput {
                    id: "readonly-input",
                    value: Some(Some(8.0)),
                    readonly: true,
                }
            }
            div { style: field,
                label { style: lbl, r#for: "invalid-input", "Invalid" }
                NumberInput {
                    id: "invalid-input",
                    default_value: 5.0,
                    min: 0.0,
                    max: 10.0,
                    aria_invalid: "true",
                }
            }
        }
    }
}
