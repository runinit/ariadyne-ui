//! Gallery specimen for [`ContourField`].

use cojeev_ui::{
    attributes::{AsChild, Slot},
    ui::{
        BodySecondary, Button, ButtonSize, ButtonVariant, Card, ContourField, Label, LabelSize,
        Meta, SectionTitle, Slider, SliderOutput, ToggleGroup, ToggleGroupItem, ToggleGroupMode,
        living_shader::FieldTone,
    },
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut speed = use_signal(|| 1.0_f64);
    let mut tone = use_signal(|| FieldTone::Cool);
    let mut saved = use_signal(|| false);

    let tone_value = use_memo(move || Some(tone().as_str().to_string()));
    let speed_value = use_memo(move || Some(vec![speed()]));
    let status_text = if saved() {
        "Your thought is saved in this demo."
    } else {
        ""
    };

    rsx! {
        div { style: "display: grid; gap: 18px; width: 100%; min-width: 0;",
            div { style: "position: relative; isolation: isolate; overflow: hidden; min-height: 320px; border-radius: var(--r-card, 28px); display: grid; align-items: center; padding: clamp(24px, 6vw, 52px);",
                ContourField {
                    tone: tone(),
                    speed: speed(),
                    paused: paused(),
                }
                Card { style: "position: relative; width: 100%; max-width: 420px; display: grid; gap: 16px; background: var(--card);",
                    Meta { "Find your next direction" }
                    SectionTitle {
                        r#as: AsChild::new(move |slot: Slot| rsx! { h3 { ..slot.attributes, {slot.children} } }),
                        style: "font-size: clamp(28px, 5vw, 44px); margin: 0;",
                        "A little space. A clearer path."
                    }
                    BodySecondary { style: "margin: 0; max-width: 320px;",
                        "Follow the small details until the way forward feels familiar."
                    }
                    div {
                        Button {
                            size: ButtonSize::Sm,
                            onclick: move |_| saved.toggle(),
                            if saved() {
                                "Saved to your space"
                            } else {
                                "Keep this thought"
                            }
                        }
                    }
                    Meta { role: "status", style: "min-height: 18px;", "{status_text}" }
                }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 14px; align-items: center;",
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if paused() {
                        "Resume field"
                    } else {
                        "Pause field"
                    }
                }
                div { style: "display: flex; align-items: center; flex-wrap: wrap; gap: 8px;",
                    Label {
                        r#as: AsChild::new(move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } }),
                        id: "contour-field-tone",
                        size: LabelSize::Sm,
                        "Tone"
                    }
                    ToggleGroup {
                        mode: ToggleGroupMode::Single,
                        value: tone_value,
                        "aria-labelledby": "contour-field-tone",
                        on_value_change: move |value: String| match value.as_str() {
                            "balanced" => tone.set(FieldTone::Balanced),
                            "warm" => tone.set(FieldTone::Warm),
                            "cool" => tone.set(FieldTone::Cool),
                            _ => {}
                        },
                        ToggleGroupItem { value: "balanced", "Balanced" }
                        ToggleGroupItem { value: "warm", "Warm" }
                        ToggleGroupItem { value: "cool", "Cool" }
                    }
                }
                div { style: "display: flex; align-items: center; gap: 12px; min-width: 200px;",
                    Label {
                        r#as: AsChild::new(move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } }),
                        id: "contour-field-speed",
                        size: LabelSize::Sm,
                        "Pace"
                    }
                    Slider {
                        min: 0.0,
                        max: 3.0,
                        step: 0.25,
                        value: speed_value,
                        on_value_change: move |values: Vec<f64>| {
                            speed.set(values.first().copied().unwrap_or(0.0));
                        },
                        "aria-labelledby": "contour-field-speed",
                        style: "width: 110px;",
                    }
                    SliderOutput { style: "min-width: 3ch;", "{speed()}×" }
                }
            }
        }
    }
}
