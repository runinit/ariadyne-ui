use super::EmbedConfig;
use ariadyne_ui::ui::{
    AccordionGallery, AccordionGalleryItem, AccordionGalleryOrientation, Button, ButtonSize,
    ButtonVariant, ClickSpark, ContoursBackground, DitherDissolve, DotsBackground, ElasticMesh,
    FoldsBackground, GhostCursor, GrainDissolve, GridBackground, GuidedPointer, GuidedPointerGlyph,
    GuidedPointerPoint, ImageMasking, ImageMaskingMethod, ImageTrail, InfiniteSpiral,
    InfiniteSpiralDirection, InfiniteSpiralItem, MagicRings, Marquee, MarqueeDirection,
    MarqueeSpeed, MetaBalls, OrbitImage, OrbitImages, PebblesBackground, PixelSwap,
    ReferenceFieldTone, RippleDistortion, ScrollExpand, ScrollOrganism, SculptureOrbit,
    SculptureOrbitState, ShapeArtwork, SignatureShape, SproutsBackground, Strands,
    SunwashBackground, SwarmCursor, TargetCursor, WaveWipe, WeaveBackground,
};
use dioxus::prelude::*;

fn spacing(value: &str) -> f64 {
    match value {
        "16.0" => 16.0,
        "40.0" => 40.0,
        _ => 24.0,
    }
}

fn opacity(value: &str) -> f64 {
    match value {
        "0.08" => 0.08,
        "0.32" => 0.32,
        _ => 0.18,
    }
}

fn reference_field_tone(value: &str) -> ReferenceFieldTone {
    match value {
        "blue" => ReferenceFieldTone::Blue,
        "olive" => ReferenceFieldTone::Olive,
        "yellow" => ReferenceFieldTone::Yellow,
        _ => ReferenceFieldTone::Pink,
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

fn duration_ms(value: &str) -> f64 {
    match value {
        "450.0" => 450.0,
        "1400.0" => 1400.0,
        _ => 900.0,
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

fn reverse(value: &str) -> bool {
    value == "yes"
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

fn initial_scale(value: &str) -> f64 {
    match value {
        "0.4" => 0.4,
        "0.85" => 0.85,
        _ => 0.65,
    }
}

fn size(value: &str) -> f64 {
    match value {
        "120.0" => 120.0,
        _ => 88.0,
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
        "contours-background"
        | "dots-background"
        | "folds-background"
        | "grid-background"
        | "pebbles-background"
        | "sprouts-background"
        | "sunwash-background"
        | "weave-background" => {
            pattern_demo(name, spacing(&config.size), opacity(&config.appearance))
        }
        "click-spark" => click_spark_demo(
            reference_field_tone(&config.tone),
            sparks(&config.appearance),
        ),
        "elastic-mesh" | "ghost-cursor" | "magic-rings" | "meta-balls" | "strands"
        | "swarm-cursor" => canvas_demo(
            name,
            reference_field_tone(&config.tone),
            height(&config.size),
            pace(&config.appearance),
        ),
        "image-trail" | "ripple-distortion" => image_field_demo(
            name,
            reference_field_tone(&config.tone),
            height(&config.size),
            pace(&config.appearance),
        ),
        "dither-dissolve" | "grain-dissolve" | "wave-wipe" | "pixel-swap" => {
            transition_demo(name, duration_ms(&config.appearance))
        }
        "accordion-gallery" => {
            accordion_gallery_demo(accordion_gallery_orientation(&config.appearance))
        }
        "infinite-spiral" => infinite_spiral_demo(infinite_spiral_direction(&config.appearance)),
        "orbit-images" => orbit_images_demo(reverse(&config.appearance)),
        "image-masking" => image_masking_demo(
            signature_shape(&config.appearance),
            image_masking_method(&config.secondary),
        ),
        "guided-pointer" => guided_pointer_demo(guided_pointer_glyph(&config.appearance)),
        "marquee" => marquee_demo(
            marquee_direction(&config.appearance),
            marquee_speed(&config.secondary),
        ),
        "scroll-expand" => scroll_expand_demo(initial_scale(&config.appearance)),
        "scroll-organism" => {
            scroll_organism_demo(signature_shape(&config.appearance), size(&config.size))
        }
        "shape-artwork" => {
            shape_artwork_demo(signature_shape(&config.appearance), fill(&config.secondary))
        }
        "target-cursor" => target_cursor_demo(instant_tracking(&config.appearance)),
        "sculpture-orbit" => sculpture_orbit_demo(signature_shape(&config.appearance)),

        _ => return rsx! {},
    };
    let _ = compact;
    rsx! {
        div { class: "embed-demo embed-demo--wide",
            {demo}
        }
    }
}

fn pattern_demo(name: &str, spacing: f64, opacity: f64) -> Element {
    rsx! {
        div { class: "embed-field-frame", style: "display:grid;place-items:center;height:220px;background:var(--v-paper)",
            {
                match name {
                    "contours-background" => rsx! {
                        ContoursBackground { spacing, opacity }
                    },
                    "dots-background" => rsx! {
                        DotsBackground { spacing, opacity }
                    },
                    "folds-background" => rsx! {
                        FoldsBackground { spacing, opacity }
                    },
                    "grid-background" => rsx! {
                        GridBackground { spacing, opacity }
                    },
                    "pebbles-background" => rsx! {
                        PebblesBackground { spacing, opacity }
                    },
                    "sprouts-background" => rsx! {
                        SproutsBackground { spacing, opacity }
                    },
                    "sunwash-background" => rsx! {
                        SunwashBackground { spacing, opacity }
                    },
                    "weave-background" => rsx! {
                        WeaveBackground { spacing, opacity }
                    },
                    _ => rsx! {},
                }
            }
            strong { style: "position:relative", "Field notes" }
        }
    }
}

fn click_spark_demo(tone: ReferenceFieldTone, appearance: f64) -> Element {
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

fn canvas_demo(name: &str, tone: ReferenceFieldTone, size: f64, appearance: f64) -> Element {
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

fn image_field_demo(name: &str, tone: ReferenceFieldTone, size: f64, appearance: f64) -> Element {
    let images = ["coral", "steelblue", "seagreen", "orchid"]
        .map(sky_print)
        .to_vec();
    let mut paused = use_signal(|| false);
    rsx! {
        {
            match name {
                "image-trail" => rsx! {
                    ImageTrail {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                        images,
                    }
                },
                "ripple-distortion" => rsx! {
                    RippleDistortion {
                        height: size,
                        speed: appearance,
                        tone,
                        paused: paused(),
                        images,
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

fn transition_demo(name: &str, appearance: f64) -> Element {
    let mut active = use_signal(|| false);
    let first = rsx! {
        strong { style: "display:grid;place-items:center;height:180px;background:var(--v-beige)",
            "Daybreak"
        }
    };
    let second = rsx! {
        strong { style: "display:grid;place-items:center;height:180px;background:var(--v-blue);color:var(--v-on-accent)",
            "Nightfall"
        }
    };

    rsx! {
        {
            match name {
                "dither-dissolve" => rsx! {
                    DitherDissolve {
                        active,
                        duration: appearance,
                        first,
                        second,
                    }
                },
                "grain-dissolve" => rsx! {
                    GrainDissolve {
                        active,
                        duration: appearance,
                        first,
                        second,
                    }
                },
                "wave-wipe" => rsx! {
                    WaveWipe {
                        active,
                        duration: appearance,
                        first,
                        second,
                    }
                },
                "pixel-swap" => rsx! {
                    PixelSwap {
                        active,
                        duration: appearance,
                        first,
                        second,
                    }
                },
                _ => rsx! {},
            }
        }
        div { class: "embed-actions",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                aria_pressed: active().to_string(),
                onclick: move |_| active.toggle(),
                if active() { "Daybreak view" } else { "Night view" }
            }
        }
    }
}

fn accordion_gallery_demo(appearance: AccordionGalleryOrientation) -> Element {
    let items = ["coral", "steelblue", "seagreen", "orchid"]
        .into_iter()
        .map(|color| AccordionGalleryItem {
            id: color.into(),
            src: sky_print(color),
            alt: format!("Ivory sun over a ridge against a {color} sky"),
            title: color.into(),
            description: Some(format!("A {color} sky at dusk.")),
            href: None,
        })
        .collect::<Vec<_>>();
    rsx! {
        AccordionGallery {
            items,
            orientation: appearance,
            style: "min-height:300px;height:390px",
        }
    }
}

fn infinite_spiral_demo(appearance: InfiniteSpiralDirection) -> Element {
    let items = ["coral", "steelblue", "seagreen", "orchid"]
        .into_iter()
        .map(|color| InfiniteSpiralItem {
            id: color.into(),
            src: sky_print(color),
            alt: format!("Ivory sun over a ridge against a {color} sky"),
            title: Some(color.into()),
            href: None,
        })
        .collect::<Vec<_>>();
    rsx! {
        InfiniteSpiral { items, direction: appearance }
    }
}

fn orbit_images_demo(appearance: bool) -> Element {
    let images = ["coral", "steelblue", "seagreen", "orchid"]
        .into_iter()
        .map(|color| OrbitImage {
            src: sky_print(color),
            alt: String::new(),
        })
        .collect::<Vec<_>>();
    let mut paused = use_signal(|| false);
    rsx! {
        OrbitImages { images, paused, reverse: appearance,
            strong { "Four skies" }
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

fn guided_pointer_demo(appearance: GuidedPointerGlyph) -> Element {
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

fn scroll_expand_demo(appearance: f64) -> Element {
    let mut expanded = use_signal(|| false);
    rsx! {
        ScrollExpand {
            start_scale: appearance,
            progress: Some(if expanded() { 1.0 } else { 0.0 }),
            strong { style: "display:grid;place-items:center;height:180px;border-radius:var(--r-card);background:var(--v-beige);color:var(--v-text)",
                "Open edition"
            }
        }
        div { class: "embed-actions",
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                aria_pressed: expanded().to_string(),
                onclick: move |_| expanded.toggle(),
                "Full size"
            }
        }
    }
}

fn scroll_organism_demo(appearance: SignatureShape, size: f64) -> Element {
    rsx! {
        div { style: "position:relative;height:210px",
            span { "Scroll the page to move the shape." }
            ScrollOrganism {
                shape: appearance,
                size,
                travel: 18.0,
                style: "position:absolute;top:50%;right:25%",
            }
        }
    }
}

fn shape_artwork_demo(appearance: SignatureShape, secondary: bool) -> Element {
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

fn target_cursor_demo(appearance: bool) -> Element {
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
