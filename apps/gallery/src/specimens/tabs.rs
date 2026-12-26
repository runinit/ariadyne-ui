use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let wrap = "display:grid;gap:16px;min-width:0";
    let panel = "font-size:14px;color:var(--v-text-2)";
    let sheet = "padding:12px 16px;font-size:14px;color:var(--v-text-2)";
    let rail_panel = "padding:12px 16px;border:1px solid var(--v-border);border-radius:var(--r-card);background:var(--v-paper);font-size:14px;color:var(--v-text-2)";

    rsx! {
        div { style: wrap,
            Tabs {
                id: "tabs-default",
                default_value: "overview".to_string(),
                TabsList { "aria-label": "Default views",
                    TabsTrigger { value: "overview".to_string(), "Overview" }
                    TabsTrigger { value: "activity".to_string(), "Activity" }
                    TabsTrigger { value: "settings".to_string(), "Settings" }
                }
                TabsContent { value: "overview".to_string(), div { style: panel, "Default overview panel." } }
                TabsContent { value: "activity".to_string(), div { style: panel, "Default activity panel." } }
                TabsContent { value: "settings".to_string(), div { style: panel, "Default settings panel." } }
            }

            Tabs {
                id: "tabs-pills",
                default_value: "files".to_string(),
                variant: TabsVariant::Pills,
                TabsList { "aria-label": "Pills views",
                    TabsTrigger { value: "files".to_string(),
                        Icon { icon: icons::FOLDER, "aria-hidden": "true" }
                        span { "Files" }
                    }
                    TabsTrigger { value: "activity".to_string(),
                        span { "Activity" }
                    }
                    TabsTrigger { value: "locked".to_string(), disabled: true,
                        span { "Locked" }
                    }
                }
                TabsContent { value: "files".to_string(), div { style: panel, "Files are ready." } }
                TabsContent { value: "activity".to_string(), div { style: panel, "Recent activity is ready." } }
                TabsContent { value: "locked".to_string(), div { style: panel, "Unavailable content." } }
            }

            Tabs {
                id: "tabs-underline",
                default_value: "summary".to_string(),
                variant: TabsVariant::Underline,
                TabsList { "aria-label": "Underline views",
                    TabsTrigger { value: "summary".to_string(), "Summary" }
                    TabsTrigger { value: "details".to_string(), "Details" }
                    TabsTrigger { value: "history".to_string(), "History" }
                }
                TabsContent { value: "summary".to_string(), div { style: panel, "Summary notes." } }
                TabsContent { value: "details".to_string(), div { style: panel, "Detailed notes." } }
                TabsContent { value: "history".to_string(), div { style: panel, "History notes." } }
            }

            Tabs {
                id: "tabs-lenses",
                default_value: "day".to_string(),
                variant: TabsVariant::Lenses,
                TabsList { "aria-label": "Lenses views",
                    TabsTrigger { value: "day".to_string(), "Day" }
                    TabsTrigger { value: "week".to_string(), "Week" }
                }
                TabsContent { value: "day".to_string(), div { style: panel, "Today schedule." } }
                TabsContent { value: "week".to_string(), div { style: panel, "Week schedule." } }
            }

            Tabs {
                id: "tabs-notebook",
                default_value: "notes".to_string(),
                variant: TabsVariant::Notebook,
                TabsList { "aria-label": "Notebook sections",
                    TabsTrigger { value: "notes".to_string(),
                        Icon { icon: icons::NOTEBOOK, size: IconSize::Sm, "aria-hidden": "true" }
                        span { "Notes" }
                        span { class: "v-tabs__count", "aria-hidden": "true", "12" }
                    }
                    TabsTrigger { value: "ideas".to_string(),
                        Icon { icon: icons::SPARKLES, size: IconSize::Sm, "aria-hidden": "true" }
                        span { "Ideas" }
                        span { class: "v-tabs__count", "aria-hidden": "true", "08" }
                    }
                }
                TabsContent { value: "notes".to_string(), div { style: sheet, "Notebook notes sheet." } }
                TabsContent { value: "ideas".to_string(), div { style: sheet, "Notebook ideas sheet." } }
            }

            Tabs {
                id: "tabs-rail",
                default_value: "notes".to_string(),
                variant: TabsVariant::Rail,
                orientation: TabsOrientation::Vertical,
                TabsList { "aria-label": "Rail sections",
                    TabsTrigger { value: "notes".to_string(),
                        Icon { icon: icons::NOTEBOOK, size: IconSize::Sm, "aria-hidden": "true" }
                        span { "Notes" }
                        span { class: "v-tabs__count", "aria-hidden": "true", "12" }
                    }
                    TabsTrigger { value: "ideas".to_string(),
                        Icon { icon: icons::SPARKLES, size: IconSize::Sm, "aria-hidden": "true" }
                        span { "Ideas" }
                        span { class: "v-tabs__count", "aria-hidden": "true", "08" }
                    }
                }
                TabsContent { value: "notes".to_string(), div { style: rail_panel, "Rail notes panel." } }
                TabsContent { value: "ideas".to_string(), div { style: rail_panel, "Rail ideas panel." } }
            }
        }
    }
}
