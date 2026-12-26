use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let stack = "display:flex;flex-direction:column;gap:12px";
    let row = "display:flex;flex-wrap:wrap;gap:10px;align-items:center";
    rsx! {
        div { style: stack,
            div { style: row,
                HeroButton { id: "hero-main", size: HeroButtonSize::Sm, "Start here" }
                HeroButton { size: HeroButtonSize::Sm, shape: HeroButtonShape::Capsule, "Capsule" }
                HeroButton { size: HeroButtonSize::Sm, variant: HeroButtonVariant::Accent, "Accent" }
                HeroButton { size: HeroButtonSize::Sm, variant: HeroButtonVariant::Secondary, "Secondary" }
                HeroButton { size: HeroButtonSize::Sm, variant: HeroButtonVariant::Outline, "Outline" }
                HeroButton { size: HeroButtonSize::Sm, variant: HeroButtonVariant::Danger, "Danger" }
            }
            div { style: row,
                HeroButton { size: HeroButtonSize::Default, "Medium" }
                HeroButton { size: HeroButtonSize::Lg, "Large" }
                HeroButton { size: HeroButtonSize::Sm, show_arrow: false, "No arrow" }
                HeroButton { id: "hero-disabled", size: HeroButtonSize::Sm, disabled: true, "Disabled" }
                HeroButton { size: HeroButtonSize::Sm, loading: true, "Loading" }
                HeroButton {
                    size: HeroButtonSize::Sm,
                    variant: HeroButtonVariant::Secondary,
                    r#as: move |slot: Slot| rsx! { a { href: "#go", ..slot.attributes, {slot.children} } },
                    "Link"
                }
            }
            div { style: row,
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::Liquid, "Liquid" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::SplitArrow, "Split" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::PaperFold, "Fold" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::PressedKey, "Key" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::Ribbon, "Ribbon" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::Ticket, "Ticket" }
                HeroButton { id: "hero-seal", size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::Seal, "Seal" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::InkSweep, "Ink" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::Orbit, "Orbit" }
                HeroButton { id: "hero-sliding", size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::SlidingWindow, "Slide" }
                HeroButton { size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::StackedPaper, "Stack" }
                HeroButton { id: "hero-spotlight", size: HeroButtonSize::Sm, appearance: HeroButtonAppearance::Spotlight, "Spot" }
            }
        }
    }
}
