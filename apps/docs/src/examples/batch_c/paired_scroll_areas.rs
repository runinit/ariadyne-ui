use ariadyne_ui::ui::{
    Body, Input, Meta, ScrollArea, ScrollAreaVariant, ScrollBar, ScrollOrientation,
    ScrollbarVariant, Slider, SliderRange, Title,
};
use dioxus::prelude::*;

/// Two independently scrollable regions with the same thumb treatment.
#[component]
pub fn PairedScrollAreas(
    variant: ScrollAreaVariant,
    thumb: ScrollbarVariant,
    size: f64,
    color: Option<String>,
) -> Element {
    let mut width = use_signal(|| size);
    let mut custom = use_signal(|| None::<String>);
    use_effect(use_reactive(&size, move |next| {
        ariadyne_ui::hooks::set_if_changed(width, next);
    }));
    use_effect(use_reactive(&color, move |_| {
        ariadyne_ui::hooks::set_if_changed(custom, None);
    }));
    let paint = custom().or(color);
    let swatch = paint
        .as_deref()
        .filter(|s| s.starts_with('#'))
        .unwrap_or("#53683c");
    let current = paint.as_deref().unwrap_or("Inherited");
    rsx! {
        div { style: "display:grid;gap:20px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            div { style: "display:grid;gap:12px;grid-template-columns:repeat(auto-fit,minmax(min(160px,100%),1fr))",
                div {
                    p { "Thumb thickness · {width}px" }
                    Slider {
                        range: SliderRange::new(2.0, 16.0).with_step(1.0),
                        value: vec![width()],
                        thumb_label: Some("Thumb thickness".into()),
                        on_value_change: move |values: Vec<f64>| width.set(values[0]),
                    }
                }
                label { style: "display:grid;gap:8px", "Custom color"
                    Input {
                        r#type: "color", value: swatch.to_owned(), aria_label: "Custom thumb color",
                        oninput: move |event: FormEvent| {
                            let value = event.value();
                            if value.len() == 7 && value.starts_with('#') && value[1..].bytes().all(|b| b.is_ascii_hexdigit()) {
                                custom.set(Some(value));
                            }
                        },
                    }
                }
            }
            ScrollArea {
                variant, scrollbar_variant: thumb, scrollbar_size: width(), scrollbar_color: paint.clone(),
                aria_label: "Scrollbar appearance preview", style: "height:220px",
                div { style: "display:grid;gap:20px;padding:20px",
                    for i in 1..=10 {
                        div { key: "{i}",
                            Title { "A small place to pause {i}" }
                            Body { "Drag the 24px rail, then change how the thumb looks." }
                        }
                    }
                }
            }
            ScrollArea {
                variant, scrollbar_variant: thumb, scrollbar_size: width(), scrollbar_color: paint.clone(),
                aria_label: "Horizontal scrollbar appearance preview", style: "height:88px",
                viewport_wrapper: move |viewport| rsx! {
                    {viewport}
                    ScrollBar { orientation: ScrollOrientation::Horizontal }
                },
                div { style: "display:flex;gap:36px;width:max-content;padding:20px 32px",
                    for i in 1..=8 {
                        Title { key: "{i}", "Make room {i}" }
                    }
                }
            }
            Meta { role: "status", "{thumb:?} · {width}px · {current}" }
        }
    }
}
