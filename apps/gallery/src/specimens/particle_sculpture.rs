use ariadyne_ui::ui::{
    ParticleSculpture, SculptureOrbit, SculptureOrbitState,
    sculpture_core::{GlyphForm, GlyphTone, SculptureGeometryInput},
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut form = use_signal(|| GlyphForm::Bloom);
    let mut tone = use_signal(|| GlyphTone::Moss);
    let mut paused = use_signal(|| false);
    let mut pulse = use_signal(|| 0.0_f64);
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
                        ParticleSculpture {
                            style: "height:240px",
                            form: form(), tone: tone(), geometry, pulse: pulse(),
                            turn: view.turn, pitch: view.pitch, zoom: view.zoom,
                            paused: paused() || view.interacting,
                        }
                    }
                },
            }
            div { style: "display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:8px",
                label { style: "display:grid;min-width:0", "Form"
                    select { id: "particle-form", style: "min-width:0;height:44px", value: form().as_str(),
                        onchange: move |event| form.set(GlyphForm::parse(&event.value()).unwrap_or_default()),
                        option { value: "bloom", "Bloom" }
                        option { value: "seed", "Seed" }
                        option { value: "pebble", "Pebble" }
                    }
                }
                label { style: "display:grid;min-width:0", "Tone"
                    select { id: "particle-tone", style: "min-width:0;height:44px", value: tone().as_str(),
                        onchange: move |event| tone.set(GlyphTone::parse(&event.value()).unwrap_or(GlyphTone::Moss)),
                        option { value: "sky", "Sky" }
                        option { value: "rose", "Rose" }
                        option { value: "moss", "Moss" }
                        option { value: "ink", "Ink" }
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:12px",
                button { r#type: "button", id: "particle-pause", style: "min-height:44px", aria_pressed: paused(),
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume" } else { "Pause" }
                }
                button { r#type: "button", id: "particle-scatter", style: "min-height:44px",
                    onclick: move |_| pulse += 1.0, "Scatter"
                }
                button { r#type: "button", id: "particle-invalid", style: "min-height:44px", aria_pressed: invalid(),
                    onclick: move |_| invalid.toggle(), "Invalid geometry"
                }
            }
        }
    }
}
