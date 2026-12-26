use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut value = use_signal(|| 1240.75);
    let row = "display:flex;flex-wrap:wrap;gap:24px;align-items:baseline;margin-bottom:16px";
    let usd = NumberFormatOptions {
        style: Some(NumberFormatStyle::Currency),
        currency: Some("USD".into()),
        ..Default::default()
    };
    let de_frac = NumberFormatOptions {
        minimum_fraction_digits: Some(2),
        ..Default::default()
    };
    let ar_frac = NumberFormatOptions {
        minimum_fraction_digits: Some(2),
        ..Default::default()
    };
    let hi_group = NumberFormatOptions {
        use_grouping: Some(true),
        ..Default::default()
    };
    rsx! {
        div { style: "margin-bottom:12px",
            button { id: "update", onclick: move |_| value.set(1876.25), "Update" }
        }
        div { style: row,
            AnimatedNumber { id: "count", value, format: usd.clone() }
            AnimatedNumber { id: "roll", value, from: 0.0, treatment: AnimatedNumberTreatment::Roll, format: usd }
            AnimatedNumber { id: "steps", value, treatment: AnimatedNumberTreatment::Steps, locale: "en-US", format: NumberFormatOptions { minimum_fraction_digits: Some(2), ..Default::default() } }
        }
        div { style: row,
            AnimatedNumber { value: -1250.5, treatment: AnimatedNumberTreatment::Roll, locale: "de-DE", format: de_frac }
            AnimatedNumber { value: 12345.5, locale: "ar-EG", format: ar_frac }
            AnimatedNumber { value: 1234567.0, locale: "hi-IN", format: hi_group }
            AnimatedNumber { value: f64::NAN, fallback: "—" }
        }
        div { "data-flow": "off", style: row,
            AnimatedNumber { id: "quiet", value, treatment: AnimatedNumberTreatment::Roll, locale: "en-US", format: NumberFormatOptions { minimum_fraction_digits: Some(2), ..Default::default() } }
        }
    }
}
