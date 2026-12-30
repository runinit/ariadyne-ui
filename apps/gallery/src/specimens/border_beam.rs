use ariadyne_ui::ui::{BorderBeam, Button, ButtonSize, Card, CardSize, CardTitle, Input};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut replay = use_signal(|| 0_u64);
    rsx! {
        BorderBeam { replay_key: replay, style: "width:min(100%,26rem)",
            Card { size: CardSize::Sm, style: "display:grid;gap:var(--s-3)",
                CardTitle { "Review queue" }
                Input { aria_label: "Review note", placeholder: "Leave a note" }
                Button { size: ButtonSize::Lg, onclick: move |_| replay += 1, "Replay border" }
            }
        }
    }
}
