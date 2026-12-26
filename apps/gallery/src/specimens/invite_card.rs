use ariadyne_ui::ui::invite_card::InviteCard;
use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, Meta, OrganismAction, OrganismParticipant,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut assembled = use_signal(|| true);
    let mut receipt = use_signal(|| {
        "A fictional open-studio invitation. Your response stays in this preview.".to_owned()
    });

    let is_assembled = assembled();

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:440px;min-width:0;margin-inline:auto",
            div { style: "display:flex;align-items:center;gap:8px;flex-wrap:wrap",
                Button {
                    id: "toggle-assembled",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    style: "min-width:96px",
                    "aria-pressed": if !is_assembled { "true" } else { "false" },
                    onclick: move |_| assembled.toggle(),
                    if is_assembled { "Scatter" } else { "Assemble" }
                }
            }

            InviteCard {
                id: "invite-card-specimen",
                assembled: is_assembled,
                name: "An afternoon of making",
                description: "Bring a small idea. Leave with a little momentum.",
                invite_date: "Friday",
                invite_time: "15:00–16:00",
                invite_location: "Studio room · online",
                participants: vec![
                    OrganismParticipant::new("Mira", "MK"),
                    OrganismParticipant::new("Theo", "TN"),
                    OrganismParticipant::new("Asha", "AS"),
                ],
                on_action: move |event: OrganismAction| {
                    let message = if event.value.as_deref() == Some("yes")
                        || event.checked == Some(true)
                    {
                        "Marked as attending in this local preview."
                    } else if event.value.as_deref() == Some("no")
                        || event.checked == Some(false)
                    {
                        "Marked as unable to attend in this local preview."
                    } else {
                        "Your response changed in this local preview."
                    };
                    receipt.set(message.to_owned());
                },
            }

            Meta { "data-example-receipt": "invite-card", "{receipt}" }
        }
    }
}
