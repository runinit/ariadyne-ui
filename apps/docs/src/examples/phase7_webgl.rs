//! Live guide registration for phase7 webgl.

use super::{ComponentGuide, PreviewConfig};
use dioxus::prelude::*;

pub(super) fn guide(_name: &str) -> Option<&'static ComponentGuide> {
    None
}

pub(super) fn render(name: &str, _config: &PreviewConfig, _compact: bool) -> Element {
    rsx! {
        p { "data-chunk": "phase7_webgl", "The {name} example is coming soon." }
    }
}

pub(super) fn code(_name: &str, _config: &PreviewConfig) -> String {
    String::new()
}

use ariadyne_ui::ui::{
    ButtonGroup, ButtonGroupItem, FieldTone, PigmentField, SceneShape, SculptureMaterial,
    SectionTitle, ShapeScene, Switch,
};

pub(crate) fn render_atmosphere() -> Element {
    rsx! {
        div { class: "docs-atmosphere", aria_hidden: "true", inert: true,
            PigmentField { tone: FieldTone::Balanced, speed: 0.35, intensity: 0.8 }
        }
    }
}

pub(crate) fn render_pigment_bg() -> Element {
    rsx! {
        PigmentField { speed: 0.45, intensity: 0.8 }
    }
}

pub(crate) fn render_shape_playground() -> Element {
    rsx! {
        Playground {}
    }
}

#[component]
fn Playground() -> Element {
    let mut shape = use_signal(|| SceneShape::Daisy12);
    let mut clay = use_signal(|| false);
    let mut animate = use_signal(|| true);
    // ShapeScene owns visibility, reduced motion and the static WebGL fallback.
    rsx! {
        section {
            class: "docs-playground",
            aria_labelledby: "shape-playground-title",
            div { class: "docs-playground-controls",
                SectionTitle { id: "shape-playground-title", "Anything but square." }
                ButtonGroup {
                    aria_label: "Choose a shape",
                    value: Some(shape().as_str().to_owned()),
                    on_value_change: move |v: String| {
                        if let Some(next) = SceneShape::parse(&v) {
                            shape.set(next);
                        }
                    },
                    for (choice, label) in [
                        (SceneShape::Daisy12, "Daisy"),
                        (SceneShape::Crescent, "Crescent"),
                        (SceneShape::Cloud3, "Cloud"),
                    ]
                    {
                        ButtonGroupItem { key: "{label}", value: choice.as_str(), "{label}" }
                    }
                }
                label {
                    Switch {
                        checked: Some(clay()),
                        on_checked_change: move |v| clay.set(v),
                    }
                    "Clay finish"
                }
                label {
                    Switch {
                        checked: Some(animate()),
                        on_checked_change: move |v| animate.set(v),
                    }
                    "Animate"
                }
            }
            ShapeScene {
                shapes: vec![shape()],
                interactive: true,
                animate: animate(),
                material: if clay() { SculptureMaterial::Clay } else { SculptureMaterial::Mixed },
            }
        }
    }
}
