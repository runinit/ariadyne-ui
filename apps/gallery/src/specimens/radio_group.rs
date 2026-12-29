use ariadyne_ui::ui::{icons, *};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut rhythm = use_signal(|| Some("daily".to_string()));
    let mut focus = use_signal(|| Some("learn".to_string()));
    let section = "display:grid;gap:14px;width:100%;max-width:460px";

    let groups = rsx! {
        div { style: section,
            div { style: "display:grid;gap:6px",
                RadioGroup {
                    id: "rhythm",
                    name: "rhythm",
                    aria_label: "Digest rhythm",
                    orientation: RadioGroupOrientation::Horizontal,
                    style: "display:flex;flex-wrap:wrap;gap:16px",
                    value: rhythm,
                    on_value_change: move |next| rhythm.set(next),
                    RadioGroupItem { id: "rhythm-daily", value: "daily", "Daily" }
                    RadioGroupItem { id: "rhythm-weekly", value: "weekly", "Weekly" }
                    RadioGroupItem { id: "rhythm-monthly", value: "monthly", disabled: true, "Monthly" }
                }
                p {
                    id: "rhythm-status",
                    role: "status",
                    style: "margin:0;color:var(--v-text-2);font-size:var(--fs-small)",
                    "Selected: {rhythm().unwrap_or_default()}"
                }
            }
            RadioGroup {
                id: "focus",
                aria_label: "Focus mode",
                pictographic: true,
                shape: SelectorShape::Pebble,
                value: focus,
                on_value_change: move |next| focus.set(next),
                RadioGroupItem { id: "focus-learn", value: "learn", tone: SelectorTone::Blue,
                    Icon { icon: icons::LEAF }
                    small { "Learn" }
                }
                RadioGroupItem { id: "focus-make", value: "make", tone: SelectorTone::Olive,
                    Icon { icon: icons::HEART }
                    small { "Make" }
                }
                RadioGroupItem { id: "focus-rest", value: "rest", tone: SelectorTone::Yellow,
                    Icon { icon: icons::CLOCK }
                    small { "Rest" }
                }
            }
            RadioGroup {
                id: "row-group",
                aria_label: "List layout",
                appearance: RadioGroupAppearance::Row,
                radius: ControlRadius::Soft,
                default_value: "notes",
                RadioGroupItem { value: "notes",
                    RadioGroupBody {
                        b { "Working notes" }
                        small { "Bottom hairline row" }
                    }
                }
                RadioGroupItem { value: "links", disabled: true,
                    RadioGroupBody {
                        b { "Reading list" }
                        small { "Disabled row" }
                    }
                }
            }
            div { style: "display:grid;gap:10px",
                RadioGroup {
                    id: "card-group",
                    name: "layout",
                    aria_label: "Card layout",
                    appearance: RadioGroupAppearance::Card,
                    shape: SelectorShape::Rounded,
                    tone: SelectorTone::Blue,
                    default_value: "sketch",
                    style: "grid-template-columns:repeat(auto-fit,minmax(160px,1fr))",
                    RadioGroupItem { value: "sketch",
                        RadioGroupBody {
                            b { "Quick sketch" }
                            small { "Bordered card" }
                        }
                    }
                    RadioGroupItem { value: "bare", shape: SelectorShape::Flower, show_indicator: false,
                        RadioGroupBody {
                            b { "Bare flower" }
                            small { "No inner mark" }
                        }
                    }
                }
                RadioGroup {
                    id: "chip-group",
                    aria_label: "Chip layout",
                    appearance: RadioGroupAppearance::Chip,
                    radius: ControlRadius::Pill,
                    shape: SelectorShape::Circle,
                    tone: SelectorTone::Olive,
                    size: SelectorSize::Sm,
                    indicator: SelectorIndicator::Check,
                    default_value: "calm",
                    style: "display:flex;flex-wrap:wrap;gap:8px",
                    RadioGroupItem { value: "calm", "Calm" }
                    RadioGroupItem { value: "steady", indicator: SelectorIndicator::Diamond, "Steady" }
                    RadioGroupItem { value: "bright", size: SelectorSize::Lg, tone: SelectorTone::Yellow, "Bright" }
                }
            }
        }
    };
    if crate::parity::query("fixture").as_deref() == Some("radio-form") {
        rsx! { form { id: "radio-form", {groups} } }
    } else {
        groups
    }
}
