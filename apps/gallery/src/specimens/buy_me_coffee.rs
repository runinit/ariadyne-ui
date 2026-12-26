use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:16px",
            BuyMeCoffee { id: "primary", href: "https://example.com/support" }
            BuyMeCoffee {
                href: "/about#support",
                tone: BuyMeCoffeeTone::Pink,
                title: "Buy a sketch.",
                description: "Keep small tools independent.",
                action_label: "Back the studio",
            }
            BuyMeCoffee { href: "javascript:alert(1)", tone: BuyMeCoffeeTone::Blue }
        }
    }
}
