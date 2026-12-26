use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut controlled = use_signal(|| false);
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center;margin-bottom:16px";
    rsx! {
        div { style: row,
            Switch {
                id: "toggle",
                checked: Some(controlled()),
                on_checked_change: move |next| controlled.set(next),
                "aria-label": "Notifications",
            }
            Switch { default_checked: true, "aria-label": "Enabled" }
            Switch {
                id: "rocker",
                appearance: SwitchAppearance::Rocker,
                default_checked: true,
                "aria-label": "Rocker",
            }
            Switch {
                id: "latch",
                appearance: SwitchAppearance::Latch,
                "aria-label": "Latch",
            }
            Switch {
                appearance: SwitchAppearance::Latch,
                default_checked: true,
                "aria-label": "Latch on",
            }
            Switch {
                id: "disabled-switch",
                disabled: true,
                default_checked: true,
                "aria-label": "Disabled checked",
            }
            Switch {
                disabled: true,
                appearance: SwitchAppearance::Rocker,
                "aria-label": "Disabled rocker",
            }
        }
        div { style: row,
            Switch { class: "-olive", default_checked: true, "aria-label": "Olive" }
            Switch { class: "-blue", default_checked: true, "aria-label": "Blue" }
            Switch { class: "-yellow", default_checked: true, "aria-label": "Yellow" }
            Switch { class: "-ink", default_checked: true, "aria-label": "Ink" }
            Switch { class: "-sm", default_checked: true, "aria-label": "Small" }
            Switch { radius: ControlRadius::Square, default_checked: true, "aria-label": "Square" }
            Switch {
                radius: ControlRadius::Soft,
                appearance: SwitchAppearance::Rocker,
                default_checked: true,
                "aria-label": "Soft rocker",
            }
            Switch {
                radius: ControlRadius::Round,
                appearance: SwitchAppearance::Latch,
                default_checked: true,
                "aria-label": "Round latch",
            }
        }
        div { style: "max-width:360px",
            SwitchRow { r#for: "row-alerts",
                b { "Quiet hours" }
                small { "Pause non-essential alerts while you work." }
                Switch { id: "row-alerts", default_checked: true }
            }
            SwitchRow { class: "-card", r#for: "row-card",
                b { "Focus card" }
                small { "Keep one thread in view." }
                Switch { id: "row-card", appearance: SwitchAppearance::Rocker, default_checked: true }
            }
            SwitchRow { r#for: "row-disabled",
                b { "Managed policy" }
                small { "Controlled by workspace admin." }
                Switch { id: "row-disabled", disabled: true, default_checked: true }
            }
        }
    }
}
