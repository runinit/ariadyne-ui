//! Shared Shape Studio interactive workbench matching upstream's `.v-shape-studio`.
//!
//! Used directly on `/docs/shape` (via `#[path]` in `apps/docs`) and in `apps/docs-embed`
//! for the landing page's `shape-playground` widget.

use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, CodeBlock, Collapsible, CollapsibleAppearance,
    CollapsibleContent, CollapsibleTrigger, CopyResult, Icon, IconSize, Label, ScrollArea,
    ScrollAreaType, ScrollAreaVariant, Select, SelectContent, SelectItem, SelectTrigger,
    SelectValue, Shape, ShapeArtwork, ShapeArtworkOptions, ShapeArtworkTone, ShapeName,
    SignatureShape, Slider, SliderThumbLabel, Switch, icons, shape_artwork_code, shape_artwork_svg,
};
use dioxus::prelude::*;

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

fn shape_name_rust(shape: ShapeName) -> String {
    format!("ShapeName::{shape:?}")
}

#[cfg(target_arch = "wasm32")]
fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 64);
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => {
                use std::fmt::Write;
                let _ = write!(out, "%{byte:02X}");
            }
        }
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn trigger_svg_download(svg: &str, filename: &str) -> bool {
    use wasm_bindgen::JsCast;
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return false;
    };
    let Ok(anchor) = doc.create_element("a") else {
        return false;
    };
    let data_uri = format!(
        "data:image/svg+xml;charset=utf-8,{}",
        encode_uri_component(svg)
    );
    let _ = anchor.set_attribute("href", &data_uri);
    let _ = anchor.set_attribute("download", filename);
    if let Some(el) = anchor.dyn_ref::<web_sys::HtmlElement>() {
        el.click();
        return true;
    }
    false
}

#[cfg(not(target_arch = "wasm32"))]
fn trigger_svg_download(_svg: &str, _filename: &str) -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn copy_text_to_clipboard(text: &str) {
    if let Some(window) = web_sys::window() {
        let clipboard = window.navigator().clipboard();
        let _ = clipboard.write_text(text);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn copy_text_to_clipboard(_text: &str) {}

#[component]
fn StudioSlider(
    label: &'static str,
    value: f64,
    min: f64,
    max: f64,
    unit: &'static str,
    #[props(default)] disabled: ReadSignal<bool>,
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
                value: vec![value],
                range: min..=max,
                disabled,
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

/// Interactive Shape Studio composing twelve living contours, layered artwork, SVG download,
/// RSX snippet generation, and an optional 36-mask static inventory.
#[component]
pub(crate) fn ShapeStudio(
    #[props(default = "The shape studio")] eyebrow: &'static str,
    #[props(default = "Choose a contour. Give it depth. Let it breathe.")] subtitle: &'static str,
    #[props(default = true)] initial_filled: bool,
    #[props(default = ShapeArtworkTone::Pink)] initial_tone: ShapeArtworkTone,
    #[props(default = false)] initial_ambient: bool,
    #[props(default = true)] show_inventory: bool,
) -> Element {
    let mut name = use_signal(|| SignatureShape::Daisy12);
    let mut tone = use_signal(|| initial_tone);
    let mut rotation = use_signal(|| 0.0_f64);
    let mut filled = use_signal(|| initial_filled);
    let mut shadow = use_signal(|| true);
    let mut shadow_angle = use_signal(|| 45.0_f64);
    let mut echo = use_signal(|| true);
    let mut echo_angle = use_signal(|| -18.0_f64);
    let mut ambient = use_signal(|| initial_ambient);
    let mut duration = use_signal(|| 8.0_f64);
    let mut target = use_signal(|| SignatureShape::Cushion);
    let mut shuffle_idx = use_signal(|| 0usize);
    let mut receipt = use_signal(String::new);

    use_effect(use_reactive((&initial_filled,), move |(f,)| {
        filled.set(f);
    }));
    use_effect(use_reactive((&initial_tone,), move |(t,)| {
        tone.set(t);
    }));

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

    let options = ShapeArtworkOptions {
        name: current,
        tone: current_tone,
        rotation: rotation(),
        filled: filled(),
        shadow: shadow(),
        shadow_angle: shadow_angle(),
        echo: echo(),
        echo_angle: echo_angle(),
        label: Some(format!("{} artwork", shape_label(current))),
        ambient: ambient(),
        morph_to: ambient().then_some(morph_to),
        morph_duration: duration(),
        motion_delay: 0.0,
    };
    let rsx_code = shape_artwork_code(&options);
    let download_options = options.clone();

    rsx! {
        section {
            class: "v-shape-studio",
            "data-shape-studio": "",
            aria_labelledby: "shape-studio-title",
            header { class: "v-shape-studio__heading",
                p { class: "v-shape-studio__eyebrow", "{eyebrow}" }
                h3 { id: "shape-studio-title",
                    "A little form."
                    br {}
                    "A lot of character."
                }
                p { "{subtitle}" }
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
                                    small { "{label}" }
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
                                checked: filled,
                                on_checked_change: move |v| filled.set(v),
                            }
                        }
                        div {
                            Label { r#for: "studio-shadow", "Cast shadow" }
                            Switch {
                                id: "studio-shadow",
                                checked: shadow,
                                on_checked_change: move |v| shadow.set(v),
                            }
                        }
                        div {
                            Label { r#for: "studio-echo", "Rear outline" }
                            Switch {
                                id: "studio-echo",
                                checked: echo,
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
            Collapsible { appearance: Some(CollapsibleAppearance::Inline),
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
                                value: morph_to.name(),
                                disabled: !ambient(),
                                on_value_change: move |val: Option<String>| {
                                    if let Some(name) = val
                                        && let Some((sig, _, _)) = STUDIO_SHAPES.iter().find(|(s, _, _)| s.name() == name)
                                    {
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
            div { class: "v-shape-studio__export",
                div {
                    h4 { "Made here. Yours to use." }
                    p {
                        "SVG is a still, transparent vector."
                        br {}
                        "Rust keeps your layers and motion."
                    }
                }
                Button {
                    onclick: move |_| {
                        let svg = shape_artwork_svg(&download_options, None);
                        let filename = format!("{}-{tone_css}.svg", download_options.name.name());
                        if trigger_svg_download(&svg, &filename) {
                            receipt.set(format!("Downloaded {filename}."));
                        } else {
                            receipt.set(format!("Prepared {filename} ({} bytes).", svg.len()));
                        }
                    },
                    Icon { icon: icons::DOWNLOAD }
                    "Download SVG"
                }
            }
            CodeBlock {
                code: rsx_code,
                language: "rust",
                title: "Your ShapeArtwork",
                copy_label: "Copy RSX snippet",
                on_copy_result: move |res: CopyResult| {
                    if matches!(res, CopyResult::Success) {
                        receipt.set("Copied ShapeArtwork RSX snippet.".to_owned());
                    }
                },
                wrap: true,
            }
            p { class: "v-shape-studio__receipt", role: "status",
                if receipt().is_empty() {
                    "Twelve compatible contours. Every setting travels with your RSX snippet."
                } else {
                    "{receipt}"
                }
            }
            if show_inventory {
                Collapsible { appearance: Some(CollapsibleAppearance::Inline),
                    CollapsibleTrigger { "Every silhouette" }
                    CollapsibleContent {
                        p { class: "v-shape-studio__hint",
                            "{ShapeName::ALL.len()} original masks, preserved. These are static Shape primitives; the twelve studio contours above can morph together."
                        }
                        ScrollArea {
                            variant: ScrollAreaVariant::Plain,
                            r#type: ScrollAreaType::Always,
                            class: "v-shape-studio__inventory",
                            aria_label: "Original shape inventory",
                            div { class: "v-shape-studio__masks",
                                for shape in ShapeName::ALL.iter().copied() {
                                    Button {
                                        key: "{shape.name()}",
                                        "data-legacy-shape": shape.name(),
                                        variant: ButtonVariant::Ghost,
                                        aria_label: format!("Copy {} shape", shape.name()),
                                        onclick: move |_| {
                                            let snippet = format!("Shape {{ name: {} }}", shape_name_rust(shape));
                                            copy_text_to_clipboard(&snippet);
                                            receipt.set(format!("Copied {snippet}."));
                                        },
                                        Shape { name: shape, style: "width:36px;height:36px" }
                                        small { "{shape.name()}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
