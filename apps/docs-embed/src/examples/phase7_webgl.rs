use super::EmbedConfig;
use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, CodeBlock, Collapsible, CollapsibleContent,
    CollapsibleTrigger, ContourField, DitherPattern, DitherSculpture, FieldTone, FlowSculpture,
    GlassSculpture, GlyphForm, GlyphSculpture, GlyphSet, GlyphTone, Icon, IconSize, InkSculpture,
    InkTreatment, Label, OrganismAssembly, OrganismKind, ParticleSculpture, PigmentField,
    PortalField, PortalSize, Preview, PreviewBackgroundVariant, SceneShape, SculptureMaterial,
    SculptureStudio, Select, SelectContent, SelectItem, SelectTrigger, SelectValue, Shape,
    ShapeArtwork, ShapeArtworkTone, ShapeName, ShapeScene, ShapeScenePalette, SignatureShape,
    Slider, SliderThumbLabel, Switch, icons,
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

pub(crate) fn render_shape_playground() -> Element {
    rsx! {
        ShapeStudioWidget {}
    }
}

const STUDIO_SHAPES: &[(SignatureShape, ShapeName, &str)] = &[
    (SignatureShape::Daisy12, ShapeName::Daisy12, "Daisy"),
    (SignatureShape::Petal7, ShapeName::Petal7, "Petal"),
    (SignatureShape::Aster9, ShapeName::Aster9, "Aster"),
    (
        SignatureShape::Sunburst24,
        ShapeName::Sunburst24,
        "Sunburst",
    ),
    (SignatureShape::CloverSoft, ShapeName::CloverSoft, "Clover"),
    (SignatureShape::Cloud3, ShapeName::Cloud3, "Cloud"),
    (SignatureShape::PebbleSoft, ShapeName::PebbleSoft, "Pebble"),
    (
        SignatureShape::PebbleTall,
        ShapeName::PebbleTall,
        "Tall pebble",
    ),
    (SignatureShape::RibbonSoft, ShapeName::RibbonSoft, "Ribbon"),
    (
        SignatureShape::ScallopedSquare,
        ShapeName::ScallopedSquare,
        "Scallop",
    ),
    (SignatureShape::Cushion, ShapeName::Cushion, "Cushion"),
    (SignatureShape::SeedWing, ShapeName::SeedWing, "Seed"),
];

const STUDIO_TONES: &[(ShapeArtworkTone, &str, &str)] = &[
    (ShapeArtworkTone::Pink, "pink", "Pink"),
    (ShapeArtworkTone::Blue, "blue", "Blue"),
    (ShapeArtworkTone::Olive, "olive", "Olive"),
    (ShapeArtworkTone::Yellow, "yellow", "Yellow"),
];

fn shape_label(shape: SignatureShape) -> &'static str {
    STUDIO_SHAPES
        .iter()
        .find(|(s, _, _)| *s == shape)
        .map_or("Daisy", |(_, _, label)| *label)
}

fn shape_variant_code(shape: SignatureShape) -> &'static str {
    match shape {
        SignatureShape::Daisy12 => "SignatureShape::Daisy12",
        SignatureShape::Petal7 => "SignatureShape::Petal7",
        SignatureShape::Aster9 => "SignatureShape::Aster9",
        SignatureShape::Sunburst24 => "SignatureShape::Sunburst24",
        SignatureShape::CloverSoft => "SignatureShape::CloverSoft",
        SignatureShape::Cloud3 => "SignatureShape::Cloud3",
        SignatureShape::PebbleSoft => "SignatureShape::PebbleSoft",
        SignatureShape::PebbleTall => "SignatureShape::PebbleTall",
        SignatureShape::RibbonSoft => "SignatureShape::RibbonSoft",
        SignatureShape::ScallopedSquare => "SignatureShape::ScallopedSquare",
        SignatureShape::Cushion => "SignatureShape::Cushion",
        SignatureShape::SeedWing => "SignatureShape::SeedWing",
    }
}

fn tone_variant_code(tone: ShapeArtworkTone) -> &'static str {
    match tone {
        ShapeArtworkTone::Pink => "ShapeArtworkTone::Pink",
        ShapeArtworkTone::Blue => "ShapeArtworkTone::Blue",
        ShapeArtworkTone::Olive => "ShapeArtworkTone::Olive",
        ShapeArtworkTone::Yellow => "ShapeArtworkTone::Yellow",
    }
}

#[component]
fn StudioSlider(
    label: &'static str,
    value: f64,
    min: f64,
    max: f64,
    unit: &'static str,
    #[props(default)] disabled: bool,
    on_change: EventHandler<f64>,
) -> Element {
    let display = value.round() as i32;
    rsx! {
        div { class: "v-shape-studio__range",
            div {
                Label { "{label}" }
                output { "{display}{unit}" }
            }
            Slider {
                value: Some(vec![value]),
                min: min,
                max: max,
                step: 1.0,
                disabled: disabled,
                thumb_label: SliderThumbLabel::text(label),
                on_value_change: move |vals: Vec<f64>| {
                    if let Some(v) = vals.first().copied() {
                        on_change.call(v);
                    }
                },
            }
        }
    }
}

#[component]
fn ShapeStudioWidget() -> Element {
    let mut name = use_signal(|| SignatureShape::Daisy12);
    let mut tone = use_signal(|| ShapeArtworkTone::Pink);
    let mut rotation = use_signal(|| 0.0_f64);
    let mut filled = use_signal(|| true);
    let mut shadow = use_signal(|| true);
    let mut shadow_angle = use_signal(|| 45.0_f64);
    let mut echo = use_signal(|| true);
    let mut echo_angle = use_signal(|| -18.0_f64);
    // Start breathing on the landing page so visitors immediately see the living contour morph.
    let mut ambient = use_signal(|| true);
    let mut duration = use_signal(|| 8.0_f64);
    let mut target = use_signal(|| SignatureShape::Cushion);
    let mut shuffle_idx = use_signal(|| 0usize);
    let mut receipt = use_signal(String::new);

    let current = name();
    let current_tone = tone();
    let tone_css = STUDIO_TONES
        .iter()
        .find(|(t, _, _)| *t == current_tone)
        .map_or("pink", |(_, css, _)| *css);
    let morph_to = if target() == current {
        let pos = STUDIO_SHAPES
            .iter()
            .position(|(s, _, _)| *s == current)
            .unwrap_or(0);
        STUDIO_SHAPES[(pos + 1) % STUDIO_SHAPES.len()].0
    } else {
        target()
    };

    let mut rsx_code = format!(
        "rsx! {{\n    ShapeArtwork {{\n        name: {},\n        tone: {},\n",
        shape_variant_code(current),
        tone_variant_code(current_tone),
    );
    if rotation().round() as i32 != 0 {
        rsx_code.push_str(&format!("        rotation: {:.0}.0,\n", rotation().round()));
    }
    if !filled() {
        rsx_code.push_str("        filled: false,\n");
    }
    if !shadow() {
        rsx_code.push_str("        shadow: false,\n");
    } else if shadow_angle().round() as i32 != 45 {
        rsx_code.push_str(&format!(
            "        shadow_angle: {:.0}.0,\n",
            shadow_angle().round()
        ));
    }
    if !echo() {
        rsx_code.push_str("        echo: false,\n");
    } else if echo_angle().round() as i32 != -18 {
        rsx_code.push_str(&format!(
            "        echo_angle: {:.0}.0,\n",
            echo_angle().round()
        ));
    }
    if ambient() {
        rsx_code.push_str(&format!(
            "        ambient: true,\n        morph_to: Some({}),\n        morph_duration: {:.0}.0,\n",
            shape_variant_code(morph_to),
            duration().round(),
        ));
    }
    rsx_code.push_str("    }\n}");

    rsx! {
        section {
            class: "v-shape-studio",
            "data-shape-studio": "",
            aria_labelledby: "shape-studio-title",
            header { class: "v-shape-studio__heading",
                p { class: "v-shape-studio__eyebrow", "Anything but square" }
                h3 { id: "shape-studio-title",
                    "A little form."
                    br {}
                    "A lot of character."
                }
                p { "Choose a contour. Give it depth. Let it breathe between twelve morphing silhouettes." }
            }
            div { class: "v-shape-studio__desk",
                div { class: "v-shape-studio__proof",
                    span { class: "v-shape-studio__registration", aria_hidden: "true", "+" }
                    ShapeArtwork {
                        name: current,
                        tone: current_tone,
                        rotation: rotation(),
                        filled: filled(),
                        shadow: shadow(),
                        shadow_angle: shadow_angle(),
                        echo: echo(),
                        echo_angle: echo_angle(),
                        label: format!("{} artwork", shape_label(current)),
                        ambient: ambient(),
                        morph_to: Some(morph_to),
                        morph_duration: duration(),
                        class: "v-shape-studio__art",
                    }
                    div { class: "v-shape-studio__caption",
                        span { "{shape_label(current)}" }
                        small {
                            if ambient() {
                                "Morphing to {shape_label(morph_to)}"
                            } else {
                                "Still vector"
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            let step = (shuffle_idx() * 5 + 3) % (STUDIO_SHAPES.len() - 1) + 1;
                            shuffle_idx += 1;
                            let pos = STUDIO_SHAPES
                                .iter()
                                .position(|(s, _, _)| *s == name())
                                .unwrap_or(0);
                            let next = STUDIO_SHAPES[(pos + step) % STUDIO_SHAPES.len()].0;
                            name.set(next);
                            receipt.set(format!(
                                "{} selected. Your other settings are kept.",
                                shape_label(next)
                            ));
                        },
                        Icon { icon: icons::SHUFFLE, size: IconSize::Sm }
                        "Another silhouette"
                    }
                }
                div { class: "v-shape-studio__controls",
                    div { role: "group", aria_label: "Artwork colour",
                        p { class: "v-shape-studio__label", "01 / Colour" }
                        div { class: "v-shape-studio__tones",
                            for (t, css, label) in STUDIO_TONES {
                                Button {
                                    key: "{css}",
                                    variant: ButtonVariant::Ghost,
                                    aria_label: *label,
                                    aria_pressed: if current_tone == *t { "true" } else { "false" },
                                    onclick: move |_| tone.set(*t),
                                    span { aria_hidden: "true", style: "background:var(--v-{css})" }
                                    small { "{css}" }
                                }
                            }
                        }
                    }
                    fieldset { class: "v-shape-studio__layers",
                        legend { "02 / Layers" }
                        div {
                            Label { r#for: "studio-fill", "Solid fill" }
                            Switch {
                                id: "studio-fill",
                                checked: Some(filled()),
                                on_checked_change: move |v| filled.set(v),
                            }
                        }
                        div {
                            Label { r#for: "studio-shadow", "Cast shadow" }
                            Switch {
                                id: "studio-shadow",
                                checked: Some(shadow()),
                                on_checked_change: move |v| shadow.set(v),
                            }
                        }
                        div {
                            Label { r#for: "studio-echo", "Rear outline" }
                            Switch {
                                id: "studio-echo",
                                checked: Some(echo()),
                                on_checked_change: move |v| echo.set(v),
                            }
                        }
                    }
                    div { role: "group", aria_label: "Artwork motion",
                        p { class: "v-shape-studio__label", "03 / Motion" }
                        div { class: "v-shape-studio__motion",
                            Button {
                                variant: if !ambient() { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                aria_pressed: if !ambient() { "true" } else { "false" },
                                onclick: move |_| ambient.set(false),
                                Icon { icon: icons::PAUSE, size: IconSize::Sm }
                                "Still"
                            }
                            Button {
                                variant: if ambient() { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                aria_pressed: if ambient() { "true" } else { "false" },
                                onclick: move |_| ambient.set(true),
                                Icon { icon: icons::WIND, size: IconSize::Sm }
                                "Breathe"
                            }
                        }
                        p { class: "v-shape-studio__hint",
                            "Quiet settings always take priority."
                        }
                    }
                }
            }
            div { class: "v-shape-studio__tray", role: "group", aria_label: "Signature silhouettes",
                for (sig, shape_name, label) in STUDIO_SHAPES {
                    Button {
                        key: "{sig.name()}",
                        variant: ButtonVariant::Ghost,
                        aria_label: *label,
                        aria_pressed: if current == *sig { "true" } else { "false" },
                        onclick: move |_| {
                            name.set(*sig);
                            receipt.set(format!(
                                "{label} selected. Your other settings are kept."
                            ));
                        },
                        Shape {
                            name: *shape_name,
                            style: "width:36px;height:36px;--c:var(--v-{tone_css})",
                        }
                        small { "{label}" }
                    }
                }
            }
            Collapsible {
                CollapsibleTrigger { "Layer & motion details" }
                CollapsibleContent {
                    div { class: "v-shape-studio__details",
                        StudioSlider {
                            label: "Rotation",
                            value: rotation(),
                            min: -180.0,
                            max: 180.0,
                            unit: "°",
                            on_change: move |v| rotation.set(v),
                        }
                        StudioSlider {
                            label: "Shadow direction",
                            value: shadow_angle(),
                            min: -180.0,
                            max: 180.0,
                            unit: "°",
                            disabled: !shadow(),
                            on_change: move |v| shadow_angle.set(v),
                        }
                        StudioSlider {
                            label: "Outline angle",
                            value: echo_angle(),
                            min: -180.0,
                            max: 180.0,
                            unit: "°",
                            disabled: !echo(),
                            on_change: move |v| echo_angle.set(v),
                        }
                        StudioSlider {
                            label: "Breathe cycle",
                            value: duration(),
                            min: 4.0,
                            max: 20.0,
                            unit: "s",
                            disabled: !ambient(),
                            on_change: move |v| duration.set(v),
                        }
                        div {
                            Label { r#for: "studio-target", "Breathe towards" }
                            Select {
                                value: Some(morph_to.name().to_owned()),
                                disabled: !ambient(),
                                on_value_change: move |val: String| {
                                    if let Some((sig, _, _)) = STUDIO_SHAPES.iter().find(|(s, _, _)| s.name() == val) {
                                        target.set(*sig);
                                    }
                                },
                                SelectTrigger { id: "studio-target", aria_label: "Breathe towards",
                                    SelectValue { "{shape_label(morph_to)}" }
                                }
                                SelectContent {
                                    for (sig, _, label) in STUDIO_SHAPES {
                                        if *sig != current {
                                            SelectItem { key: "{sig.name()}", value: sig.name().to_owned(), "{label}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            CodeBlock {
                code: rsx_code,
                language: "rust",
                title: "Your ShapeArtwork (RSX)",
                copy_label: "Copy RSX",
                wrap: true,
            }
            p { class: "v-shape-studio__receipt", role: "status",
                if receipt().is_empty() {
                    "Twelve compatible contours. Every setting travels with your RSX snippet."
                } else {
                    "{receipt}"
                }
            }
        }
    }
}
