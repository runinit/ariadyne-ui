#[path = "sculpture_studio.rs"]
mod sculpture_studio;

use super::EmbedConfig;
use ariadyne_ui::Slot;
use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, ContourField, Dialog, DialogClose, DialogContent,
    DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, DitherPattern,
    FieldTone, GlyphForm, GlyphSet, GlyphTone, InkTreatment, OrganismAssembly, OrganismKind,
    PigmentField, PortalField, PortalSize, Preview, PreviewBackgroundVariant, SceneShape,
    SculptureMaterial, SculptureStudio, ShapeScene, ShapeSceneDensity, ShapeScenePalette,
};
use dioxus::prelude::*;

fn field_tone(value: &str) -> FieldTone {
    match value {
        "cool" => FieldTone::Cool,
        "warm" => FieldTone::Warm,
        _ => FieldTone::Balanced,
    }
}

fn pace(value: &str) -> f64 {
    match value {
        "0.5" => 0.5,
        "1.5" => 1.5,
        _ => 1.0,
    }
}

fn portal_size(value: &str) -> PortalSize {
    match value {
        "default" => PortalSize::Default,
        "lg" => PortalSize::Lg,
        _ => PortalSize::Sm,
    }
}

fn glyph_form(value: &str) -> GlyphForm {
    match value {
        "seed" => GlyphForm::Seed,
        "pebble" => GlyphForm::Pebble,
        _ => GlyphForm::Bloom,
    }
}

fn glyph_tone(value: &str) -> GlyphTone {
    match value {
        "sky" => GlyphTone::Sky,
        "moss" => GlyphTone::Moss,
        "ink" => GlyphTone::Ink,
        _ => GlyphTone::Rose,
    }
}

fn dither_pattern(value: &str) -> DitherPattern {
    match value {
        "halftone" => DitherPattern::Halftone,
        "diffusion" => DitherPattern::Diffusion,
        "stipple" => DitherPattern::Stipple,
        _ => DitherPattern::Ordered,
    }
}

fn glyph_set(value: &str) -> GlyphSet {
    match value {
        "digits" => GlyphSet::Digits,
        "letters" => GlyphSet::Letters,
        _ => GlyphSet::Density,
    }
}

fn ink_treatment(value: &str) -> InkTreatment {
    match value {
        "crosshatch" => InkTreatment::Crosshatch,
        "contour" => InkTreatment::Contour,
        _ => InkTreatment::Hatch,
    }
}

fn sculpture_studio(value: &str) -> SculptureStudio {
    match value {
        "petals" => SculptureStudio::Petals,
        "tiles" => SculptureStudio::Tiles,
        _ => SculptureStudio::Ribbons,
    }
}

fn distortion(value: &str) -> f64 {
    match value {
        "0.2" => 0.2,
        "0.9" => 0.9,
        _ => 0.5,
    }
}

fn particles(value: &str) -> f64 {
    match value {
        "600.0" => 600.0,
        "1200.0" => 1200.0,
        "3000.0" => 3000.0,
        _ => 3600.0,
    }
}

fn sculpture_material(value: &str) -> SculptureMaterial {
    match value {
        "clay" => SculptureMaterial::Clay,
        "glazed" => SculptureMaterial::Glazed,
        "grain" => SculptureMaterial::Grain,
        "ripple" => SculptureMaterial::Ripple,
        _ => SculptureMaterial::Mixed,
    }
}

fn shape_scene_palette(value: &str) -> ShapeScenePalette {
    match value {
        "cool" => ShapeScenePalette::Cool,
        "warm" => ShapeScenePalette::Warm,
        _ => ShapeScenePalette::Cojeev,
    }
}

fn preview_background_variant(value: &str) -> PreviewBackgroundVariant {
    match value {
        "grid" => PreviewBackgroundVariant::Grid,
        "weave" => PreviewBackgroundVariant::Weave,
        "pigment" => PreviewBackgroundVariant::Pigment,
        _ => PreviewBackgroundVariant::Dots,
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let demo = match name {
        "contour-field" | "pigment-field" => {
            shader_demo(name, field_tone(&config.tone), pace(&config.appearance))
        }
        "portal-field" => portal_field_demo(
            field_tone(&config.tone),
            pace(&config.appearance),
            portal_size(&config.size),
        ),
        "dither-sculpture" => rsx! {
            sculpture_studio::PrintSculptureStudio {
                form: glyph_form(&config.appearance),
                tone: glyph_tone(&config.tone),
                config: sculpture_studio::PrintStudioConfig::Dither {
                    pattern: dither_pattern(&config.secondary),
                },
            }
        },
        "glyph-sculpture" => rsx! {
            sculpture_studio::PrintSculptureStudio {
                form: glyph_form(&config.appearance),
                tone: glyph_tone(&config.tone),
                config: sculpture_studio::PrintStudioConfig::Glyph {
                    glyph_set: glyph_set(&config.secondary),
                },
            }
        },
        "ink-sculpture" => rsx! {
            sculpture_studio::PrintSculptureStudio {
                form: glyph_form(&config.appearance),
                tone: glyph_tone(&config.tone),
                config: sculpture_studio::PrintStudioConfig::Ink {
                    treatment: ink_treatment(&config.secondary),
                },
            }
        },
        "glass-sculpture" => rsx! {
            sculpture_studio::MaterialSculptureStudio {
                form: glyph_form(&config.appearance),
                tone: glyph_tone(&config.tone),
                config: sculpture_studio::MaterialStudioConfig::Glass {
                    studio: sculpture_studio(&config.secondary),
                },
            }
        },
        "flow-sculpture" => rsx! {
            sculpture_studio::MaterialSculptureStudio {
                form: glyph_form(&config.appearance),
                tone: glyph_tone(&config.tone),
                config: sculpture_studio::MaterialStudioConfig::Flow {
                    distortion: distortion(&config.secondary),
                },
            }
        },
        "particle-sculpture" => rsx! {
            sculpture_studio::MaterialSculptureStudio {
                form: glyph_form(&config.appearance),
                tone: glyph_tone(&config.tone),
                config: sculpture_studio::MaterialStudioConfig::Particle {
                    count: particles(&config.secondary),
                },
            }
        },
        "shape-scene" => shape_scene_demo(
            sculpture_material(&config.appearance),
            shape_scene_palette(&config.tone),
        ),
        "preview" => preview_demo(preview_background_variant(&config.appearance)),

        _ => return rsx! {},
    };
    let _ = compact;
    rsx! {
        div { class: "embed-demo embed-demo--wide",
            {demo}
        }
    }
}

fn shader_demo(name: &str, tone: FieldTone, appearance: f64) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        div { class: "embed-field-frame", style: "height:260px;display:grid;place-items:center",
            {
                match name {
                    "contour-field" => rsx! {
                        ContourField { tone, speed: appearance, paused: paused() }
                    },
                    "pigment-field" => rsx! {
                        PigmentField { tone, speed: appearance, paused: paused() }
                    },
                    _ => rsx! {},
                }
            }
            strong { style: "position:relative", "Studio notes" }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn portal_field_demo(tone: FieldTone, appearance: f64, size: PortalSize) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        PortalField {
            size,
            tone,
            speed: appearance,
            paused: paused(),
            interactive: true,
            strong { "Open studio" }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn shape_scene_demo(appearance: SculptureMaterial, tone: ShapeScenePalette) -> Element {
    let mut paused = use_signal(|| false);
    let mut alternate = use_signal(|| false);
    let shapes = if alternate() {
        vec![
            SceneShape::Crescent,
            SceneShape::Aster9,
            SceneShape::Cloud3,
            SceneShape::PebbleTall,
            SceneShape::Star4,
            SceneShape::Petal7,
        ]
    } else {
        vec![
            SceneShape::Blob4,
            SceneShape::Daisy12,
            SceneShape::PebbleSoft,
            SceneShape::ScallopedSquare,
            SceneShape::RibbonSoft,
            SceneShape::Heart,
        ]
    };
    rsx! {
        ShapeScene {
            shapes,
            density: ShapeSceneDensity::Full,
            material: appearance,
            palette: tone,
            animate: !paused(),
            interactive: !paused(),
            style: "height:300px;aspect-ratio:auto",
        }
        div { class: "embed-actions", style: "flex-wrap:wrap",
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| alternate.toggle(),
                "Change the shapes"
            }
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
            Dialog {
                DialogTrigger {
                    "data-testid": "webgl-yield-dialog-trigger",
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    },
                    "Inspect modal"
                }
                DialogContent {
                    "data-testid": "webgl-yield-dialog-content",
                    show_close_button: true,
                    DialogHeader {
                        DialogTitle { "Foreground priority" }
                        DialogDescription {
                            "Decorative WebGL draws yield while this modal is open without losing the WebGL2 context."
                        }
                    }
                    DialogFooter {
                        DialogClose {
                            "data-testid": "webgl-yield-dialog-close",
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            "Close"
                        }
                    }
                }
            }
        }
    }
}

fn preview_demo(appearance: PreviewBackgroundVariant) -> Element {
    let source = r#"rsx! { strong { "Studio notes" } }"#;
    rsx! {
        Preview {
            key: "{appearance.as_str()}",
            title: "Type sample",
            code: source,
            language: "rsx",
            default_pattern: appearance,
            strong { "Studio notes" }
        }
    }
}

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

pub(crate) fn render_hero_assembly() -> Element {
    rsx! {
        div { class: "launch-hero-assembly", style: "width:100%;max-width:620px;margin:auto;padding:var(--s-2)",
            OrganismAssembly {
                default_value: OrganismKind::Focus,
                auto_assemble: true,
                compositions: Some(vec![
                    OrganismKind::Focus,
                    OrganismKind::SidePanel,
                    OrganismKind::Chat,
                ]),
            }
        }
    }
}
