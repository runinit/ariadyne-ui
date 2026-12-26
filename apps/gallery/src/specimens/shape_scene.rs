use ariadyne_ui::ui::{
    Button, ButtonVariant, SceneShape, SculptureMaterial, ShapeScene, ShapeSceneDensity,
    ShapeScenePalette,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut alternate = use_signal(|| false);
    let mut cool = use_signal(|| false);
    let mut clay = use_signal(|| false);
    let shapes = if alternate() {
        vec![
            SceneShape::Daisy12,
            SceneShape::PebbleTall,
            SceneShape::ScallopedSquare,
            SceneShape::SeedWing,
            SceneShape::Crescent,
            SceneShape::Cloud3,
        ]
    } else {
        Vec::new()
    };
    rsx! {
        div { style: "display:grid;gap:20px;width:100%;max-width:600px;min-width:0;grid-template-columns:minmax(0,1fr)",
            ShapeScene {
                density: ShapeSceneDensity::Full,
                shapes,
                palette: if cool() { ShapeScenePalette::Cool } else { ShapeScenePalette::Cojeev },
                material: if clay() { SculptureMaterial::Clay } else { SculptureMaterial::Mixed },
            }
            Button {
                id: "scene-alternate", variant: ButtonVariant::Secondary,
                aria_pressed: alternate(), onclick: move |_| alternate.toggle(),
                "Change the shapes"
            }
            div { style: "display:flex;gap:12px;flex-wrap:wrap",
                Button {
                    id: "scene-cool", variant: ButtonVariant::Secondary,
                    aria_pressed: cool(), onclick: move |_| cool.toggle(),
                    "Cool"
                }
                Button {
                    id: "scene-clay", variant: ButtonVariant::Secondary,
                    aria_pressed: clay(), onclick: move |_| clay.toggle(),
                    "Clay"
                }
            }
        }
    }
}
