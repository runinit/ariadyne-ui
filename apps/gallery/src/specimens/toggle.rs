use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut pressed = use_signal(|| false);
    let mut tool = use_signal(|| false);
    let mut bookmark = use_signal(|| true);
    let mut pref = use_signal(|| false);
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-bottom:16px";
    let status = if pressed() { "Pinned" } else { "Not pinned" };
    let tool_state = if tool() { "Pinned" } else { "Off" };
    let pref_state = if pref() { "On" } else { "Off" };
    rsx! {
        div { style: row,
            ToggleWell {
                Toggle {
                    id: "controlled-toggle",
                    pressed: Some(pressed()),
                    on_pressed_change: move |next| pressed.set(next),
                    "Default"
                }
                Toggle {
                    id: "pink-toggle",
                    variant: ToggleVariant::Pink,
                    pressed: Some(pressed()),
                    on_pressed_change: move |next| pressed.set(next),
                    "Pink"
                }
                Toggle {
                    id: "circle-toggle",
                    variant: ToggleVariant::Circle,
                    pressed: Some(pressed()),
                    on_pressed_change: move |next| pressed.set(next),
                    aria_label: "Pin note",
                    Icon { icon: icons::PIN }
                }
            }
            Toggle {
                id: "disabled-toggle",
                variant: ToggleVariant::Pressed,
                default_pressed: true,
                disabled: true,
                aria_label: "Unavailable pin",
                "Unavailable"
            }
            Toggle {
                id: "radius-toggle",
                radius: ControlRadius::Square,
                "Square"
            }
            span { id: "toggle-status", role: "status", style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                "{status}"
            }
        }
        div { style: "display:flex;flex-wrap:wrap;gap:16px;align-items:flex-start;margin-bottom:16px",
            Toggle {
                id: "tool-toggle",
                appearance: ToggleAppearance::Tool,
                radius: ControlRadius::Soft,
                pressed: Some(tool()),
                on_pressed_change: move |next| tool.set(next),
                Icon { icon: if tool() { icons::CHECK } else { icons::PIN } }
                strong { style: "font-weight:var(--fw-medium)", "Pin note" }
                span { style: "font-size:var(--fs-caps);opacity:0.8;border-inline-start:1px solid currentColor;padding-inline-start:var(--s-3)",
                    "{tool_state}"
                }
            }
            Toggle {
                id: "bookmark-toggle",
                appearance: ToggleAppearance::Bookmark,
                pressed: Some(bookmark()),
                on_pressed_change: move |next| bookmark.set(next),
                Icon { icon: if bookmark() { icons::CHECK } else { icons::PIN } }
                strong { style: "font-weight:var(--fw-medium)", "Field note" }
            }
        }
        div { style: "max-width:460px",
            Toggle {
                id: "preference-toggle",
                appearance: ToggleAppearance::Preference,
                pressed: Some(pref()),
                on_pressed_change: move |next| pref.set(next),
                span {
                    style: "width:40px;height:40px;border:1px solid currentColor;border-radius:50%;display:grid;place-items:center",
                    aria_hidden: "true",
                    Icon { icon: if pref() { icons::CHECK } else { icons::PIN } }
                }
                span { style: "min-width:0;display:grid;gap:var(--s-1)",
                    strong { style: "font-weight:var(--fw-medium)", "Keep at top" }
                    span { style: "font-size:var(--fs-meta);font-weight:var(--fw-regular);opacity:0.85",
                        "Pin this note to your notebook."
                    }
                }
                span { style: "font-size:var(--fs-caps);white-space:nowrap;opacity:0.8",
                    "{pref_state}"
                }
            }
        }
    }
}
