use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn label_for(value: &str) -> &'static str {
    match value {
        "daily" => "Daily",
        "weekly" => "Weekly",
        "monthly" => "Monthly",
        "quarterly" => "Quarterly",
        "off" => "Off",
        _ => "",
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut rhythm = use_signal(|| "daily".to_string());
    let mut placeholder_val = use_signal(String::new);
    let mut rich_val = use_signal(|| "weekly".to_string());

    rsx! {
        div {
            style: "display:flex;flex-direction:column;gap:20px;max-width:520px",
            div {
                style: "display:flex;flex-wrap:wrap;gap:12px;align-items:flex-end",
                div {
                    style: "display:grid;gap:6px;min-width:190px",
                    Label { r#for: "sel-main", "Review rhythm" }
                    Select {
                        value: Some(rhythm()),
                        on_value_change: move |next| rhythm.set(next),
                        SelectTrigger {
                            id: "sel-main",
                            SelectValue {
                                placeholder: "Choose a rhythm",
                                {(!rhythm().is_empty()).then(|| rsx! { "{label_for(&rhythm())}" })}
                            }
                        }
                        SelectContent {
                            SelectGroup {
                                SelectLabel { "Schedule" }
                                SelectItem { value: "daily", adornment: ItemAdornmentValue::None, "Daily" }
                                SelectItem { value: "weekly", adornment: ItemAdornmentValue::None, "Weekly" }
                                SelectItem { value: "monthly", disabled: true, adornment: ItemAdornmentValue::None, "Monthly" }
                                SelectItem { value: "quarterly", adornment: ItemAdornmentValue::None, "Quarterly" }
                            }
                            SelectSeparator {}
                            SelectItem { value: "off", adornment: ItemAdornmentValue::None, "Off" }
                        }
                    }
                }
                button {
                    id: "sel-reset",
                    r#type: "button",
                    style: "height:40px;padding:0 14px;border-radius:var(--r-pill);border:1px solid var(--v-border);background:var(--v-surface);color:var(--v-text);cursor:pointer;font-size:var(--fs-control)",
                    onclick: move |_| rhythm.set("daily".to_string()),
                    "Reset"
                }
            }
            div {
                style: "display:flex;flex-wrap:wrap;gap:16px;align-items:flex-end",
                div {
                    style: "display:grid;gap:6px;min-width:190px",
                    Label { r#for: "sel-placeholder", "Placeholder" }
                    Select {
                        value: Some(placeholder_val()),
                        on_value_change: move |next| placeholder_val.set(next),
                        SelectTrigger {
                            id: "sel-placeholder",
                            SelectValue {
                                placeholder: "Select cadence",
                                {(!placeholder_val().is_empty()).then(|| rsx! { "{label_for(&placeholder_val())}" })}
                            }
                        }
                        SelectContent {
                            SelectItem { value: "daily", adornment: ItemAdornmentValue::None, "Daily" }
                            SelectItem { value: "weekly", adornment: ItemAdornmentValue::None, "Weekly" }
                        }
                    }
                }
                div {
                    style: "display:grid;gap:6px;min-width:190px",
                    Label { r#for: "sel-disabled", "Disabled" }
                    Select {
                        default_value: "weekly".to_string(),
                        disabled: true,
                        SelectTrigger {
                            id: "sel-disabled",
                            SelectValue { "Weekly" }
                        }
                        SelectContent {
                            SelectItem { value: "weekly", "Weekly" }
                        }
                    }
                }
            }
            div {
                style: "display:flex;flex-wrap:wrap;gap:16px;align-items:flex-end",
                div {
                    style: "display:grid;gap:6px;min-width:220px",
                    Label { r#for: "sel-rich", "Rich choices" }
                    Select {
                        value: Some(rich_val()),
                        on_value_change: move |next| rich_val.set(next),
                        SelectTrigger {
                            id: "sel-rich",
                            appearance: FieldAppearance::Contour,
                            SelectValue { "{label_for(&rich_val())}" }
                        }
                        SelectContent {
                            SelectGroup {
                                SelectLabel { "Cadence" }
                                SelectItem {
                                    value: "daily",
                                    description: "A short note at the end of each day.",
                                    adornment: ItemAdornmentValue::Config(ItemAdornmentConfig {
                                        icon: Some(icons::SUN),
                                        show_background: Some(false),
                                        ..Default::default()
                                    }),
                                    show_indicator: true,
                                    "Daily"
                                }
                                SelectItem {
                                    value: "weekly",
                                    description: "Review the week together on Friday.",
                                    adornment: ItemAdornmentValue::Config(ItemAdornmentConfig {
                                        icon: Some(icons::CALENDAR),
                                        show_background: Some(false),
                                        ..Default::default()
                                    }),
                                    show_indicator: true,
                                    "Weekly"
                                }
                                SelectItem {
                                    value: "off",
                                    description: "Reflect only when you choose to.",
                                    adornment: ItemAdornmentValue::Config(ItemAdornmentConfig {
                                        icon: Some(icons::PAUSE),
                                        show_background: Some(false),
                                        ..Default::default()
                                    }),
                                    show_indicator: true,
                                    "Off"
                                }
                            }
                        }
                    }
                }
                div {
                    style: "display:grid;gap:6px;min-width:170px",
                    Label { r#for: "sel-editorial", "Editorial" }
                    Select {
                        default_value: "daily".to_string(),
                        SelectTrigger {
                            id: "sel-editorial",
                            appearance: FieldAppearance::Editorial,
                            SelectValue { "Daily" }
                        }
                        SelectContent {
                            SelectItem { value: "daily", adornment: ItemAdornmentValue::None, "Daily" }
                            SelectItem { value: "weekly", adornment: ItemAdornmentValue::None, "Weekly" }
                        }
                    }
                }
            }
        }
    }
}
