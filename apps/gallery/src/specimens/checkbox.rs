use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut controlled = use_signal(|| CheckboxState::Unchecked);
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center;margin-bottom:16px";
    rsx! {
        div { style: row,
            Checkbox {
                id: "toggle",
                checked: Some(controlled()),
                on_checked_change: move |next| controlled.set(next),
                "Unchecked"
            }
            Checkbox { default_checked: CheckboxState::Checked, "Checked" }
            Checkbox { default_checked: CheckboxState::Indeterminate, tone: SelectorTone::Blue, "Indeterminate" }
            Checkbox { disabled: true, default_checked: CheckboxState::Checked, "Disabled" }
        }
        div { style: row,
            Checkbox { default_checked: CheckboxState::Checked, shape: SelectorShape::Rounded, tone: SelectorTone::Olive, size: SelectorSize::Sm, "Rounded sm" }
            Checkbox { default_checked: CheckboxState::Checked, shape: SelectorShape::Circle, tone: SelectorTone::Yellow, indicator: SelectorIndicator::Dot, "Circle dot" }
            Checkbox { default_checked: CheckboxState::Checked, shape: SelectorShape::Pebble, indicator: SelectorIndicator::Diamond, "Pebble" }
            Checkbox { default_checked: CheckboxState::Checked, shape: SelectorShape::Leaf, indicator: SelectorIndicator::Flower, size: SelectorSize::Lg, "Leaf lg" }
            Checkbox { default_checked: CheckboxState::Checked, shape: SelectorShape::Flower, show_indicator: false, "Flower bare" }
        }
        CheckboxGroup { style: "max-width:320px",
            Checkbox { appearance: CheckboxAppearance::Row, default_checked: CheckboxState::Checked,
                CheckboxBody {
                    b { "Row item" }
                    small { "Bottom hairline" }
                }
            }
            Checkbox { appearance: CheckboxAppearance::Card,
                CheckboxBody {
                    b { "Card item" }
                    small { "Bordered surface" }
                }
            }
            Checkbox { appearance: CheckboxAppearance::Chip, default_checked: CheckboxState::Checked, "Chip item" }
        }
    }
}
