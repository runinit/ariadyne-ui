use ariadyne_ui::ui::{
    GlyphForm, GlyphSculpture, GlyphSet, GlyphTone, SculptureGeometryInput, SculptureOrbit,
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
    let mut set = use_signal(GlyphSet::default);
    let mut edges = use_signal(|| true);
    let mut paused = use_signal(|| true);
    let mut invalid = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            SculptureOrbit {
                label: "Print sculpture",
                render: move |view: SculptureOrbitState| {
                    let geometry = invalid().then(SculptureGeometryInput::default);
                    rsx! {
                        GlyphSculpture {
                            style: "height:220px",
                            form: form(), tone: tone(), glyph_set: set(), edge_matching: edges(),
                            geometry, turn: view.turn, pitch: view.pitch, zoom: view.zoom,
                            paused: paused() || view.interacting,
                        }
                    }
                },
            }
            div { style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:8px",
                label { style: LABEL, "Form"
                    select {
                        style: CONTROL, id: "glyph-form", value: form().as_str(),
                        onchange: move |e| form.set(GlyphForm::parse(&e.value()).unwrap_or_default()),
                        option { value: "bloom", "Bloom" }
                        option { value: "seed", "Seed" }
                        option { value: "pebble", "Pebble" }
                    }
                }
                label { style: LABEL, "Tone"
                    select {
                        style: CONTROL, id: "glyph-tone", value: tone().as_str(),
                        onchange: move |e| tone.set(GlyphTone::parse(&e.value()).unwrap_or_default()),
                        option { value: "ink", "Ink" }
                        option { value: "rose", "Rose" }
                        option { value: "moss", "Moss" }
                        option { value: "sky", "Sky" }
                    }
                }
                label { style: LABEL, "Glyph set"
                    select {
                        style: CONTROL, id: "glyph-set", value: set().as_str(),
                        onchange: move |e| set.set(GlyphSet::parse(&e.value()).unwrap_or_default()),
                        option { value: "density", "Density" }
                        option { value: "digits", "Digits" }
                        option { value: "letters", "Letters" }
                    }
                }
                button {
                    style: toggle_style(edges()), id: "glyph-edges", aria_pressed: "{edges}",
                    onclick: move |_| edges.toggle(), "Match edges"
                }
                button {
                    style: CONTROL, id: "glyph-pause", aria_pressed: "{paused}",
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume" } else { "Pause" }
                }
                button {
                    style: toggle_style(invalid()), id: "glyph-invalid", aria_pressed: "{invalid}",
                    onclick: move |_| invalid.toggle(), "Invalid geometry"
                }
            }
        }
    }
}
