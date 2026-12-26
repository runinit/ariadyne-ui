use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut query = use_signal(|| "Draft note".to_string());
    let grid = "display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:10px;max-width:760px";

    rsx! {
        div { style: grid,
            Input {
                id: "default-input",
                placeholder: "Your name",
            }
            Input {
                id: "cream-input",
                variant: InputVariant::Cream,
                placeholder: "Cream surface",
            }
            Input {
                id: "sm-input",
                size: InputSize::Sm,
                placeholder: "Small input",
            }
            Input {
                id: "contour-input",
                appearance: FieldAppearance::Contour,
                radius: ControlRadius::Soft,
                default_value: "Contour soft",
            }
            Input {
                id: "editorial-input",
                appearance: FieldAppearance::Editorial,
                default_value: "Editorial line",
            }
            Input {
                id: "inset-input",
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Round,
                default_value: "Inset round",
            }
            Input {
                id: "invalid-input",
                aria_invalid: "true",
                default_value: "bad@",
            }
            Input {
                id: "disabled-input",
                disabled: true,
                default_value: "Locked value",
            }
            InputWrapper {
                id: "wrapper-addon",
                r#as: InputWrapperAs::Label,
                InputAddon {
                    Icon { icon: icons::SEARCH }
                }
                InputControl {
                    id: "addon-control",
                    placeholder: "Search notes",
                }
                InputAffix { class: "-pill", "⌘K" }
            }
            InputWrapper {
                id: "wrapper-clear",
                InputControl {
                    id: "clear-control",
                    placeholder: "Type to search",
                    value: query(),
                    oninput: move |event: FormEvent| query.set(event.value()),
                }
                InputClear {
                    id: "clear-btn",
                    on_clear: move |_| query.set(String::new()),
                }
            }
            InputWrapper {
                id: "wrapper-square",
                appearance: FieldAppearance::Contour,
                radius: ControlRadius::Square,
                InputAffix { "https://" }
                InputControl {
                    id: "url-control",
                    default_value: "cojeev.dev",
                }
                InputAffix { class: "-pill -pink", "Live" }
            }
            InputWrapper {
                id: "wrapper-disabled",
                InputAddon {
                    Icon { icon: icons::LOCK }
                }
                InputControl {
                    id: "disabled-control",
                    disabled: true,
                    default_value: "Disabled wrapper",
                }
            }
        }
    }
}
