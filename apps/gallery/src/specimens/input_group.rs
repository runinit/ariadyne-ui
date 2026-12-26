use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut address = use_signal(|| "personal-space".to_string());
    let mut saved = use_signal(String::new);
    let mut note = use_signal(String::new);
    let mut sent = use_signal(|| false);

    let stack = "display:grid;grid-template-columns:minmax(0,1fr);gap:10px;max-width:640px";
    let status_style = "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)";
    let address_empty = address().trim().is_empty();
    let note_empty = note().trim().is_empty();
    let status_text = if *sent.read() {
        "Instruction added locally.".to_string()
    } else if !saved.read().is_empty() {
        format!("Saved notes / {}", saved.read())
    } else {
        "Choose a short, memorable address.".to_string()
    };

    rsx! {
        div { style: stack,
            InputGroup { id: "address-group",
                InputGroupAddon {
                    InputGroupText { "notes /" }
                }
                InputGroupInput {
                    id: "address-input",
                    aria_label: "Workspace address",
                    value: address(),
                    oninput: move |event: FormEvent| {
                        address.set(event.value());
                        sent.set(false);
                    },
                }
                InputGroupAddon {
                    InputGroupButton {
                        id: "save-btn",
                        disabled: address_empty,
                        onclick: move |_| {
                            saved.set(address());
                            sent.set(false);
                        },
                        "Save"
                    }
                }
            }
            InputGroup {
                id: "contour-group",
                appearance: FieldAppearance::Contour,
                radius: ControlRadius::Soft,
                Icon { icon: icons::SEARCH }
                InputGroupInput {
                    id: "contour-input",
                    aria_label: "Filter notes",
                    placeholder: "Filter notes",
                }
                InputGroupButton {
                    id: "contour-btn",
                    variant: ButtonVariant::Accent,
                    "Find"
                }
            }
            InputGroup {
                id: "editorial-group",
                appearance: FieldAppearance::Editorial,
                radius: ControlRadius::Square,
                InputGroupText { "https://" }
                InputGroupInput {
                    id: "editorial-input",
                    aria_label: "Custom domain",
                    default_value: "cojeev.dev",
                }
                InputGroupText { ".org" }
            }
            InputGroup {
                id: "inset-group",
                appearance: FieldAppearance::Inset,
                radius: ControlRadius::Round,
                InputGroupInput {
                    id: "inset-input",
                    aria_label: "Read only preview",
                    disabled: true,
                    default_value: "Locked value",
                }
                InputGroupButton {
                    id: "inset-btn",
                    disabled: true,
                    "Locked"
                }
            }
            InputGroup { id: "textarea-group",
                InputGroupTextarea {
                    id: "note-input",
                    aria_label: "Instruction",
                    rows: 3,
                    placeholder: "Describe what to watch for...",
                    value: note(),
                    oninput: move |event: FormEvent| {
                        note.set(event.value());
                        sent.set(false);
                    },
                }
                InputGroupButton {
                    id: "note-btn",
                    disabled: note_empty,
                    onclick: move |_| sent.set(true),
                    "Add note"
                }
            }
            InputSearch { id: "search-row",
                InputSearchDisk { id: "search-disk",
                    Icon { icon: icons::SEARCH }
                }
                InputWrapper { id: "search-wrapper",
                    InputControl {
                        id: "search-input",
                        aria_label: "Search workspace",
                        placeholder: "Search workspace",
                    }
                }
                InputSearchScope { id: "search-scope",
                    Badge { "All" }
                    Badge { variant: BadgeVariant::Dashed, "⌘K" }
                }
            }
            p { id: "group-status", role: "status", style: status_style, "{status_text}" }
        }
    }
}
