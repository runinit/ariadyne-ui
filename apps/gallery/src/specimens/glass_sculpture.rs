use ariadyne_ui::ui::{
    GlassSculpture, SculptureOrbit, SculptureOrbitState, SculptureStudio,
    sculpture_core::{GlyphForm, GlyphTone, SculptureGeometryInput},
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut form = use_signal(|| GlyphForm::Bloom);
    let mut tone = use_signal(|| GlyphTone::Sky);
    let mut studio = use_signal(|| SculptureStudio::Ribbons);
    let mut paused = use_signal(|| false);
    let mut invalid = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            SculptureOrbit {
                label: "Material sculpture",
                render: move |view: SculptureOrbitState| {
                    let geometry = invalid().then(|| SculptureGeometryInput {
                        positions: vec![1., 2., f32::NAN],
                        ..Default::default()
                    });
                    rsx! {
                        GlassSculpture {
                            style: "height:240px",
                            form: form(), tone: tone(), studio: studio(), geometry,
                            turn: view.turn, pitch: view.pitch, zoom: view.zoom,
                            paused: paused() || view.interacting,
                        }
                    }
                },
            }
            div { style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px",
                label { style: "display:grid;min-width:0", "Form"
                    select { style: "min-width:0;height:44px", value: form().as_str(),
                        onchange: move |event| form.set(GlyphForm::parse(&event.value()).unwrap_or_default()),
                        option { value: "bloom", "Bloom" }
                        option { value: "seed", "Seed" }
                        option { value: "pebble", "Pebble" }
                    }
                }
                label { style: "display:grid;min-width:0", "Tone"
                    select { style: "min-width:0;height:44px", value: tone().as_str(),
                        onchange: move |event| tone.set(GlyphTone::parse(&event.value()).unwrap_or(GlyphTone::Sky)),
                        option { value: "sky", "Sky" }
                        option { value: "rose", "Rose" }
                        option { value: "moss", "Moss" }
                        option { value: "ink", "Ink" }
                    }
                }
                label { style: "display:grid;min-width:0", "Studio"
                    select { id: "glass-studio", style: "min-width:0;height:44px", value: studio().as_str(),
                        onchange: move |event| studio.set(SculptureStudio::parse(&event.value()).unwrap_or_default()),
                        option { value: "ribbons", "Ribbons" }
                        option { value: "petals", "Petals" }
                        option { value: "tiles", "Tiles" }
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:12px",
                button { r#type: "button", style: "min-height:44px", aria_pressed: paused(),
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume" } else { "Pause" }
                }
                button { r#type: "button", id: "glass-invalid", style: "min-height:44px", aria_pressed: invalid(),
                    onclick: move |_| invalid.toggle(), "Invalid geometry"
                }
            }
        }
    }
}
