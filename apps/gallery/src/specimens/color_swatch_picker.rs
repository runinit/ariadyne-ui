use ariadyne_ui::{
    theme::Rgb,
    ui::{Button, ButtonSize, ColorSwatchPicker, Direction, SwatchOption},
};
use dioxus::prelude::*;

const OCEAN: Rgb = Rgb::new(38, 93, 131);
const GROVE: Rgb = Rgb::new(54, 118, 96);

fn palette() -> Vec<SwatchOption> {
    vec![
        SwatchOption::new("Ocean", OCEAN),
        SwatchOption {
            disabled: true,
            ..SwatchOption::new("Clay", Rgb::new(189, 100, 60))
        },
        SwatchOption::new("Grove", GROVE),
        SwatchOption::new("Snow", Rgb::WHITE),
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut color = use_signal(|| Some(OCEAN));
    let mut disabled = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:var(--s-5);min-width:0",
            form { id: "swatch-form",
                ColorSwatchPicker {
                    id: "swatch-controlled",
                    label: "Accent",
                    options: palette(),
                    value: color,
                    on_value_change: move |next| color.set(next),
                    disabled,
                    name: "accent",
                }
                output { id: "swatch-status", {color().map(Rgb::to_hex)} }
            }
            Button {
                size: ButtonSize::Lg,
                id: "swatch-toggle",
                onclick: move |_| disabled.toggle(),
                if disabled() { "Enable accent" } else { "Disable accent" }
            }
            Direction {
                ColorSwatchPicker {
                    id: "swatch-default",
                    label: "Right to left",
                    options: palette(),
                    default_value: GROVE,
                }
            }
            ColorSwatchPicker {
                id: "swatch-custom",
                label: "Custom starting colour",
                options: palette(),
                default_value: Rgb::BLACK,
            }
        }
    }
}
