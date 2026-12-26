use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut selected = use_signal(|| "b".to_string());
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-bottom:16px";
    rsx! {
        div { style: row,
            NativeSelect {
                id: "basic",
                aria_label: "Fruit",
                value: "{selected}",
                onchange: move |e: FormEvent| selected.set(e.value()),
                NativeSelectOption { value: "a", selected: selected() == "a", "Apple" }
                NativeSelectOption { value: "b", selected: selected() == "b", "Berry" }
                NativeSelectOption { value: "c", disabled: true, "Citrus" }
            }
            NativeSelect { variant: NativeSelectVariant::Ink, aria_label: "Theme",
                NativeSelectOptGroup { label: "Paper",
                    NativeSelectOption { value: "warm", "Warm" }
                    NativeSelectOption { value: "cool", "Cool" }
                }
            }
            NativeSelect { disabled: true, aria_label: "Locked",
                NativeSelectOption { value: "x", "Locked" }
            }
        }
        div { style: row,
            NativeSelect { appearance: FieldAppearance::Contour, radius: ControlRadius::Soft, aria_label: "Contour",
                NativeSelectOption { value: "1", "Contour soft" }
            }
            NativeSelect { appearance: FieldAppearance::Editorial, aria_label: "Editorial",
                NativeSelectOption { value: "2", "Editorial" }
            }
            NativeSelect { appearance: FieldAppearance::Inset, aria_label: "Inset",
                NativeSelectOption { value: "3", "Inset" }
            }
        }
        div { style: row,
            NativeSelect { size: 3, aria_label: "Listbox",
                NativeSelectOption { value: "1", "One" }
                NativeSelectOption { value: "2", "Two" }
                NativeSelectOption { value: "3", "Three" }
            }
            span { id: "value", "{selected}" }
        }
    }
}
