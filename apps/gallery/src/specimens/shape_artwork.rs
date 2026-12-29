use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut outline = use_signal(|| false);
    rsx! {
        div { id: "artwork-demo", style: "max-height:820px;overflow:auto;width:100%;min-width:0",
            button {
                id: "artwork-outline",
                r#type: "button",
                aria_pressed: if outline() { "true" } else { "false" },
                onclick: move |_| outline.toggle(),
                "Outline"
            }
            for is_outline in [outline()] {
                ArtworkDemo { key: "{is_outline}", outline: is_outline }
            }
        }
    }
}

#[component]
fn ArtworkDemo(outline: bool) -> Element {
    let mut name = use_signal(|| SignatureShape::Daisy12);
    let mut rotation = use_signal(|| 0.0);
    let mut shadow = use_signal(|| !outline);
    let mut echo = use_signal(|| true);
    let label = "An original organic shape";
    let options = ShapeArtworkOptions {
        name: name(),
        rotation: rotation(),
        filled: !outline,
        shadow: shadow(),
        echo: echo(),
        label: Some(label.into()),
        ..Default::default()
    };
    let row = "display:flex;align-items:center;gap:12px";
    rsx! {
        div { style: "display:grid;gap:24px;width:100%;max-width:520px;margin-inline:auto;min-width:0",
            ShapeArtwork {
                name: name(), rotation: rotation(), filled: !outline, shadow: shadow(), echo: echo(),
                label: label, style: "max-width:320px;margin-inline:auto",
            }
            ToggleGroup {
                class: "v-seg", mode: ToggleGroupMode::Single,
                value: Some(name().name().to_string()), aria_label: "Artwork shape",
                on_value_change: move |value: Option<String>| {
                    if let Some(value) = value
                        && let Some(&next) = SignatureShape::ALL.iter().find(|s| s.name() == value)
                    {
                        name.set(next);
                    }
                },
                ToggleGroupItem { value: "daisy-12", "Daisy" }
                ToggleGroupItem { value: "clover-soft", "Clover" }
                ToggleGroupItem { value: "seed-wing", "Seed" }
            }
            div { style: "display:grid;gap:12px",
                Label { id: "artwork-rotation", size: LabelSize::Sm,
                    "Rotation · "
                    "{rotation}"
                    "°"
                }
                Slider {
                    aria_labelledby: "artwork-rotation",
                    thumb_label: SliderThumbLabel::text("Artwork rotation"),
                    range: SliderRange::new(-180.0, 180.0), value: vec![rotation()],
                    on_value_change: move |v: Vec<f64>| {
                        if let Some(&angle) = v.first() {
                            rotation.set(angle);
                        }
                    },
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:24px",
                Label { r#for: "artwork-shadow", size: LabelSize::Sm, style: row,
                    "Cast shadow"
                    Switch { id: "artwork-shadow", checked: shadow, on_checked_change: move |v| shadow.set(v) }
                }
                Label { r#for: "artwork-echo", size: LabelSize::Sm, style: row,
                    "Rear outline"
                    Switch { id: "artwork-echo", checked: echo, on_checked_change: move |v| echo.set(v) }
                }
            }
            Meta { "All three layers share one morphing contour. This preview changes local artwork settings only." }
            CodeBlock {
                code: shape_artwork_code(&options), language: "rust", title: "ShapeArtwork usage",
                copy_label: "Copy Rust snippet", wrap: true,
            }
        }
    }
}
