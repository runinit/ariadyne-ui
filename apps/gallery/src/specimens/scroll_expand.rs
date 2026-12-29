use ariadyne_ui::ui::{
    Button, ButtonVariant, Label, ScrollExpand, Slider, SliderRange, SliderThumbLabel,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut progress = use_signal(|| 0.25_f64);
    let mut native = use_signal(|| false);
    let controlled = use_memo(move || (!native()).then_some(progress()));
    let percent = (progress() * 100.0).round();

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            ScrollExpand { progress: controlled,
                div { style: "min-height:300px;display:grid;place-items:center;padding:24px;text-align:center",
                    div { "aria-hidden": "true", style: "width:min(144px,100%);aspect-ratio:1;border-radius:50% 50% 12% 50%;background:var(--v-pink)" }
                    p { style: "font-family:var(--font-display);font-size:28px", "A little more room." }
                }
            }
            Label {
                "Expansion · "
                "{percent}"
                "%"
            }
            Slider {
                id: "expansion",
                thumb_label: SliderThumbLabel::text("Expansion progress"),
                range: SliderRange::new(0.0, 1.0).with_step(0.01),
                value: vec![progress()],
                disabled: native,
                on_value_change: move |values: Vec<f64>| progress.set(values[0]),
            }
            Button {
                id: "follow-scroll",
                variant: ButtonVariant::Secondary,
                "aria-pressed": if native() { "true" } else { "false" },
                onclick: move |_| native.toggle(),
                if native() { "Use the progress control" } else { "Follow page scrolling" }
            }
        }
    }
}
