use ariadyne_ui::ui::{Button, ButtonVariant, GuidedPointer, GuidedPointerGlyph, GuidedPointerPoint};
use dioxus::prelude::*;

const CARD: &str = "position:absolute;padding:12px 16px;border-radius:19px;background:var(--v-canvas);max-width:70%;font-size:14px;overflow-wrap:anywhere";
const CONTROLS: &str = "display:flex;gap:12px;flex-wrap:wrap";
const SMALL: &str = "margin:0;font-size:14px;line-height:20px;color:var(--v-text-2)";
const LABELS: [&str; 3] = ["Notice an idea", "Choose a direction", "Stay with it"];

#[component]
pub fn Specimen() -> Element {
    let mut step = use_signal(|| 0_usize);
    let mut glyph = use_signal(|| GuidedPointerGlyph::Arrow);
    let mut replay = use_signal(|| 0_u64);
    let points = use_signal(|| {
        vec![
            GuidedPointerPoint {
                id: "notice".into(),
                x: 0.16,
                y: 0.19,
                ..Default::default()
            },
            GuidedPointerPoint {
                id: "choose".into(),
                x: 0.79,
                y: 0.5,
                click: true,
                ..Default::default()
            },
            GuidedPointerPoint {
                id: "hold".into(),
                x: 0.45,
                y: 0.82,
                pressed: true,
                ..Default::default()
            },
        ]
    });
    let index = step();
    let count = points.read().len();
    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0",
            div { style: "position:relative;height:320px;border-radius:28px;background:var(--v-beige);overflow:hidden",
                div { style: "{CARD};top:22px;left:20px",
                    "Notice an idea"
                    small { class: "v-quiet", style: "display:block;color:var(--v-text-2)", "Make a little room." }
                }
                div { style: "{CARD};top:123px;right:24px;background:var(--v-pink);color:var(--v-on-accent)",
                    "Choose a direction"
                    small { style: "display:block", "One useful next step." }
                }
                div { style: "{CARD};bottom:24px;left:28%",
                    "Stay with it"
                    small { class: "v-quiet", style: "display:block;color:var(--v-text-2)", "A moment to consider." }
                }
                GuidedPointer { points, active_id: Some(points.read()[index].id.clone()), glyph: glyph(), replay_key: replay }
            }
            div { style: CONTROLS,
                Button { id: "previous", variant: ButtonVariant::Secondary, disabled: index == 0, onclick: move |_| step -= 1, "Previous" }
                Button { id: "next", disabled: index == count - 1, onclick: move |_| step += 1, "Next moment" }
                Button { id: "replay", variant: ButtonVariant::Secondary, onclick: move |_| replay += 1, "Replay cue" }
            }
            div { style: CONTROLS, role: "group", aria_label: "Pointer appearance",
                Button { id: "arrow", variant: ButtonVariant::Secondary, "aria-pressed": (glyph() == GuidedPointerGlyph::Arrow).to_string(), onclick: move |_| glyph.set(GuidedPointerGlyph::Arrow), "Arrow" }
                Button { id: "hand", variant: ButtonVariant::Secondary, "aria-pressed": (glyph() == GuidedPointerGlyph::Hand).to_string(), onclick: move |_| glyph.set(GuidedPointerGlyph::Hand), "Hand" }
            }
            p { role: "status", class: "v-quiet", style: SMALL,
                {LABELS[index]} " · moment " "{index + 1}" " of " "{count}"
            }
            p { class: "v-quiet", style: SMALL, "An illustrated pointer; the story cards are a preview." }
        }
    }
}
