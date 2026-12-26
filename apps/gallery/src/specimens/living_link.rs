use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const TREATMENTS: &[(LivingLinkTreatment, &str)] = &[
    (LivingLinkTreatment::Contour, "Contour"),
    (LivingLinkTreatment::UnderlineStart, "Underline start"),
    (LivingLinkTreatment::UnderlineEnd, "Underline end"),
    (LivingLinkTreatment::UnderlineCenter, "Underline center"),
    (LivingLinkTreatment::WashUp, "Wash up"),
    (LivingLinkTreatment::WashAcross, "Wash across"),
];

#[component]
pub fn Specimen() -> Element {
    let row = "display:flex;flex-wrap:wrap;gap:20px;align-items:baseline;margin-bottom:16px";
    rsx! {
        div { style: row,
            LivingLink { id: "contour", href: "#contour", "Read the essay" }
            LivingLink { id: "forward", href: "#forward", direction: LivingLinkDirection::Forward, "Next chapter" }
            LivingLink { href: "#disabled", disabled: true, "Archived draft" }
        }
        div { style: row,
            for (i , (treatment , label)) in TREATMENTS.iter().copied().enumerate() {
                LivingLink {
                    id: if i == 4 { Some("wash".to_string()) } else { None },
                    href: "#t",
                    treatment,
                    tone: match i % 4 {
                        0 => LivingLinkTone::Blue,
                        1 => LivingLinkTone::Pink,
                        2 => LivingLinkTone::Olive,
                        _ => LivingLinkTone::Yellow,
                    },
                    "{label}"
                }
            }
        }
    }
}
