use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn dock_items(on_receipt: Callback<String>) -> Vec<DockItem> {
    vec![
        DockItem {
            value: "focus".to_string(),
            label: "Focus".to_string(),
            icon: rsx! { Icon { icon: icons::SPARKLES, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Focus is open.".to_string());
            })),
        },
        DockItem {
            value: "work".to_string(),
            label: "Work".to_string(),
            icon: rsx! { Icon { icon: icons::BRIEFCASE, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Work is open.".to_string());
            })),
        },
        DockItem {
            value: "automations".to_string(),
            label: "Automations".to_string(),
            icon: rsx! { Icon { icon: icons::BOT, feedback: false, "aria-hidden": "true" } },
            disabled: true,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Automations is open.".to_string());
            })),
        },
        DockItem {
            value: "memory".to_string(),
            label: "Memory".to_string(),
            icon: rsx! { Icon { icon: icons::BRAIN, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: Some(rsx! { "4" }),
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Memory is open.".to_string());
            })),
        },
        DockItem {
            value: "settings".to_string(),
            label: "Settings".to_string(),
            icon: rsx! { Icon { icon: icons::SETTINGS_2, feedback: false, "aria-hidden": "true" } },
            disabled: false,
            badge: None,
            on_select: Some(Callback::new(move |_| {
                on_receipt.call("Settings is open.".to_string());
            })),
        },
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| Some("focus".to_string()));
    let mut receipt = use_signal(|| "Focus is open.".to_string());
    let on_value_change = use_callback(move |next: String| {
        active.set(Some(next));
    });
    let on_receipt = use_callback(move |next: String| {
        receipt.set(next);
    });
    let card = "display:grid;gap:8px;justify-items:center;align-content:end;min-width:0;padding:8px 12px;border-radius:16px;background:var(--v-beige)";
    let rail_card = "display:grid;gap:8px;justify-items:start;align-content:start;min-width:0;padding:8px 12px;border-radius:16px;background:var(--v-beige)";
    let caption = "font-size:12px;font-weight:600;color:var(--v-text-2);margin:0";

    rsx! {
        div {
            style: "display:grid;gap:12px;width:100%;min-width:0",
            div {
                style: "display:flex;flex-wrap:wrap;gap:12px;align-items:stretch;width:100%;min-width:0",
                div {
                    style: "{card};flex:0 1 326px;width:100%",
                    p { style: "{caption}", "Glass" }
                    Dock {
                        id: "dock-glass",
                        items: dock_items(on_receipt),
                        variant: DockVariant::Glass,
                        value: active,
                        on_value_change,
                        item_size: 34.0,
                        "aria-label": "Glass workspace dock",
                    }
                }
                div {
                    style: "{card};flex:0 1 280px;width:100%",
                    p { style: "{caption}", "Shelf" }
                    Dock {
                        id: "dock-shelf",
                        items: dock_items(on_receipt),
                        variant: DockVariant::Shelf,
                        value: active,
                        on_value_change,
                        item_size: 34.0,
                        "aria-label": "Shelf workspace dock",
                    }
                }
                div {
                    style: "{rail_card};flex:0 1 248px",
                    p { style: "{caption}", "Rail" }
                    Dock {
                        id: "dock-rail",
                        items: dock_items(on_receipt),
                        variant: DockVariant::Rail,
                        value: active,
                        on_value_change,
                        item_size: 32.0,
                        "aria-label": "Rail workspace dock",
                    }
                }
            }
            p {
                id: "dock-receipt",
                role: "status",
                "aria-live": "polite",
                style: "margin:0;font-size:13px;color:var(--v-text-2)",
                "{receipt}"
            }
        }
    }
}
