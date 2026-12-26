use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_options() -> Vec<MultiSelectOption> {
    vec![
        MultiSelectOption::new("writing", "Writing"),
        MultiSelectOption::new("research", "Research"),
        MultiSelectOption::new("design", "Design"),
        MultiSelectOption::new("archive", "Archive").disabled(true),
        MultiSelectOption::new("planning", "Planning"),
        MultiSelectOption::new("review", "Review"),
        MultiSelectOption::new("notes", "Notes"),
        MultiSelectOption::new("launch", "Launch"),
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut presentation = use_signal(|| MultiSelectPresentation::Tokens);
    let mut selected = use_signal(|| {
        vec![
            "writing".to_string(),
            "archive".to_string(),
            "retired".to_string(),
        ]
    });

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:720px;min-width:0",
            div { style: "display:flex;flex-wrap:wrap;gap:8px",
                Button {
                    id: "mode-tokens",
                    size: ButtonSize::Sm,
                    variant: if presentation() == MultiSelectPresentation::Tokens {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(MultiSelectPresentation::Tokens),
                    "Tokens"
                }
                Button {
                    id: "mode-summary",
                    size: ButtonSize::Sm,
                    variant: if presentation() == MultiSelectPresentation::Summary {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(MultiSelectPresentation::Summary),
                    "Summary"
                }
                Button {
                    id: "mode-checklist",
                    size: ButtonSize::Sm,
                    variant: if presentation() == MultiSelectPresentation::Checklist {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| presentation.set(MultiSelectPresentation::Checklist),
                    "Checklist"
                }
            }
            MultiSelect {
                id: "ms-main",
                label: "Workspaces",
                name: "workspaces",
                presentation,
                appearance: FieldAppearance::Contour,
                options: sample_options(),
                value: Some(selected()),
                on_value_change: move |next| selected.set(next),
                description: "Choose any number. Archive is locked.",
                error: "Review unavailable selections.",
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:12px;min-width:0",
                MultiSelect {
                    id: "ms-summary",
                    label: "Summary view",
                    presentation: MultiSelectPresentation::Summary,
                    appearance: FieldAppearance::Inset,
                    radius: ControlRadius::Soft,
                    options: sample_options(),
                    default_value: vec!["writing".to_string(), "research".to_string(), "design".to_string()],
                }
                MultiSelect {
                    id: "ms-disabled",
                    label: "Locked team",
                    presentation: MultiSelectPresentation::Summary,
                    options: sample_options(),
                    default_value: vec!["writing".to_string()],
                    disabled: true,
                }
            }
        }
    }
}
