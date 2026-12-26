use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut range = use_signal(|| Some("week".to_string()));
    let on_range_change = use_callback(move |next: String| {
        range.set(Some(next));
    });
    let current = range().unwrap_or_default();
    let label = match current.as_str() {
        "day" => "Day view",
        "month" => "Month view",
        _ => "Week view",
    };
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center";
    let caption = "margin:0;font-size:12px;font-weight:600;color:var(--v-text-2)";
    let group_box = "display:grid;gap:6px;justify-items:start";

    rsx! {
        div {
            style: "display:grid;gap:16px;width:100%;min-width:0",
            div {
                style: "{group_box}",
                p { style: "{caption}", "Default group" }
                ButtonGroup {
                    id: "range-group",
                    value: range,
                    on_value_change: on_range_change,
                    "aria-label": "Schedule range",
                    ButtonGroupItem { id: "range-day", value: "day",
                        Icon { icon: icons::SUN, feedback: false, "aria-hidden": "true" }
                        "Day"
                    }
                    ButtonGroupItem { id: "range-week", value: "week",
                        Icon { icon: icons::CALENDAR, feedback: false, "aria-hidden": "true" }
                        "Week"
                    }
                    ButtonGroupItem { id: "range-month", value: "month",
                        Icon { icon: icons::CLOCK, feedback: false, "aria-hidden": "true" }
                        "Month"
                    }
                    ButtonGroupItem { id: "range-year", value: "year", disabled: true,
                        "Year"
                    }
                }
                p {
                    id: "range-receipt",
                    role: "status",
                    "aria-live": "polite",
                    style: "margin:0;font-size:13px;color:var(--v-text-2)",
                    "{label}"
                }
            }
            div {
                style: "{group_box}",
                p { style: "{caption}", "Pink accent (uncontrolled)" }
                ButtonGroup {
                    id: "pink-group",
                    class: "-pink",
                    default_value: Some("list".to_string()),
                    "aria-label": "Layout view",
                    ButtonGroupItem { id: "view-list", value: "list",
                        Icon { icon: icons::LIST, feedback: false, "aria-hidden": "true" }
                        "List"
                    }
                    ButtonGroupItem { id: "view-calendar", value: "calendar",
                        Icon { icon: icons::CALENDAR, feedback: false, "aria-hidden": "true" }
                        "Calendar"
                    }
                }
            }
            div {
                style: "{row}",
                div {
                    style: "{group_box}",
                    p { style: "{caption}", "Utility" }
                    ButtonGroupUtility {
                        id: "utility-default",
                        "aria-label": "Quick actions",
                        ButtonGroupUtilityItem { id: "util-search", "aria-label": "Search",
                            Icon { icon: icons::SEARCH, feedback: false, "aria-hidden": "true" }
                        }
                        ButtonGroupUtilityItem { id: "util-plus", "aria-label": "Add",
                            Icon { icon: icons::PLUS, feedback: false, "aria-hidden": "true" }
                        }
                        ButtonGroupUtilityItem { id: "util-share", "aria-label": "Share",
                            Icon { icon: icons::SHARE, feedback: false, "aria-hidden": "true" }
                        }
                        ButtonGroupUtilityItem {
                            id: "util-settings",
                            variant: IconButtonVariant::Ink,
                            "aria-label": "Settings",
                            Icon { icon: icons::SETTINGS, feedback: false, "aria-hidden": "true" }
                        }
                    }
                }
                div {
                    style: "{group_box}",
                    p { style: "{caption}", "Utility (shapes)" }
                    ButtonGroupUtility {
                        id: "utility-shapes",
                        shapes: true,
                        "aria-label": "Shaped actions",
                        ButtonGroupUtilityItem { id: "shape-search", "aria-label": "Search",
                            Icon { icon: icons::SEARCH, feedback: false, "aria-hidden": "true" }
                        }
                        ButtonGroupUtilityItem { id: "shape-bell", "aria-label": "Notifications",
                            Icon { icon: icons::BELL, feedback: false, "aria-hidden": "true" }
                        }
                        ButtonGroupUtilityItem { id: "shape-star", "aria-label": "Favorite",
                            Icon { icon: icons::STAR, feedback: false, "aria-hidden": "true" }
                        }
                    }
                }
            }
        }
    }
}
