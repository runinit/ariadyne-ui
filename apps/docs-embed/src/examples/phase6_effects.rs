use super::EmbedConfig;
use ariadyne_ui::ui::{
    AccordionGallery, AccordionGalleryItem, AccordionGalleryOrientation, BodySecondary, Button,
    ButtonSize, ButtonVariant, ClickSpark, ContoursBackground, DitherDissolve, DotsBackground,
    ElasticMesh, FoldsBackground, GhostCursor, GrainDissolve, GridBackground, GuidedPointer,
    GuidedPointerGlyph, GuidedPointerPoint, Icon, IconSize, ImageMasking, ImageMaskingMethod,
    ImageTrail, InfiniteSpiral, InfiniteSpiralDirection, InfiniteSpiralItem, Label, MagicRings,
    Marquee, MarqueeDirection, MarqueeSpeed, Meta, MetaBalls, OrbitImage, OrbitImages,
    PebblesBackground, PixelSwap, ReferenceFieldTone, RippleDistortion, SculptureOrbit,
    SculptureOrbitState, ShapeArtwork, ShapeArtworkTone, SignatureShape, Slider, SliderOutput,
    SliderRange, SliderRow, SliderWrapper, SproutsBackground, Strands, SunwashBackground,
    SwarmCursor, TargetCursor, Title, WaveWipe, WeaveBackground, icons,
};
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_BACKGROUND_ID: AtomicUsize = AtomicUsize::new(1);

const STUDY_FILLS: [&str; 4] = ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"];

fn encode_uri_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unreserved {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StudyImage {
    alt: String,
    src: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GalleryStudy {
    id: &'static str,
    title: &'static str,
    alt: String,
    description: &'static str,
    src: String,
}

fn studio_images() -> Vec<StudyImage> {
    SignatureShape::ALL
        .iter()
        .take(6)
        .enumerate()
        .map(|(i, shape)| {
            let name = shape.name();
            let path = shape.path();
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 150"><rect width="120" height="150" fill="{}"/><path transform="translate(10 25)" d="{path}" fill="#FBF4E6" stroke="#111" stroke-width=".7"/></svg>"##,
                STUDY_FILLS[i % 4]
            );
            StudyImage {
                alt: format!("{} shape study", name.replace('-', " ")),
                src: format!("data:image/svg+xml,{}", encode_uri_component(&svg)),
            }
        })
        .collect()
}

fn gallery_studies() -> Vec<GalleryStudy> {
    const TITLES: [&str; 6] = ["Begin", "Gather", "Remember", "Grow", "Connect", "Return"];
    const DESCRIPTIONS: [&str; 6] = [
        "Every useful thing begins with a little room to explore.",
        "Bring the pieces together and find the next useful step.",
        "Keep the things that matter close enough to return to.",
        "Let a small idea become a dependable daily practice.",
        "Give related thoughts a place to meet.",
        "Pick up the thread exactly where you left it.",
    ];
    SignatureShape::ALL
        .iter()
        .take(6)
        .enumerate()
        .map(|(index, shape)| {
            let name = shape.name();
            let path = shape.path();
            let svg = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400"><rect width="300" height="400" fill="{}"/><path transform="translate(40 90) scale(2.2)" d="{path}" fill="#FBF4E6" stroke="#111" stroke-width=".45"/></svg>"##,
                STUDY_FILLS[index % 4]
            );
            GalleryStudy {
                id: name,
                title: TITLES[index],
                alt: format!("{} in a printed color field", name.replace('-', " ")),
                description: DESCRIPTIONS[index],
                src: format!("data:image/svg+xml,{}", encode_uri_component(&svg)),
            }
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TransitionKind {
    Dither,
    Grain,
    Wave,
}

fn reference_field_tone(value: &str) -> ReferenceFieldTone {
    reference_field_tone_for(value, ReferenceFieldTone::Pink)
}

fn reference_field_tone_for(value: &str, default: ReferenceFieldTone) -> ReferenceFieldTone {
    match value {
        "pink" => ReferenceFieldTone::Pink,
        "blue" => ReferenceFieldTone::Blue,
        "olive" => ReferenceFieldTone::Olive,
        "yellow" => ReferenceFieldTone::Yellow,
        _ => default,
    }
}

fn sparks(value: &str) -> f64 {
    match value {
        "24.0" => 24.0,
        _ => 10.0,
    }
}

fn height(value: &str) -> f64 {
    match value {
        "320.0" => 320.0,
        _ => 240.0,
    }
}

fn pace(value: &str) -> f64 {
    match value {
        "0.5" => 0.5,
        "1.5" => 1.5,
        _ => 1.0,
    }
}

fn accordion_gallery_orientation(value: &str) -> AccordionGalleryOrientation {
    match value {
        "vertical" => AccordionGalleryOrientation::Vertical,
        _ => AccordionGalleryOrientation::Horizontal,
    }
}

fn infinite_spiral_direction(value: &str) -> InfiniteSpiralDirection {
    match value {
        "down" => InfiniteSpiralDirection::Down,
        _ => InfiniteSpiralDirection::Up,
    }
}

fn signature_shape(value: &str) -> SignatureShape {
    match value {
        "clover-soft" => SignatureShape::CloverSoft,
        "pebble-soft" => SignatureShape::PebbleSoft,
        _ => SignatureShape::Daisy12,
    }
}

fn image_masking_method(value: &str) -> ImageMaskingMethod {
    match value {
        "clip" => ImageMaskingMethod::Clip,
        _ => ImageMaskingMethod::Mask,
    }
}

fn guided_pointer_glyph(value: &str) -> GuidedPointerGlyph {
    match value {
        "hand" => GuidedPointerGlyph::Hand,
        _ => GuidedPointerGlyph::Arrow,
    }
}

fn marquee_direction(value: &str) -> MarqueeDirection {
    match value {
        "right" => MarqueeDirection::Right,
        _ => MarqueeDirection::Left,
    }
}

fn marquee_speed(value: &str) -> MarqueeSpeed {
    match value {
        "normal" => MarqueeSpeed::Normal,
        "fast" => MarqueeSpeed::Fast,
        _ => MarqueeSpeed::Slow,
    }
}

fn fill(value: &str) -> bool {
    value != "no"
}

fn instant_tracking(value: &str) -> bool {
    value == "yes"
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let demo = match name {
        "contours-background" => rsx! {
            SubtleBackgroundDemo {
                name: "contours-background",
                title: "Contours",
                description: "Quiet contour lines make space for ideas to take shape.",
                compact,
            }
        },
        "dots-background" => rsx! {
            SubtleBackgroundDemo {
                name: "dots-background",
                title: "Dots",
                description: "A light rhythm of dots leaves your notes in focus.",
                compact,
            }
        },
        "folds-background" => rsx! {
            SubtleBackgroundDemo {
                name: "folds-background",
                title: "Folds",
                description: "Subtle paper folds add depth without getting in the way.",
                compact,
            }
        },
        "grid-background" => rsx! {
            SubtleBackgroundDemo {
                name: "grid-background",
                title: "Grid",
                description: "Fine rules give everyday work a little structure.",
                compact,
            }
        },
        "pebbles-background" => rsx! {
            SubtleBackgroundDemo {
                name: "pebbles-background",
                title: "Pebbles",
                description: "Scattered organic outlines keep the surface gently irregular.",
                compact,
            }
        },
        "sprouts-background" => rsx! {
            SubtleBackgroundDemo {
                name: "sprouts-background",
                title: "Sprouts",
                description: "Small botanical marks give new thoughts room to grow.",
                compact,
            }
        },
        "sunwash-background" => rsx! {
            SubtleBackgroundDemo {
                name: "sunwash-background",
                title: "Sunwash",
                description: "A broad wash of light sits quietly behind your work.",
                compact,
            }
        },
        "weave-background" => rsx! {
            SubtleBackgroundDemo {
                name: "weave-background",
                title: "Weave",
                description: "Softly woven lines bring a little texture to the page.",
                compact,
            }
        },
        "click-spark" => rsx! {
            ClickSparkDemo {
                tone: reference_field_tone(&config.tone),
                appearance: sparks(&config.appearance),
            }
        },
        "elastic-mesh" => rsx! {
            CanvasDemo {
                name: "elastic-mesh",
                tone: reference_field_tone(&config.tone),
                size: height(&config.size),
                appearance: pace(&config.appearance),
            }
        },
        "ghost-cursor" => rsx! {
            CanvasDemo {
                name: "ghost-cursor",
                tone: reference_field_tone(&config.tone),
                size: height(&config.size),
                appearance: pace(&config.appearance),
            }
        },
        "magic-rings" => rsx! {
            CanvasDemo {
                name: "magic-rings",
                tone: reference_field_tone(&config.tone),
                size: height(&config.size),
                appearance: pace(&config.appearance),
            }
        },
        "meta-balls" => rsx! {
            CanvasDemo {
                name: "meta-balls",
                tone: reference_field_tone(&config.tone),
                size: height(&config.size),
                appearance: pace(&config.appearance),
            }
        },
        "strands" => rsx! {
            CanvasDemo {
                name: "strands",
                tone: reference_field_tone(&config.tone),
                size: height(&config.size),
                appearance: pace(&config.appearance),
            }
        },
        "swarm-cursor" => rsx! {
            CanvasDemo {
                name: "swarm-cursor",
                tone: reference_field_tone(&config.tone),
                size: height(&config.size),
                appearance: pace(&config.appearance),
            }
        },
        "image-trail" => rsx! {
            ImageFieldDemo {
                name: "image-trail",
                tone: reference_field_tone_for(&config.variant, ReferenceFieldTone::Pink),
            }
        },
        "ripple-distortion" => rsx! {
            ImageFieldDemo {
                name: "ripple-distortion",
                tone: reference_field_tone_for(&config.variant, ReferenceFieldTone::Pink),
            }
        },
        "dither-dissolve" => rsx! {
            TransitionStudyDemo {
                kind: TransitionKind::Dither,
                tone: reference_field_tone_for(&config.variant, ReferenceFieldTone::Olive),
            }
        },
        "grain-dissolve" => rsx! {
            TransitionStudyDemo {
                kind: TransitionKind::Grain,
                tone: reference_field_tone_for(&config.variant, ReferenceFieldTone::Pink),
            }
        },
        "wave-wipe" => rsx! {
            TransitionStudyDemo {
                kind: TransitionKind::Wave,
                tone: reference_field_tone_for(&config.variant, ReferenceFieldTone::Blue),
            }
        },
        "pixel-swap" => rsx! { PixelSwapDemo {} },
        "accordion-gallery" => {
            let orientation = if config.variant.is_empty() {
                accordion_gallery_orientation(&config.appearance)
            } else {
                accordion_gallery_orientation(&config.variant)
            };
            accordion_gallery_demo(orientation)
        }
        "infinite-spiral" => {
            let direction = if config.variant.is_empty() {
                infinite_spiral_direction(&config.appearance)
            } else {
                infinite_spiral_direction(&config.variant)
            };
            rsx! { InfiniteSpiralDemo { direction } }
        }
        "orbit-images" => rsx! { OrbitImagesDemo {} },
        "image-masking" => image_masking_demo(
            signature_shape(&config.appearance),
            image_masking_method(&config.secondary),
        ),
        "guided-pointer" => rsx! {
            GuidedPointerDemo {
                appearance: guided_pointer_glyph(&config.appearance),
            }
        },
        "marquee" => marquee_demo(
            marquee_direction(&config.appearance),
            marquee_speed(&config.secondary),
        ),
        "shape-artwork" => rsx! {
            ShapeArtworkDemo {
                appearance: signature_shape(&config.appearance),
                secondary: fill(&config.secondary),
            }
        },
        "target-cursor" => rsx! {
            TargetCursorDemo {
                appearance: instant_tracking(&config.appearance),
            }
        },
        "sculpture-orbit" => sculpture_orbit_demo(signature_shape(&config.appearance)),

        _ => return rsx! {},
    };
    rsx! {
        div { class: "embed-demo embed-demo--wide",
            {demo}
        }
    }
}

#[component]
fn SubtleBackgroundDemo(
    name: &'static str,
    title: &'static str,
    description: &'static str,
    compact: bool,
) -> Element {
    let mut spacing = use_signal(|| 24.0_f64);
    let mut strength = use_signal(|| 16.0_f64);
    let mut notes = use_signal(|| 0_usize);
    let id = use_hook(|| format!("sb-{}", NEXT_BACKGROUND_ID.fetch_add(1, Ordering::Relaxed)));
    let spacing_id = format!("{id}-spacing");
    let strength_id = format!("{id}-strength");
    let sample_label = format!("{title} background sample");
    let noun = if notes() == 1 { "note" } else { "notes" };
    let min_height = if compact { 220 } else { 280 };
    let opacity = strength() / 100.0;

    rsx! {
        div {
            style: "display: grid; gap: 24px; width: 100%; min-width: 0;",
            section {
                aria_label: "{sample_label}",
                style: "position: relative; isolation: isolate; overflow: hidden; min-height: {min_height}px; display: grid; align-content: center; padding: clamp(20px, 5vw, 36px); border: 1px solid var(--v-border); border-radius: var(--r-card-sm); background: var(--v-paper);",
                {
                    match name {
                        "contours-background" => rsx! {
                            ContoursBackground { spacing: spacing(), opacity }
                        },
                        "dots-background" => rsx! {
                            DotsBackground { spacing: spacing(), opacity }
                        },
                        "folds-background" => rsx! {
                            FoldsBackground { spacing: spacing(), opacity }
                        },
                        "grid-background" => rsx! {
                            GridBackground { spacing: spacing(), opacity }
                        },
                        "pebbles-background" => rsx! {
                            PebblesBackground { spacing: spacing(), opacity }
                        },
                        "sprouts-background" => rsx! {
                            SproutsBackground { spacing: spacing(), opacity }
                        },
                        "sunwash-background" => rsx! {
                            SunwashBackground { spacing: spacing(), opacity }
                        },
                        "weave-background" => rsx! {
                            WeaveBackground { spacing: spacing(), opacity }
                        },
                        _ => rsx! {},
                    }
                }
                div {
                    style: "position: relative; z-index: 1; display: grid; justify-items: start; gap: 12px; max-width: 360px; min-width: 0;",
                    Title { style: "margin: 0;", "Room for your next thought." }
                    if !compact {
                        BodySecondary { style: "margin: 0; color: var(--v-text-2);", "{description}" }
                    }
                    Button {
                        size: ButtonSize::Sm,
                        onclick: move |_| notes.set(notes() + 1),
                        Icon { icon: icons::PLUS, size: IconSize::Sm, "aria-hidden": "true" }
                        "Add a note"
                    }
                    Meta {
                        role: "status",
                        aria_live: "polite",
                        style: "display: block; min-height: 20px; color: var(--v-text-2);",
                        "{notes()}"
                        " "
                        "{noun}"
                        " added."
                    }
                }
            }
            if !compact {
                div {
                    style: "display: flex; flex-wrap: wrap; gap: 24px;",
                    SliderWrapper {
                        style: "flex: 1 1 200px; max-width: 360px; min-width: 0;",
                        SliderRow {
                            Label { id: "{spacing_id}", "Pattern spacing" }
                            SliderOutput {
                                "{spacing() as i64}"
                                " px"
                            }
                        }
                        Slider {
                            aria_labelledby: "{spacing_id}",
                            value: vec![spacing()],
                            range: SliderRange::new(8.0, 80.0).with_step(4.0),
                            on_value_change: move |v: Vec<f64>| {
                                if let Some(&x) = v.first() {
                                    spacing.set(x);
                                }
                            },
                        }
                    }
                    SliderWrapper {
                        style: "flex: 1 1 200px; max-width: 360px; min-width: 0;",
                        SliderRow {
                            Label { id: "{strength_id}", "Pattern strength" }
                            SliderOutput {
                                "{strength() as i64}"
                                "%"
                            }
                        }
                        Slider {
                            aria_labelledby: "{strength_id}",
                            value: vec![strength()],
                            range: SliderRange::new(0.0, 40.0).with_step(1.0),
                            on_value_change: move |v: Vec<f64>| {
                                if let Some(&x) = v.first() {
                                    strength.set(x);
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ClickSparkDemo(tone: ReferenceFieldTone, appearance: f64) -> Element {
    let mut count = use_signal(|| 0_u32);
    rsx! {
        div { class: "embed-spark-stage",
            ClickSpark { height: 220.0, count: appearance, tone,
                div { style: "display:grid;place-items:center;min-height:220px;gap:var(--s-2)",
                    Button { onclick: move |_| count += 1, "Stamp a print" }
                }
            }
        }
        span { class: "embed-status", role: "status", "Click anywhere inside the frame · Prints stamped: {count}" }
    }
}

#[component]
fn CanvasDemo(name: &'static str, tone: ReferenceFieldTone, size: f64, appearance: f64) -> Element {
    let mut paused = use_signal(|| false);
    rsx! {
        {
            match name {
                "elastic-mesh" => rsx! {
                    ElasticMesh {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                    }
                },
                "ghost-cursor" => rsx! {
                    GhostCursor {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                    }
                },
                "magic-rings" => rsx! {
                    MagicRings {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                    }
                },
                "meta-balls" => rsx! {
                    MetaBalls {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                    }
                },
                "strands" => rsx! {
                    Strands {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                    }
                },
                "swarm-cursor" => rsx! {
                    SwarmCursor {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                    }
                },
                _ => rsx! {},
            }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| paused.toggle(),
                if paused() {
                    "Resume"
                } else {
                    "Pause"
                }
            }
        }
    }
}

fn sky_print(color: &str) -> String {
    format!(
        "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='320' height='320'%3E%3Crect width='320' height='320' fill='{color}'/%3E%3Ccircle cx='160' cy='135' r='82' fill='ivory'/%3E%3Cpath d='M0 220Q130 125 320 230V320H0Z' fill='midnightblue'/%3E%3C/svg%3E"
    )
}

#[component]
fn ImageFieldDemo(name: &'static str, tone: ReferenceFieldTone) -> Element {
    let images: Vec<String> = studio_images().into_iter().map(|img| img.src).collect();
    let mut paused = use_signal(|| false);
    let instruction = if name == "ripple-distortion" {
        "Move or tap the print to send a ripple through it. The image itself bends as the wave travels."
    } else {
        "Move across the field to leave a trail of shape studies. Tap to place one impression."
    };
    let label = if paused() {
        "Resume effect"
    } else {
        "Pause effect"
    };
    rsx! {
        div { style: "width: 100%; min-width: 0; display: grid; gap: 20px;",
            {
                match name {
                    "image-trail" => rsx! {
                        ImageTrail {
                            height: 320.0,
                            tone,
                            paused: paused(),
                            images,
                        }
                    },
                    "ripple-distortion" => rsx! {
                        RippleDistortion {
                            height: 320.0,
                            tone,
                            paused: paused(),
                            images,
                        }
                    },
                    _ => rsx! {},
                }
            }
            div { style: "display: flex; gap: 16px; flex-wrap: wrap; align-items: center;",
                Button {
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    "{label}"
                }
                p { style: "margin: 0; flex: 1 1 200px; color: var(--v-text-2); font-size: 14px;",
                    "{instruction}"
                }
            }
        }
    }
}

#[component]
fn GalleryScene(second: bool) -> Element {
    let background = if second {
        "var(--v-blue)"
    } else {
        "var(--v-pink)"
    };
    let shape = if second {
        SignatureShape::CloverSoft
    } else {
        SignatureShape::Daisy12
    };
    let tone = if second {
        ShapeArtworkTone::Olive
    } else {
        ShapeArtworkTone::Yellow
    };
    let heading = if second {
        "A little more possibility."
    } else {
        "A seed of an idea."
    };
    let subtitle = if second {
        "One thought, taking shape."
    } else {
        "Begin with something small."
    };
    rsx! {
        div {
            style: "min-height: 330px; display: grid; align-content: center; justify-items: center; gap: 16px; padding: 28px; background: {background}; color: var(--v-on-accent); text-align: center;",
            ShapeArtwork {
                name: shape,
                tone,
                width: "150",
                height: "150",
            }
            strong { style: "font-family: var(--font-display); font-size: 30px; line-height: 1.15;",
                "{heading}"
            }
            p { style: "margin: 0; font-size: 14px;", "{subtitle}" }
        }
    }
}

#[component]
fn TransitionStudyDemo(kind: TransitionKind, tone: ReferenceFieldTone) -> Element {
    let mut active = use_signal(|| false);
    let mut paused = use_signal(|| false);
    let first = rsx! { GalleryScene { second: false } };
    let second = rsx! { GalleryScene { second: true } };

    rsx! {
        div { style: "display: grid; gap: 18px; width: 100%; min-width: 0;",
            {
                match kind {
                    TransitionKind::Dither => rsx! {
                        DitherDissolve {
                            tone,
                            active,
                            paused: paused(),
                            first,
                            second,
                        }
                    },
                    TransitionKind::Grain => rsx! {
                        GrainDissolve {
                            tone,
                            active,
                            paused: paused(),
                            first,
                            second,
                        }
                    },
                    TransitionKind::Wave => rsx! {
                        WaveWipe {
                            tone,
                            active,
                            paused: paused(),
                            first,
                            second,
                        }
                    },
                }
            }
            div { style: "display: flex; flex-wrap: wrap; gap: 12px;",
                Button {
                    aria_pressed: if active() { "true" } else { "false" },
                    onclick: move |_| active.toggle(),
                    "Change scene"
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if paused() {
                        "Enable transition"
                    } else {
                        "Use still transitions"
                    }
                }
            }
            p { style: "margin: 0; font-size: 14px; color: var(--v-text-2);",
                "Change direction during the transition. Still mode completes the selected scene immediately."
            }
        }
    }
}

#[component]
fn PixelSwapDemo() -> Element {
    let mut active = use_signal(|| false);
    rsx! {
        div { style: "display: grid; gap: 20px; width: 100%; min-width: 0;",
            PixelSwap {
                active,
                first: rsx! {
                    div {
                        style: "display: grid; place-items: center; padding: 32px; min-height: 320px; background: var(--v-pink); color: var(--v-on-accent);",
                        ShapeArtwork {
                            name: SignatureShape::Daisy12,
                            tone: ShapeArtworkTone::Yellow,
                            width: "180",
                            height: "180",
                        }
                        strong { "A seed of an idea." }
                    }
                },
                second: rsx! {
                    div {
                        style: "display: grid; place-items: center; padding: 32px; min-height: 320px; background: var(--v-blue); color: var(--v-on-accent);",
                        ShapeArtwork {
                            name: SignatureShape::CloverSoft,
                            tone: ShapeArtworkTone::Olive,
                            width: "180",
                            height: "180",
                        }
                        strong { "Something taking shape." }
                    }
                },
            }
            Button {
                aria_pressed: if active() { "true" } else { "false" },
                onclick: move |_| active.toggle(),
                "Swap the study"
            }
        }
    }
}

fn accordion_gallery_demo(orientation: AccordionGalleryOrientation) -> Element {
    let items = gallery_studies()
        .into_iter()
        .take(4)
        .map(|study| AccordionGalleryItem {
            id: study.id.into(),
            src: study.src,
            alt: study.alt,
            title: study.title.into(),
            description: Some(study.description.into()),
            href: None,
        })
        .collect::<Vec<_>>();
    rsx! {
        AccordionGallery {
            items,
            orientation,
        }
    }
}

#[component]
fn InfiniteSpiralDemo(direction: InfiniteSpiralDirection) -> Element {
    let mut replaced = use_signal(|| false);
    let items = use_memo(move || {
        let studies = gallery_studies();
        if replaced() {
            studies
                .into_iter()
                .rev()
                .map(|study| InfiniteSpiralItem {
                    id: format!("{}-replacement", study.id),
                    src: study.src,
                    alt: study.alt,
                    title: Some(study.title.into()),
                    href: None,
                })
                .collect::<Vec<_>>()
        } else {
            studies
                .into_iter()
                .map(|study| InfiniteSpiralItem {
                    id: study.id.into(),
                    src: study.src,
                    alt: study.alt,
                    title: Some(study.title.into()),
                    href: None,
                })
                .collect::<Vec<_>>()
        }
    });
    rsx! {
        div { style: "display: grid; gap: 16px; width: 100%; min-width: 0;",
            InfiniteSpiral { items, direction }
            Button {
                variant: ButtonVariant::Secondary,
                aria_pressed: if replaced() { "true" } else { "false" },
                onclick: move |_| replaced.toggle(),
                "Replace images"
            }
        }
    }
}

#[component]
fn OrbitImagesDemo() -> Element {
    let mut paused = use_signal(|| false);
    let mut reverse = use_signal(|| false);
    let mut replaced = use_signal(|| false);
    let images = use_memo(move || {
        let mut images = studio_images()
            .into_iter()
            .map(|image| OrbitImage {
                src: image.src,
                alt: image.alt,
            })
            .collect::<Vec<_>>();
        if replaced() {
            images.reverse();
        }
        images
    });
    rsx! {
        div { style: "width: 100%; min-width: 0; display: grid; gap: 20px;",
            OrbitImages { images, paused, reverse,
                span { style: "font-family: var(--font-display); font-size: 30px; line-height: 1.1;",
                    "A family"
                    br {}
                    "of forms."
                }
            }
            div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
                Button {
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume orbit" } else { "Pause orbit" }
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if reverse() { "true" } else { "false" },
                    onclick: move |_| reverse.toggle(),
                    "Reverse direction"
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if replaced() { "true" } else { "false" },
                    onclick: move |_| replaced.toggle(),
                    "Replace images"
                }
            }
        }
    }
}

fn image_masking_demo(appearance: SignatureShape, secondary: ImageMaskingMethod) -> Element {
    rsx! {
        ImageMasking {
            src: sky_print("coral"),
            alt: "Ivory sun over a dark ridge at dusk",
            shape: appearance,
            method: secondary,
            style: "width:min(100%,240px);margin:auto",
        }
    }
}

#[component]
fn GuidedPointerDemo(appearance: GuidedPointerGlyph) -> Element {
    let mut end = use_signal(|| false);
    let points = vec![
        GuidedPointerPoint {
            id: "draft".into(),
            x: 0.22,
            y: 0.52,
            ..Default::default()
        },
        GuidedPointerPoint {
            id: "print".into(),
            x: 0.75,
            y: 0.52,
            click: true,
            ..Default::default()
        },
    ];
    let step = if end() { "print" } else { "draft" };
    rsx! {
        div { style: "position:relative;display:grid;grid-template-columns:1fr 1fr;place-items:center;height:180px;background:var(--v-beige)",
            span { "Draft" }
            span { "Print" }
            GuidedPointer {
                points,
                glyph: appearance,
                active_id: Some(step.to_owned()),
            }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| end.toggle(), "Next step" }
        }
        span { class: "embed-status", role: "status", "Current step: {step}" }
    }
}

fn marquee_demo(appearance: MarqueeDirection, secondary: MarqueeSpeed) -> Element {
    let items = ["Sketch", "Carve", "Ink", "Press", "Bind", "Publish"]
        .map(|word| {
            rsx! {
                span { class: "embed-marquee-item", "{word}" }
            }
        })
        .to_vec();
    rsx! {
        Marquee {
            items,
            label: "Printmaking steps",
            direction: appearance,
            speed: secondary,
        }
    }
}

#[component]
fn ShapeArtworkDemo(appearance: SignatureShape, secondary: bool) -> Element {
    let mut angle = use_signal(|| 0.0_f64);
    rsx! {
        ShapeArtwork {
            name: appearance,
            filled: secondary,
            rotation: angle(),
            style: "width:min(100%,210px);margin:auto",
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| angle += 30.0, "Rotate 30°" }
        }
    }
}

#[component]
fn TargetCursorDemo(appearance: bool) -> Element {
    let mut choice = use_signal(|| "Ink");
    rsx! {
        TargetCursor { paused: appearance,
            div { style: "display:flex;flex-wrap:wrap;justify-content:center;gap:1.5rem;padding:2rem 1rem",
                for label in ["Ink", "Paper"] {
                    Button {
                        key: "{label}",
                        aria_pressed: (choice() == label).to_string(),
                        onclick: move |_| choice.set(label),
                        "{label}"
                    }
                }
            }
        }
        span { role: "status", "{choice} selected" }
    }
}

fn sculpture_orbit_demo(appearance: SignatureShape) -> Element {
    let shape = appearance;
    rsx! {
        SculptureOrbit {
            label: "Rotate the paper cutout",
            render: move |view: SculptureOrbitState| {
                let SculptureOrbitState { turn, pitch, zoom, .. } = view;
                rsx! {
                    div { style: "display:grid;place-items:center;height:180px",
                        ShapeArtwork {
                            name: shape,
                            style: "width:110px;transform:perspective(420px) rotateX({pitch}deg) rotateY({turn}deg) scale({zoom})",
                        }
                    }
                }
            },
        }
    }
}
