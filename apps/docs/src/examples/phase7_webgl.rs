//! Live WebGL and sculpture guides and copyable Dioxus examples.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "contour-field" => &ComponentGuide {
            name: "contour-field",
            description: "Original topographic lines on the inherited paper surface, rendered in a fixed area.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["balanced", "cool", "warm"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Pace",
                    options: &["1.0", "0.5", "1.5"],
                },
            ],
            usage: &[
                "Give the parent a height and a positioned, isolated stacking context. Place readable content in a sibling above the field.",
            ],
            accessibility: &[
                "The field ignores pointer input. Check text contrast with the static fallback and keep a pause action outside the paint.",
            ],
            related: &["depth-background", "shape-scene"],
            rust_exports: &["ContourField", "FieldTone"],
            artwork_shape: "daisy-12",
        },
        "dither-sculpture" => &ComponentGuide {
            name: "dither-sculpture",
            description: "Depth-tested sculptural forms printed as ordered dots, halftone, error diffusion or stipple.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Form",
                    options: &["bloom", "seed", "pebble"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["rose", "sky", "moss", "ink"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Pattern",
                    options: &["ordered", "halftone", "diffusion", "stipple"],
                },
            ],
            usage: &[
                "Compare ordered dots with halftone or stipple. Tune grain_size and density to keep the silhouette legible.",
            ],
            accessibility: &[
                "Keep the sculpture decorative and describe any meaningful geometry in nearby text. Offer a pause action and respect reduced motion.",
            ],
            related: &["glyph-sculpture", "ink-sculpture", "sculpture-orbit"],
            rust_exports: &["DitherSculpture", "GlyphForm", "GlyphTone", "DitherPattern"],
            artwork_shape: "clover-soft",
        },
        "flow-sculpture" => &ComponentGuide {
            name: "flow-sculpture",
            description: "A rendered form responds to pointer strokes through a fluid distortion field.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Form",
                    options: &["bloom", "seed", "pebble"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["rose", "sky", "moss", "ink"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Distortion",
                    options: &["0.5", "0.2", "0.9"],
                },
            ],
            usage: &[
                "Move across the form to disturb its surface. Adjust spread and settle to control how long a stroke remains visible.",
            ],
            accessibility: &[
                "Keep the sculpture decorative and describe any meaningful geometry in nearby text. Offer a pause action and respect reduced motion.",
            ],
            related: &[
                "sculpture-orbit",
                "glyph-sculpture",
                "glass-sculpture",
                "particle-sculpture",
            ],
            rust_exports: &["FlowSculpture", "GlyphForm", "GlyphTone"],
            artwork_shape: "cloud-3",
        },
        "glass-sculpture" => &ComponentGuide {
            name: "glass-sculpture",
            description: "Translucent geometry bends an original patterned studio through a softly lit glass surface.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Form",
                    options: &["bloom", "seed", "pebble"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["rose", "sky", "moss", "ink"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Studio",
                    options: &["ribbons", "petals", "tiles"],
                },
            ],
            usage: &[
                "Choose the studio pattern seen through the form. Adjust frost and refraction to soften or bend it.",
            ],
            accessibility: &[
                "Keep the sculpture decorative and describe any meaningful geometry in nearby text. Offer a pause action and respect reduced motion.",
            ],
            related: &[
                "sculpture-orbit",
                "glyph-sculpture",
                "flow-sculpture",
                "particle-sculpture",
            ],
            rust_exports: &[
                "GlassSculpture",
                "SculptureStage",
                "GlyphForm",
                "GlyphTone",
                "SculptureStudio",
            ],
            artwork_shape: "pebble-soft",
        },
        "glyph-sculpture" => &ComponentGuide {
            name: "glyph-sculpture",
            description: "A real 3D surface drawn with glyphs, optional contour marks and your own local geometry.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Form",
                    options: &["bloom", "seed", "pebble"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["rose", "sky", "moss", "ink"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Alphabet",
                    options: &["density", "digits", "letters"],
                },
            ],
            usage: &[
                "Choose a glyph_set and adjust cell_size for the available space. Enable edge_matching for contour marks.",
            ],
            accessibility: &[
                "Keep the sculpture decorative and describe any meaningful geometry in nearby text. Offer a pause action and respect reduced motion.",
            ],
            related: &[
                "dither-sculpture",
                "ink-sculpture",
                "sculpture-orbit",
                "shape-scene",
            ],
            rust_exports: &[
                "GlyphSculpture",
                "SculptureSurface",
                "GlyphForm",
                "GlyphTone",
                "GlyphSet",
            ],
            artwork_shape: "crescent",
        },
        "ink-sculpture" => &ComponentGuide {
            name: "ink-sculpture",
            description: "Hatched and engraved marks follow the light and relief of a 3D form.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Form",
                    options: &["bloom", "seed", "pebble"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["ink", "rose", "sky", "moss"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Treatment",
                    options: &["hatch", "crosshatch", "contour"],
                },
            ],
            usage: &[
                "Choose a hatch treatment, then adjust mark_size, angle and relief to follow the light across the mesh.",
            ],
            accessibility: &[
                "Keep the sculpture decorative and describe any meaningful geometry in nearby text. Offer a pause action and respect reduced motion.",
            ],
            related: &["glyph-sculpture", "dither-sculpture", "sculpture-orbit"],
            rust_exports: &["InkSculpture", "GlyphForm", "GlyphTone", "InkTreatment"],
            artwork_shape: "flower-5",
        },
        "particle-sculpture" => &ComponentGuide {
            name: "particle-sculpture",
            description: "A cloud sampled from a real surface yields to the pointer and springs back into form.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Form",
                    options: &["bloom", "seed", "pebble"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["moss", "rose", "sky", "ink"],
                },
                ExtraControl {
                    key: "secondary",
                    label: "Particles",
                    options: &["3600.0", "600.0", "1200.0", "3000.0"],
                },
            ],
            usage: &[
                "Choose a count between 300 and 8000 particles. Adjust spring and damping to control their return after pointer input.",
            ],
            accessibility: &[
                "Keep the sculpture decorative and describe any meaningful geometry in nearby text. Offer a pause action and respect reduced motion.",
            ],
            related: &[
                "sculpture-orbit",
                "glyph-sculpture",
                "glass-sculpture",
                "flow-sculpture",
            ],
            rust_exports: &["ParticleSculpture", "GlyphForm", "GlyphTone"],
            artwork_shape: "daisy-12",
        },
        "pigment-field" => &ComponentGuide {
            name: "pigment-field",
            description: "An original GPU pigment wash using the active palette.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["balanced", "cool", "warm"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Pace",
                    options: &["1.0", "0.5", "1.5"],
                },
            ],
            usage: &[
                "Give the parent a height and a positioned, isolated stacking context. Place readable content in a sibling above the field.",
            ],
            accessibility: &[
                "The field ignores pointer input. Check text contrast with the static fallback and keep a pause action outside the paint.",
            ],
            related: &["depth-background", "shape-scene"],
            rust_exports: &["PigmentField", "FieldTone"],
            artwork_shape: "clover-soft",
        },
        "portal-field" => &ComponentGuide {
            name: "portal-field",
            description: "An organically warped luminous halo with a soft chromatic fringe behind real content.",
            variants: &[],
            sizes: &["sm", "default", "lg"],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "tone",
                    label: "Tone",
                    options: &["balanced", "cool", "warm"],
                },
                ExtraControl {
                    key: "appearance",
                    label: "Pace",
                    options: &["1.0", "0.5", "1.5"],
                },
            ],
            usage: &[
                "Place content inside the halo. Set interactive to let pointer movement distort the rim and use size to reserve space.",
            ],
            accessibility: &[
                "The canvas and fallback SVG are decorative. Keep the center readable with motion disabled.",
            ],
            related: &["magic-rings", "contour-field", "pigment-field"],
            rust_exports: &["PortalField", "FieldTone", "PortalSize"],
            artwork_shape: "cloud-3",
        },
        "preview" => &ComponentGuide {
            name: "preview",
            description: "Pairs a live component example with a code view and a copy action.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Background",
                options: &["dots", "grid", "weave", "pigment"],
            }],
            usage: &[
                "Pass the live example as children and the matching Rust source as code. Use default_pattern to choose the initial backdrop.",
                "For a separate background control, pass a PreviewBackgroundVariant to PreviewBackgroundPicker and handle on_value_change.",
            ],
            accessibility: &[
                "Give the example a descriptive title. Keep the keyboard tabs and copy announcement available.",
            ],
            related: &["code-block", "tabs", "pattern-background"],
            rust_exports: &[
                "Preview",
                "PreviewBackgroundPicker",
                "PreviewBackgroundVariant",
            ],
            artwork_shape: "pebble-soft",
        },
        "shape-scene" => &ComponentGuide {
            name: "shape-scene",
            description: "A tactile 3D composition made from Cojeev shapes, with a static fallback and motion preferences built in.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[
                ExtraControl {
                    key: "appearance",
                    label: "Material",
                    options: &["mixed", "clay", "glazed", "grain", "ripple"],
                },
                ExtraControl {
                    key: "tone",
                    label: "Palette",
                    options: &["cojeev", "cool", "warm"],
                },
            ],
            usage: &[
                "Choose a material and palette for the composition. Supply a vector of SceneShape values to repeat specific silhouettes.",
            ],
            accessibility: &[
                "Keep essential labels outside the scene. The still composition remains available without WebGL2 or animation.",
            ],
            related: &["shape", "text-reveal", "card"],
            rust_exports: &[
                "ShapeScene",
                "SceneShape",
                "SculptureMaterial",
                "ShapeScenePalette",
            ],
            artwork_shape: "crescent",
        },

        _ => return None,
    })
}

fn field_tone(value: &str) -> &'static str {
    match value {
        "cool" => "Cool",
        "warm" => "Warm",
        _ => "Balanced",
    }
}

fn pace(value: &str) -> f64 {
    match value {
        "0.5" => 0.5,
        "1.5" => 1.5,
        _ => 1.0,
    }
}

fn portal_size(value: &str) -> &'static str {
    match value {
        "default" => "Default",
        "lg" => "Lg",
        _ => "Sm",
    }
}

fn glyph_form(value: &str) -> &'static str {
    match value {
        "seed" => "Seed",
        "pebble" => "Pebble",
        _ => "Bloom",
    }
}

fn glyph_tone(value: &str) -> &'static str {
    match value {
        "sky" => "Sky",
        "moss" => "Moss",
        "ink" => "Ink",
        _ => "Rose",
    }
}

fn dither_pattern(value: &str) -> &'static str {
    match value {
        "halftone" => "Halftone",
        "diffusion" => "Diffusion",
        "stipple" => "Stipple",
        _ => "Ordered",
    }
}

fn glyph_set(value: &str) -> &'static str {
    match value {
        "digits" => "Digits",
        "letters" => "Letters",
        _ => "Density",
    }
}

fn ink_treatment(value: &str) -> &'static str {
    match value {
        "crosshatch" => "Crosshatch",
        "contour" => "Contour",
        _ => "Hatch",
    }
}

fn sculpture_studio(value: &str) -> &'static str {
    match value {
        "petals" => "Petals",
        "tiles" => "Tiles",
        _ => "Ribbons",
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

fn sculpture_material(value: &str) -> &'static str {
    match value {
        "clay" => "Clay",
        "glazed" => "Glazed",
        "grain" => "Grain",
        "ripple" => "Ripple",
        _ => "Mixed",
    }
}

fn shape_scene_palette(value: &str) -> &'static str {
    match value {
        "cool" => "Cool",
        "warm" => "Warm",
        _ => "Cojeev",
    }
}

fn preview_background_variant(value: &str) -> &'static str {
    match value {
        "grid" => "Grid",
        "weave" => "Weave",
        "pigment" => "Pigment",
        _ => "Dots",
    }
}

pub(super) fn code(name: &str, config: &PreviewConfig) -> String {
    let example = match name {
        "contour-field" | "pigment-field" => {
            let component = match name {
                "contour-field" => "ContourField",
                "pigment-field" => "PigmentField",
                _ => return String::new(),
            };
            format!(
                r##"let mut paused = use_signal(|| false);
rsx! {{
    div {{ style: "position:relative;isolation:isolate;overflow:hidden;height:240px;display:grid;place-items:center",
        {component} {{ tone: FieldTone::{tone}, speed: {appearance:?}, paused: paused() }}
        strong {{ style: "position:relative", "Studio notes" }}
    }}
    Button {{ onclick: move |_| paused.toggle(), if paused() {{ "Resume" }} else {{ "Pause" }} }}
}}"##,
                tone = field_tone(&config.tone),
                appearance = pace(&config.appearance)
            )
        }
        "portal-field" => {
            format!(
                r##"let mut paused = use_signal(|| false);
rsx! {{
    PortalField {{ size: PortalSize::{size}, tone: FieldTone::{tone}, speed: {appearance:?}, paused: paused(), interactive: true,
        strong {{ "Open studio" }}
    }}
    Button {{ onclick: move |_| paused.toggle(), if paused() {{ "Resume" }} else {{ "Pause" }} }}
}}"##,
                tone = field_tone(&config.tone),
                appearance = pace(&config.appearance),
                size = portal_size(&config.size)
            )
        }
        "dither-sculpture" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut tracking = use_signal(|| false);
let mut grain_size = use_signal(|| 3.0);
let mut geometry = use_signal(|| None::<SculptureGeometryInput>);
// On wasm32, decode local GLB, SVG, PNG or JPEG files:
// let mesh = load_sculpture_file(&blob).await?;
// geometry.set(Some(SculptureGeometryInput::from(mesh)));
rsx! {{
    SculptureOrbit {{
        label: "Print sculpture",
        render: move |view: SculptureOrbitState| rsx! {{
            DitherSculpture {{
                form: GlyphForm::{appearance},
                tone: GlyphTone::{tone},
                pattern: DitherPattern::{secondary},
                grain_size: grain_size(),
                geometry: geometry(),
                turn: view.turn,
                pitch: view.pitch,
                zoom: view.zoom,
                paused: paused() || view.interacting,
                pointer_tracking: tracking(),
            }}
        }},
    }}
    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Secondary, onclick: move |_| paused.toggle(),
        if paused() {{ "Resume sculpture" }} else {{ "Pause sculpture" }}
    }}
    Slider {{ range: SliderRange::new(1.5, 9.0).with_step(0.5), value: vec![grain_size()],
        on_value_change: move |v: Vec<f64>| if let Some(n) = v.first().copied() {{ grain_size.set(n); }},
    }}
    Switch {{ checked: tracking, on_checked_change: move |v| tracking.set(v) }}
}}"##,
                appearance = glyph_form(&config.appearance),
                tone = glyph_tone(&config.tone),
                secondary = dither_pattern(&config.secondary)
            )
        }
        "glyph-sculpture" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut tracking = use_signal(|| false);
let mut edge_matching = use_signal(|| true);
let mut cell_size = use_signal(|| 10.0);
let mut geometry = use_signal(|| None::<SculptureGeometryInput>);
// On wasm32, decode local GLB, SVG, PNG or JPEG files:
// let mesh = load_sculpture_file(&blob).await?;
// geometry.set(Some(SculptureGeometryInput::from(mesh)));
rsx! {{
    SculptureOrbit {{
        label: "Print sculpture",
        render: move |view: SculptureOrbitState| rsx! {{
            GlyphSculpture {{
                form: GlyphForm::{appearance},
                tone: GlyphTone::{tone},
                glyph_set: GlyphSet::{secondary},
                cell_size: cell_size(),
                edge_matching: edge_matching(),
                geometry: geometry(),
                turn: view.turn,
                pitch: view.pitch,
                zoom: view.zoom,
                paused: paused() || view.interacting,
                pointer_tracking: tracking(),
            }}
        }},
    }}
    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Secondary, onclick: move |_| paused.toggle(),
        if paused() {{ "Resume sculpture" }} else {{ "Pause sculpture" }}
    }}
    Slider {{ range: SliderRange::new(7.0, 20.0), value: vec![cell_size()],
        on_value_change: move |v: Vec<f64>| if let Some(n) = v.first().copied() {{ cell_size.set(n); }},
    }}
    Switch {{ checked: edge_matching, on_checked_change: move |v| edge_matching.set(v) }}
    Switch {{ checked: tracking, on_checked_change: move |v| tracking.set(v) }}
}}"##,
                appearance = glyph_form(&config.appearance),
                tone = glyph_tone(&config.tone),
                secondary = glyph_set(&config.secondary)
            )
        }
        "ink-sculpture" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut tracking = use_signal(|| false);
let mut mark_size = use_signal(|| 8.0);
let mut angle = use_signal(|| -25.0);
let mut relief = use_signal(|| 0.55);
let mut geometry = use_signal(|| None::<SculptureGeometryInput>);
// On wasm32, decode local GLB, SVG, PNG or JPEG files:
// let mesh = load_sculpture_file(&blob).await?;
// geometry.set(Some(SculptureGeometryInput::from(mesh)));
rsx! {{
    SculptureOrbit {{
        label: "Print sculpture",
        render: move |view: SculptureOrbitState| rsx! {{
            InkSculpture {{
                form: GlyphForm::{appearance},
                tone: GlyphTone::{tone},
                treatment: InkTreatment::{secondary},
                mark_size: mark_size(),
                angle: angle(),
                relief: relief(),
                geometry: geometry(),
                turn: view.turn,
                pitch: view.pitch,
                zoom: view.zoom,
                paused: paused() || view.interacting,
                pointer_tracking: tracking(),
            }}
        }},
    }}
    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Secondary, onclick: move |_| paused.toggle(),
        if paused() {{ "Resume sculpture" }} else {{ "Pause sculpture" }}
    }}
    Slider {{ range: SliderRange::new(4.0, 16.0), value: vec![mark_size()],
        on_value_change: move |v: Vec<f64>| if let Some(n) = v.first().copied() {{ mark_size.set(n); }},
    }}
    Slider {{ range: SliderRange::new(-90.0, 90.0).with_step(5.0), value: vec![angle()],
        on_value_change: move |v: Vec<f64>| if let Some(n) = v.first().copied() {{ angle.set(n); }},
    }}
    Switch {{ checked: relief() > 0.0, on_checked_change: move |on| relief.set(if on {{ 0.55 }} else {{ 0.0 }}) }}
    Switch {{ checked: tracking, on_checked_change: move |v| tracking.set(v) }}
}}"##,
                appearance = glyph_form(&config.appearance),
                tone = glyph_tone(&config.tone),
                secondary = ink_treatment(&config.secondary)
            )
        }
        "glass-sculpture" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut tracking = use_signal(|| false);
let mut renderer = use_signal(|| SculptureRendererState::Pending);
let mut refraction = use_signal(|| 1.45);
let mut frost = use_signal(|| 0.08);
let mut thickness = use_signal(|| 1.2);
let mut dispersion = use_signal(|| 0.55);
let mut geometry = use_signal(|| None::<SculptureGeometryInput>);
// On wasm32, decode local GLB, SVG, PNG or JPEG files:
// let mesh = load_sculpture_file(&blob).await?;
// geometry.set(Some(SculptureGeometryInput::from(mesh)));
rsx! {{
    SculptureOrbit {{
        label: "Material sculpture",
        render: move |view: SculptureOrbitState| rsx! {{
            GlassSculpture {{
                form: GlyphForm::{appearance},
                tone: GlyphTone::{tone},
                studio: SculptureStudio::{secondary},
                refraction: refraction(),
                frost: frost(),
                thickness: thickness(),
                dispersion: dispersion(),
                geometry: geometry(),
                turn: view.turn,
                pitch: view.pitch,
                zoom: view.zoom,
                paused: paused() || view.interacting,
                pointer_tracking: tracking(),
                on_renderer_change: move |state| renderer.set(state),
            }}
        }},
    }}
    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Secondary, onclick: move |_| paused.toggle(),
        if paused() {{ "Resume material" }} else {{ "Pause material" }}
    }}
    Slider {{ range: SliderRange::new(1.0, 2.2).with_step(0.05), value: vec![refraction()],
        on_value_change: move |v: Vec<f64>| if let Some(n) = v.first().copied() {{ refraction.set(n); }},
    }}
    Switch {{ checked: tracking, on_checked_change: move |v| tracking.set(v) }}
}}"##,
                appearance = glyph_form(&config.appearance),
                tone = glyph_tone(&config.tone),
                secondary = sculpture_studio(&config.secondary)
            )
        }
        "flow-sculpture" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut tracking = use_signal(|| true);
let mut pulse = use_signal(|| 0.0);
let mut renderer = use_signal(|| SculptureRendererState::Pending);
let mut distortion = use_signal(|| {secondary:?});
let mut chromatic = use_signal(|| 0.5);
let mut spread = use_signal(|| 0.14);
let mut settle = use_signal(|| 1.0);
let mut swirl = use_signal(|| 0.35);
let mut geometry = use_signal(|| None::<SculptureGeometryInput>);
// On wasm32, decode local GLB, SVG, PNG or JPEG files:
// let mesh = load_sculpture_file(&blob).await?;
// geometry.set(Some(SculptureGeometryInput::from(mesh)));
rsx! {{
    SculptureOrbit {{
        label: "Material sculpture",
        render: move |view: SculptureOrbitState| rsx! {{
            FlowSculpture {{
                form: GlyphForm::{appearance},
                tone: GlyphTone::{tone},
                distortion: distortion(),
                chromatic: chromatic(),
                spread: spread(),
                settle: settle(),
                swirl: swirl(),
                pulse: pulse(),
                geometry: geometry(),
                turn: view.turn,
                pitch: view.pitch,
                zoom: view.zoom,
                paused: paused() || view.interacting,
                pointer_tracking: tracking(),
                on_renderer_change: move |state| renderer.set(state),
            }}
        }},
    }}
    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Secondary, onclick: move |_| paused.toggle(),
        if paused() {{ "Resume material" }} else {{ "Pause material" }}
    }}
    Button {{ size: ButtonSize::Sm, disabled: paused() || renderer() != SculptureRendererState::Webgl,
        onclick: move |_| pulse.set(*pulse.peek() + 1.0),
        Icon {{ icon: icons::REFRESH }}
        "Stir the surface"
    }}
    Switch {{ checked: tracking, on_checked_change: move |v| tracking.set(v) }}
}}"##,
                appearance = glyph_form(&config.appearance),
                tone = glyph_tone(&config.tone),
                secondary = distortion(&config.secondary)
            )
        }
        "particle-sculpture" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut tracking = use_signal(|| true);
let mut pulse = use_signal(|| 0.0);
let mut renderer = use_signal(|| SculptureRendererState::Pending);
let mut count = use_signal(|| {secondary:?});
let mut size = use_signal(|| 2.3);
let mut strength = use_signal(|| 1.0);
let mut radius = use_signal(|| 0.4);
let mut spring = use_signal(|| 1.0);
let mut damping = use_signal(|| 1.0);
let mut swirl = use_signal(|| 0.35);
let mut geometry = use_signal(|| None::<SculptureGeometryInput>);
// On wasm32, decode local GLB, SVG, PNG or JPEG files:
// let mesh = load_sculpture_file(&blob).await?;
// geometry.set(Some(SculptureGeometryInput::from(mesh)));
rsx! {{
    SculptureOrbit {{
        label: "Material sculpture",
        render: move |view: SculptureOrbitState| rsx! {{
            ParticleSculpture {{
                form: GlyphForm::{appearance},
                tone: GlyphTone::{tone},
                count: count(),
                size: size(),
                strength: strength(),
                radius: radius(),
                spring: spring(),
                damping: damping(),
                swirl: swirl(),
                pulse: pulse(),
                geometry: geometry(),
                turn: view.turn,
                pitch: view.pitch,
                zoom: view.zoom,
                paused: paused() || view.interacting,
                pointer_tracking: tracking(),
                on_renderer_change: move |state| renderer.set(state),
            }}
        }},
    }}
    Button {{ size: ButtonSize::Sm, variant: ButtonVariant::Secondary, onclick: move |_| paused.toggle(),
        if paused() {{ "Resume material" }} else {{ "Pause material" }}
    }}
    Button {{ size: ButtonSize::Sm, disabled: paused() || renderer() != SculptureRendererState::Webgl,
        onclick: move |_| pulse += 1.0,
        Icon {{ icon: icons::SPARKLES }}
        "Scatter and return"
    }}
    Switch {{ checked: tracking, on_checked_change: move |v| tracking.set(v) }}
}}"##,
                appearance = glyph_form(&config.appearance),
                tone = glyph_tone(&config.tone),
                secondary = particles(&config.secondary)
            )
        }
        "shape-scene" => {
            format!(
                r##"let mut paused = use_signal(|| false);
let mut alternate = use_signal(|| false);
let shapes = if alternate() {{
    vec![SceneShape::Crescent, SceneShape::Aster9, SceneShape::Cloud3,
         SceneShape::PebbleTall, SceneShape::Star4, SceneShape::Petal7]
}} else {{
    vec![SceneShape::Blob4, SceneShape::Daisy12, SceneShape::PebbleSoft,
         SceneShape::ScallopedSquare, SceneShape::RibbonSoft, SceneShape::Heart]
}};
rsx! {{
    ShapeScene {{
        shapes,
        density: ShapeSceneDensity::Full,
        material: SculptureMaterial::{appearance},
        palette: ShapeScenePalette::{tone},
        animate: !paused(),
        interactive: !paused(),
        style: "height:300px;aspect-ratio:auto",
    }}
    Button {{ onclick: move |_| alternate.toggle(), "Change the shapes" }}
    Button {{ onclick: move |_| paused.toggle(), if paused() {{ "Resume" }} else {{ "Pause" }} }}
}}"##,
                appearance = sculpture_material(&config.appearance),
                tone = shape_scene_palette(&config.tone)
            )
        }
        "preview" => {
            format!(
                r##"let source = r#"rsx! {{ strong {{ "Studio notes" }} }}"#;
rsx! {{
    Preview {{
        title: "Type sample",
        code: source,
        language: "rsx",
        default_pattern: PreviewBackgroundVariant::{appearance},
        strong {{ "Studio notes" }}
    }}
}}"##,
                appearance = preview_background_variant(&config.appearance)
            )
        }

        _ => return String::new(),
    };
    let body = example.replace('\n', "\n    ");
    format!(
        "use ariadyne_ui::ui::*;\nuse dioxus::prelude::*;\n\nfn example() -> Element {{\n    {body}\n}}"
    )
}
