use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut rhythm = use_signal(|| Some("daily".to_string()));
    let mut wed = use_signal(|| false);
    let answered =
        f64::from(u8::from(rhythm().is_some())) + f64::from(u8::from(wed()));

    rsx! {
        form {
            id: "quest-form",
            onsubmit: move |e: FormEvent| e.prevent_default(),
            Questionnaire { style: "gap:12px",
                QuestionnaireProgress { value: answered, total: 2.0 }
                QuestionnaireQuestion { style: "gap:8px",
                    legend { style: "margin-bottom:4px;font-weight:var(--fw-semibold)", "Working rhythm" }
                    QuestionnaireOptions {
                        id: "rhythm-group",
                        name: Some("rhythm".to_string()),
                        aria_label: "Working rhythm",
                        value: rhythm(),
                        on_value_change: move |next| rhythm.set(Some(next)),
                        QuestionnaireOption {
                            id: "opt-daily",
                            value: "daily",
                            QuestionnaireOptionBody {
                                b { "Daily" }
                                small { "Short check-in" }
                            }
                        }
                        QuestionnaireOption {
                            id: "opt-locked",
                            value: "locked",
                            disabled: true,
                            QuestionnaireOptionBody {
                                b { "Locked" }
                                small { "Unavailable" }
                            }
                        }
                        QuestionnaireOption {
                            id: "opt-weekly",
                            value: "weekly",
                            selector_shape: SelectorShape::Pebble,
                            selector_tone: SelectorTone::Blue,
                            QuestionnaireOptionBody {
                                b { "Weekly" }
                                small { "Friday note" }
                            }
                        }
                    }
                }
                QuestionnaireWeekdays { id: "weekdays",
                    for (code, label, is_wed) in [
                        ("M", "Monday", false),
                        ("T", "Tuesday", false),
                        ("W", "Wednesday", true),
                        ("Th", "Thursday", false),
                        ("F", "Friday", false),
                        ("S", "Saturday", false),
                        ("Su", "Sunday", false),
                    ] {
                        if is_wed {
                            QuestionnaireWeekday {
                                key: "{code}",
                                id: "day-wed",
                                input {
                                    r#type: "checkbox",
                                    name: "days",
                                    value: code,
                                    "aria-label": label,
                                    checked: wed(),
                                    onchange: move |e: FormEvent| wed.set(e.data().checked()),
                                }
                                "{code}"
                            }
                        } else {
                            QuestionnaireWeekday {
                                key: "{code}",
                                input {
                                    r#type: "checkbox",
                                    name: "days",
                                    value: code,
                                    "aria-label": label,
                                }
                                "{code}"
                            }
                        }
                    }
                }
            }
        }
        div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:12px;margin-top:14px",
            Questionnaire {
                presentation: QuestionnairePresentation::Stacked,
                radius: ControlRadius::Soft,
                QuestionnaireQuestion { style: "gap:8px;padding-bottom:12px",
                    legend { style: "margin-bottom:0", "Stacked" }
                    QuestionnaireLabel { "Pace" }
                    QuestionnaireOptions {
                        name: Some("stacked-pace".to_string()),
                        aria_label: "Stacked pace",
                        default_value: Some("calm".to_string()),
                        QuestionnaireOption {
                            value: "calm",
                            style: "min-height:56px;padding:8px 12px",
                            QuestionnaireOptionBody { b { "Calm" } }
                        }
                    }
                }
            }
            Questionnaire {
                presentation: QuestionnairePresentation::Journey,
                QuestionnaireQuestion { style: "gap:8px;padding-bottom:12px",
                    legend { style: "margin-bottom:0", "Journey" }
                    QuestionnaireLabel { "Step" }
                    QuestionnaireOptions {
                        name: Some("journey-step".to_string()),
                        aria_label: "Journey step",
                        default_value: Some("now".to_string()),
                        selector_shape: SelectorShape::Flower,
                        selector_tone: SelectorTone::Olive,
                        QuestionnaireOption {
                            value: "now",
                            style: "min-height:56px;padding:8px 12px",
                            QuestionnaireOptionBody { b { "Now" } }
                        }
                    }
                }
            }
            Questionnaire {
                presentation: QuestionnairePresentation::Worksheet,
                QuestionnaireQuestion { style: "gap:8px;padding-bottom:12px",
                    legend { style: "margin-bottom:0", "Worksheet" }
                    QuestionnaireLabel { "Scope" }
                    QuestionnaireOptions {
                        name: Some("worksheet-scope".to_string()),
                        aria_label: "Worksheet scope",
                        default_value: Some("team".to_string()),
                        selector_shape: SelectorShape::Circle,
                        selector_tone: SelectorTone::Yellow,
                        QuestionnaireOption {
                            value: "team",
                            style: "min-height:56px;padding:8px 12px",
                            QuestionnaireOptionBody { b { "Team" } }
                        }
                    }
                }
            }
        }
    }
}
