use ariadyne_ui::ui::{
    GlyphForm, GlyphTone, InkSculpture, InkTreatment, SculptureGeometryInput, SculptureOrbit,
    SculptureOrbitState,
};
use dioxus::prelude::*;

const LABEL: &str = "display:grid;gap:4px;min-width:0";
const CONTROL: &str = "width:100%;min-width:0;min-height:44px;overflow-wrap:anywhere";

fn toggle_style(active: bool) -> String {
    if active {
        format!("{CONTROL};background:var(--v-beige);color:var(--v-text)")
    } else {
        CONTROL.to_string()
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut form = use_signal(GlyphForm::default);
    let mut tone = use_signal(|| GlyphTone::Ink);
    let mut treatment = use_signal(InkTreatment::default);
    let mut paused = use_signal(|| true);
    let mut invalid = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            SculptureOrbit {
                label: "Print sculpture",
                render: move |view: SculptureOrbitState| {
                    let geometry = invalid().then(SculptureGeometryInput::default);
                    rsx! {
                        InkSculpture {
                            style: "height:220px",
                            form: form(),
                            tone: tone(),
                            treatment: treatment(),
                            geometry,
                            turn: view.turn,
                            pitch: view.pitch,
                            zoom: view.zoom,
                            paused: paused() || view.interacting,
                        }
                    }
                },
            }
            div { style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px",
                label { style: LABEL, "Form"
                    select {
                        style: CONTROL, id: "ink-form", value: form().as_str(),
                        onchange: move |e| form.set(GlyphForm::parse(&e.value()).unwrap_or_default()),
                        option { value: "bloom", "Bloom" }
                        option { value: "seed", "Seed" }
                        option { value: "pebble", "Pebble" }
                    }
                }
                label { style: LABEL, "Tone"
                    select {
                        style: CONTROL, id: "ink-tone", value: tone().as_str(),
                        onchange: move |e| tone.set(GlyphTone::parse(&e.value()).unwrap_or_default()),
                        option { value: "ink", "Ink" }
                        option { value: "rose", "Rose" }
                        option { value: "moss", "Moss" }
                        option { value: "sky", "Sky" }
                    }
                }
                label { style: LABEL, "Treatment"
                    select {
                        style: CONTROL, id: "ink-treatment", value: treatment().as_str(),
                        onchange: move |e| treatment.set(InkTreatment::parse(&e.value()).unwrap_or_default()),
                        option { value: "hatch", "Hatch" }
                        option { value: "crosshatch", "Crosshatch" }
                        option { value: "contour", "Contour" }
                    }
                }
                button {
                    style: CONTROL, id: "ink-pause", aria_pressed: "{paused}",
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume" } else { "Pause" }
                }
                button {
                    style: toggle_style(invalid()), id: "ink-invalid", aria_pressed: "{invalid}",
                    onclick: move |_| invalid.toggle(), "Invalid geometry"
                }
            }
        }
    }
}
