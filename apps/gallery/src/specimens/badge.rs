use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const VARIANTS: &[(BadgeVariant, &str)] = &[
    (BadgeVariant::Default, "Default"),
    (BadgeVariant::Pink, "Pink"),
    (BadgeVariant::Yellow, "Warn"),
    (BadgeVariant::Olive, "Ok"),
    (BadgeVariant::Blue, "Info"),
    (BadgeVariant::Ink, "Ink"),
    (BadgeVariant::Cream, "Cream"),
    (BadgeVariant::PinkSoft, "Pink soft"),
    (BadgeVariant::YellowSoft, "Yellow soft"),
    (BadgeVariant::OliveSoft, "Olive soft"),
    (BadgeVariant::BlueSoft, "Blue soft"),
    (BadgeVariant::Danger, "Danger"),
    (BadgeVariant::Pending, "Pending"),
    (BadgeVariant::Count, "42"),
    (BadgeVariant::Dashed, "Draft"),
    (BadgeVariant::Caps, "Meta"),
    (BadgeVariant::Test, "Test"),
    (BadgeVariant::Live, "Live"),
];

#[component]
pub fn Specimen() -> Element {
    let row = "display:flex;flex-wrap:wrap;gap:10px;align-items:center;margin-bottom:16px";
    rsx! {
        div { style: row,
            for (variant , label) in VARIANTS.iter().copied() {
                Badge { variant,
                    if matches!(variant, BadgeVariant::Live | BadgeVariant::Pending) {
                        BadgeIndicator {}
                    }
                    "{label}"
                }
            }
        }
        div { style: row,
            Badge { size: BadgeSize::Sm, "Small" }
            Badge { "Default" }
            Badge { size: BadgeSize::Lg, "Large" }
            Badge { variant: BadgeVariant::Dashed, size: BadgeSize::Sm, "Dashed sm" }
            Badge { variant: BadgeVariant::Count, size: BadgeSize::Lg, "9" }
        }
        div { style: row,
            Badge { id: "stamp", variant: BadgeVariant::PinkSoft, appearance: BadgeAppearance::Stamp, "Reviewed" }
            Badge { variant: BadgeVariant::BlueSoft, appearance: BadgeAppearance::Tag, "Filing" }
            Badge { variant: BadgeVariant::Ink, appearance: BadgeAppearance::Counter, "14" }
            Badge { variant: BadgeVariant::OliveSoft, appearance: BadgeAppearance::Stamp, radius: ControlRadius::Square, "Sharp" }
        }
    }
}
