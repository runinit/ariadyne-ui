use super::EmbedConfig;
use ariadyne_ui::ui::{
    Button, ButtonGroup, ButtonGroupItem, ButtonSize, ButtonVariant, ContourField, DitherPattern,
    DitherSculpture, FieldTone, FlowSculpture, GlassSculpture, GlyphForm, GlyphSculpture, GlyphSet,
    GlyphTone, InkSculpture, InkTreatment, ParticleSculpture, PigmentField, PortalField,
    PortalSize, Preview, PreviewBackgroundVariant, SceneShape, SculptureMaterial, SculptureStudio,
    SectionTitle, ShapeScene, ShapeScenePalette, Switch,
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
        "3000.0" => 3000.0,
        _ => 1200.0,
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
        "dither-sculpture" => dither_sculpture_demo(
            glyph_form(&config.appearance),
            glyph_tone(&config.tone),
            dither_pattern(&config.secondary),
        ),
        "glyph-sculpture" => glyph_sculpture_demo(
            glyph_form(&config.appearance),
            glyph_tone(&config.tone),
            glyph_set(&config.secondary),
        ),
        "ink-sculpture" => ink_sculpture_demo(
            glyph_form(&config.appearance),
            glyph_tone(&config.tone),
            ink_treatment(&config.secondary),
        ),
        "glass-sculpture" => glass_sculpture_demo(
            glyph_form(&config.appearance),
            glyph_tone(&config.tone),
            sculpture_studio(&config.secondary),
        ),
        "flow-sculpture" => flow_sculpture_demo(
            glyph_form(&config.appearance),
            glyph_tone(&config.tone),
            distortion(&config.secondary),
        ),
        "particle-sculpture" => particle_sculpture_demo(
            glyph_form(&config.appearance),
            glyph_tone(&config.tone),
            particles(&config.secondary),
        ),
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

fn dither_sculpture_demo(
    appearance: GlyphForm,
    tone: GlyphTone,
    secondary: DitherPattern,
) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        DitherSculpture {
            form: appearance,
            tone,
            pattern: secondary,
            pointer_tracking: true,
            paused: paused(),
            style: "height:280px",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn glyph_sculpture_demo(appearance: GlyphForm, tone: GlyphTone, secondary: GlyphSet) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        GlyphSculpture {
            form: appearance,
            tone,
            glyph_set: secondary,
            pointer_tracking: true,
            paused: paused(),
            style: "height:280px",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn ink_sculpture_demo(appearance: GlyphForm, tone: GlyphTone, secondary: InkTreatment) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        InkSculpture {
            form: appearance,
            tone,
            treatment: secondary,
            pointer_tracking: true,
            paused: paused(),
            style: "height:280px",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn glass_sculpture_demo(
    appearance: GlyphForm,
    tone: GlyphTone,
    secondary: SculptureStudio,
) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        GlassSculpture {
            form: appearance,
            tone,
            studio: secondary,
            pointer_tracking: true,
            paused: paused(),
            style: "height:300px",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn flow_sculpture_demo(appearance: GlyphForm, tone: GlyphTone, secondary: f64) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        FlowSculpture {
            form: appearance,
            tone,
            distortion: secondary,
            pointer_tracking: true,
            paused: paused(),
            style: "height:300px",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
            }
        }
    }
}

fn particle_sculpture_demo(appearance: GlyphForm, tone: GlyphTone, secondary: f64) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        ParticleSculpture {
            form: appearance,
            tone,
            count: secondary,
            pointer_tracking: true,
            paused: paused(),
            style: "height:300px",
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
    rsx! {
        ShapeScene {
            shapes: vec![SceneShape::Daisy12, SceneShape::Crescent],
            material: appearance,
            palette: tone,
            animate: !paused(),
            interactive: !paused(),
            style: "height:300px;aspect-ratio:auto",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() { "Resume" } else { "Pause" }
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
