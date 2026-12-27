//! Interactive print and material sculpture studios ported from upstream examples.

use ariadyne_ui::{
    AsChild, Slot,
    ui::{
        BodySecondary, Button, ButtonSize, ButtonVariant, Card, DitherPattern, DitherSculpture,
        FlowSculpture, GlassSculpture, GlyphForm, GlyphSculpture, GlyphSet, GlyphTone, Icon,
        InkSculpture, InkTreatment, Input, Label, Meta, NativeSelect, NativeSelectOption,
        ParticleSculpture, SculptureGeometryInput, SculptureOrbit, SculptureOrbitState,
        SculptureRendererState, SculptureStudio, SectionTitle, Slider, SliderOutput, Switch, icons,
    },
};
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_STUDIO_ID: AtomicUsize = AtomicUsize::new(1);

const PRINT_IMPORT_HELP: &str = "Local only. GLB, filled SVG, PNG or JPEG. Up to 8 MiB and 4 million image pixels. Images become a shallow luminance relief; model materials are replaced by ink.";
const MATERIAL_IMPORT_HELP: &str = "Local files only: a self-contained GLB, filled SVG, PNG or JPEG. Up to 8 MiB and four million image pixels. The material uses the shape; original textures are replaced.";

/// Initial workbench configuration for [`PrintSculptureStudio`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PrintStudioConfig {
    Glyph { glyph_set: GlyphSet },
    Dither { pattern: DitherPattern },
    Ink { treatment: InkTreatment },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrintKind {
    Glyph,
    Dither,
    Ink,
}

impl PrintStudioConfig {
    const fn kind(self) -> PrintKind {
        match self {
            Self::Glyph { .. } => PrintKind::Glyph,
            Self::Dither { .. } => PrintKind::Dither,
            Self::Ink { .. } => PrintKind::Ink,
        }
    }
}

/// Initial workbench configuration for [`MaterialSculptureStudio`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum MaterialStudioConfig {
    Glass { studio: SculptureStudio },
    Flow { distortion: f64 },
    Particle { count: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MaterialKind {
    Glass,
    Flow,
    Particle,
}

impl MaterialStudioConfig {
    const fn kind(self) -> MaterialKind {
        match self {
            Self::Glass { .. } => MaterialKind::Glass,
            Self::Flow { .. } => MaterialKind::Flow,
            Self::Particle { .. } => MaterialKind::Particle,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct MovingObserver;

#[cfg(target_arch = "wasm32")]
struct MovingObserver {
    observer: web_sys::MutationObserver,
    _closure: wasm_bindgen::closure::Closure<dyn FnMut(wasm_bindgen::JsValue)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for MovingObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

#[cfg(target_arch = "wasm32")]
impl MovingObserver {
    fn attach(element: web_sys::Element, on_moving: Callback<bool>) -> Option<Self> {
        use std::{cell::Cell, rc::Rc};
        use wasm_bindgen::{JsCast, closure::Closure};

        let last = Rc::new(Cell::new(
            element.get_attribute("data-moving").as_deref() == Some("true"),
        ));
        on_moving.call(last.get());

        let observed = element.clone();
        let last_cb = Rc::clone(&last);
        let closure = Closure::<dyn FnMut(wasm_bindgen::JsValue)>::new(move |_| {
            let next = observed.get_attribute("data-moving").as_deref() == Some("true");
            if last_cb.replace(next) != next {
                on_moving.call(next);
            }
        });
        let observer = web_sys::MutationObserver::new(closure.as_ref().unchecked_ref()).ok()?;
        let init = web_sys::MutationObserverInit::new();
        // `js-sys` is not a direct dependency of `docs-embed`, so observe attributes directly and
        // deduplicate `data-moving` transitions above via `last_cb`.
        init.set_attributes(true);
        observer.observe_with_options(&element, &init).ok()?;
        Some(Self {
            observer,
            _closure: closure,
        })
    }
}

fn next_id(prefix: &str) -> String {
    format!(
        "{prefix}-{}",
        NEXT_STUDIO_ID.fetch_add(1, Ordering::Relaxed)
    )
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let rounded = (value * 100.0).round() / 100.0;
    let cleaned = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{cleaned:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[component]
fn StudioRange(
    label: &'static str,
    value: f64,
    min: f64,
    max: f64,
    #[props(default = 0.05)] step: f64,
    #[props(default = "")] unit: &'static str,
    #[props(default = false)] disabled: bool,
    #[props(default = "112px")] width: &'static str,
    #[props(default = "5ch")] output_min_width: &'static str,
    on_change: EventHandler<f64>,
) -> Element {
    let id = use_hook(|| next_id("sculpture-range"));
    let display = format_number(value);
    let slider_style = format!("width:{width};min-width:72px;flex:0 1 {width}");
    let output_style = format!("min-width:{output_min_width};font-variant-numeric:tabular-nums");
    rsx! {
        div { style: "display:grid;gap:9px;min-width:0;max-width:100%",
            Label {
                r#as: Some(AsChild::new(|slot: Slot| rsx! {
                    span { ..slot.attributes, {slot.children} }
                })),
                id: "{id}",
                "{label}"
            }
            div { style: "display:flex;align-items:center;gap:12px;min-width:0",
                Slider {
                    min,
                    max,
                    step,
                    disabled,
                    value: Some(vec![value]),
                    aria_labelledby: "{id}",
                    style: "{slider_style}",
                    on_value_change: move |next: Vec<f64>| {
                        if let Some(val) = next.first().copied() {
                            on_change.call(val);
                        }
                    },
                }
                SliderOutput { style: "{output_style}",
                    "{display}{unit}"
                }
            }
        }
    }
}

#[component]
fn SculptureFileImport(
    help: &'static str,
    geometry: Signal<Option<SculptureGeometryInput>>,
) -> Element {
    let id = use_hook(|| next_id("sculpture-import"));
    let mut geometry = geometry;
    let mut file_name = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut loading = use_signal(|| false);
    let mut generation = use_signal(|| 0_u64);

    let clear = move |_| {
        let next = *generation.peek() + 1;
        generation.set(next);
        geometry.set(None);
        file_name.set(String::new());
        error.set(String::new());
        loading.set(false);
    };

    let has_geometry = geometry().is_some();
    let is_loading = loading();
    let current_error = error();
    let current_name = file_name();

    rsx! {
        div { style: "display:grid;gap:10px;width:100%;min-width:0;max-width:100%;box-sizing:border-box;border-top:1px solid var(--v-border);padding-top:20px",
            Label { r#for: "{id}-file", "Try your own shape" }
            Input {
                id: "{id}-file",
                r#type: "file",
                accept: ".glb,.svg,.png,.jpg,.jpeg",
                aria_describedby: "{id}-file-help",
                style: "width:100%;max-width:440px;height:auto;padding:12px;cursor:pointer;box-sizing:border-box",
                onchange: move |event: FormEvent| {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = event;
                    }
                    #[cfg(target_arch = "wasm32")]
                    {
                        use wasm_bindgen::JsCast;
                        let Some(input) = event
                            .data()
                            .downcast::<web_sys::Event>()
                            .and_then(web_sys::Event::target)
                            .and_then(|target| target.dyn_into::<web_sys::HtmlInputElement>().ok())
                        else {
                            return;
                        };
                        let file = input.files().and_then(|list| list.item(0));
                        input.set_value("");
                        let Some(file) = file else {
                            return;
                        };
                        let name = file.name();
                        let blob: web_sys::Blob = file.into();
                        let current = *generation.peek() + 1;
                        generation.set(current);
                        loading.set(true);
                        error.set(String::new());
                        spawn(async move {
                            let result = ariadyne_ui::ui::load_sculpture_file(&blob).await;
                            if *generation.peek() != current {
                                return;
                            }
                            match result {
                                Ok(mesh) => {
                                    geometry.set(Some(SculptureGeometryInput::from(mesh)));
                                    file_name.set(name);
                                    error.set(String::new());
                                }
                                Err(message) => {
                                    error.set(message);
                                }
                            }
                            loading.set(false);
                        });
                    }
                },
            }
            Meta { id: "{id}-file-help", "{help}" }
            div {
                role: "status",
                aria_live: "polite",
                style: "min-height:20px;overflow-wrap:anywhere",
                if is_loading {
                    Meta { "Reading the local shape…" }
                } else if !current_error.is_empty() {
                    Meta { "{current_error} The current sculpture is unchanged." }
                } else if !current_name.is_empty() {
                    Meta { "Showing {current_name}" }
                }
            }
            if has_geometry || is_loading {
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    style: "justify-self:start",
                    onclick: clear,
                    if is_loading {
                        "Cancel import"
                    } else {
                        "Return to built-in forms"
                    }
                }
            }
        }
    }
}

/// Interactive studio for [`GlyphSculpture`], [`DitherSculpture`], and [`InkSculpture`].
#[component]
pub(super) fn PrintSculptureStudio(
    form: GlyphForm,
    tone: GlyphTone,
    config: PrintStudioConfig,
) -> Element {
    let id = use_hook(|| next_id("print-studio"));
    let kind = config.kind();

    let mut form_state = use_signal(|| form);
    let mut tone_state = use_signal(|| tone);
    let mut glyph_set_state = use_signal(|| match config {
        PrintStudioConfig::Glyph { glyph_set } => glyph_set,
        _ => GlyphSet::Density,
    });
    let mut pattern_state = use_signal(|| match config {
        PrintStudioConfig::Dither { pattern } => pattern,
        _ => DitherPattern::Ordered,
    });
    let mut treatment_state = use_signal(|| match config {
        PrintStudioConfig::Ink { treatment } => treatment,
        _ => InkTreatment::Hatch,
    });
    let mut paused = use_signal(|| false);
    let mut tracking = use_signal(|| false);
    let mut edge_matching = use_signal(|| true);
    let mut cell_size = use_signal(|| 10.0_f64);
    let mut grain_size = use_signal(|| 3.0_f64);
    let mut mark_size = use_signal(|| 8.0_f64);
    let mut angle = use_signal(|| -25.0_f64);
    let mut relief = use_signal(|| 0.55_f64);
    let geometry = use_signal(|| None::<SculptureGeometryInput>);

    use_effect(use_reactive(&form, move |next| {
        if *form_state.peek() != next {
            form_state.set(next);
        }
    }));
    use_effect(use_reactive(&tone, move |next| {
        if *tone_state.peek() != next {
            tone_state.set(next);
        }
    }));
    use_effect(use_reactive(&config, move |next| match next {
        PrintStudioConfig::Glyph { glyph_set } => {
            if *glyph_set_state.peek() != glyph_set {
                glyph_set_state.set(glyph_set);
            }
        }
        PrintStudioConfig::Dither { pattern } => {
            if *pattern_state.peek() != pattern {
                pattern_state.set(pattern);
            }
        }
        PrintStudioConfig::Ink { treatment } => {
            if *treatment_state.peek() != treatment {
                treatment_state.set(treatment);
            }
        }
    }));

    let (title, description) = match kind {
        PrintKind::Glyph => (
            "A thought, in characters.",
            "Characters gather around a real surface. Turn it and watch the outline find new marks.",
        ),
        PrintKind::Dither => (
            "A form, a thousand small dots.",
            "A small print study: the shadows become dots and the light leaves room for paper.",
        ),
        PrintKind::Ink => (
            "Light finds a line.",
            "Lines follow the depth of the sculpture, opening into delicate breaks as they meet the light.",
        ),
    };

    let current_form = form_state();
    let current_tone = tone_state();
    let current_glyph_set = glyph_set_state();
    let current_pattern = pattern_state();
    let current_treatment = treatment_state();
    let has_geometry = geometry().is_some();
    let control_style = "display:grid;gap:8px;min-width:0";

    rsx! {
        div { style: "display:grid;gap:24px;width:100%;min-width:0;max-width:100%;box-sizing:border-box",
            Card { style: "display:grid;gap:16px;width:100%;min-width:0;max-width:100%;box-sizing:border-box;padding:clamp(18px,4vw,32px);background:var(--card)",
                div { style: "display:grid;gap:10px;max-width:560px;min-width:0",
                    SectionTitle {
                        r#as: Some(AsChild::new(|slot: Slot| rsx! {
                            h3 { ..slot.attributes, {slot.children} }
                        })),
                        style: "margin:0",
                        "{title}"
                    }
                    BodySecondary { style: "margin:0", "{description}" }
                }
                SculptureOrbit {
                    label: "Print sculpture",
                    render: move |view: SculptureOrbitState| match kind {
                        PrintKind::Glyph => rsx! {
                            GlyphSculpture {
                                form: form_state(),
                                tone: tone_state(),
                                geometry: geometry(),
                                cell_size: cell_size(),
                                glyph_set: glyph_set_state(),
                                edge_matching: edge_matching(),
                                turn: view.turn,
                                pitch: view.pitch,
                                zoom: view.zoom,
                                paused: paused() || view.interacting,
                                pointer_tracking: tracking(),
                            }
                        },
                        PrintKind::Dither => rsx! {
                            DitherSculpture {
                                form: form_state(),
                                tone: tone_state(),
                                geometry: geometry(),
                                pattern: pattern_state(),
                                grain_size: grain_size(),
                                turn: view.turn,
                                pitch: view.pitch,
                                zoom: view.zoom,
                                paused: paused() || view.interacting,
                                pointer_tracking: tracking(),
                            }
                        },
                        PrintKind::Ink => rsx! {
                            InkSculpture {
                                form: form_state(),
                                tone: tone_state(),
                                geometry: geometry(),
                                treatment: treatment_state(),
                                mark_size: mark_size(),
                                angle: angle(),
                                relief: relief(),
                                turn: view.turn,
                                pitch: view.pitch,
                                zoom: view.zoom,
                                paused: paused() || view.interacting,
                                pointer_tracking: tracking(),
                            }
                        },
                    },
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:20px;align-items:end;min-width:0;max-width:100%",
                div { style: control_style,
                    Label { r#for: "{id}-form", "Form" }
                    NativeSelect {
                        id: "{id}-form",
                        value: current_form.as_str(),
                        disabled: has_geometry,
                        onchange: move |event: FormEvent| {
                            if let Some(next) = GlyphForm::parse(&event.value()) {
                                form_state.set(next);
                            }
                        },
                        NativeSelectOption { value: "bloom", selected: current_form == GlyphForm::Bloom, "Bloom" }
                        NativeSelectOption { value: "seed", selected: current_form == GlyphForm::Seed, "Seed" }
                        NativeSelectOption { value: "pebble", selected: current_form == GlyphForm::Pebble, "Pebble" }
                    }
                }
                div { style: control_style,
                    Label { r#for: "{id}-tone", "Ink color" }
                    NativeSelect {
                        id: "{id}-tone",
                        value: current_tone.as_str(),
                        onchange: move |event: FormEvent| {
                            if let Some(next) = GlyphTone::parse(&event.value()) {
                                tone_state.set(next);
                            }
                        },
                        NativeSelectOption { value: "ink", selected: current_tone == GlyphTone::Ink, "Ink" }
                        NativeSelectOption { value: "rose", selected: current_tone == GlyphTone::Rose, "Rose" }
                        NativeSelectOption { value: "moss", selected: current_tone == GlyphTone::Moss, "Moss" }
                        NativeSelectOption { value: "sky", selected: current_tone == GlyphTone::Sky, "Sky" }
                    }
                }
                match kind {
                    PrintKind::Glyph => rsx! {
                        div { style: control_style,
                            Label { r#for: "{id}-set", "Characters" }
                            NativeSelect {
                                id: "{id}-set",
                                value: current_glyph_set.as_str(),
                                onchange: move |event: FormEvent| {
                                    if let Some(next) = GlyphSet::parse(&event.value()) {
                                        glyph_set_state.set(next);
                                    }
                                },
                                NativeSelectOption { value: "density", selected: current_glyph_set == GlyphSet::Density, "Density" }
                                NativeSelectOption { value: "digits", selected: current_glyph_set == GlyphSet::Digits, "Digits" }
                                NativeSelectOption { value: "letters", selected: current_glyph_set == GlyphSet::Letters, "Letters" }
                            }
                        }
                    },
                    PrintKind::Dither => rsx! {
                        div { style: control_style,
                            Label { r#for: "{id}-pattern", "Print pattern" }
                            NativeSelect {
                                id: "{id}-pattern",
                                value: current_pattern.as_str(),
                                onchange: move |event: FormEvent| {
                                    if let Some(next) = DitherPattern::parse(&event.value()) {
                                        pattern_state.set(next);
                                    }
                                },
                                NativeSelectOption { value: "ordered", selected: current_pattern == DitherPattern::Ordered, "Ordered dots" }
                                NativeSelectOption { value: "halftone", selected: current_pattern == DitherPattern::Halftone, "Halftone" }
                                NativeSelectOption { value: "diffusion", selected: current_pattern == DitherPattern::Diffusion, "Error diffusion" }
                                NativeSelectOption { value: "stipple", selected: current_pattern == DitherPattern::Stipple, "Stipple" }
                            }
                        }
                    },
                    PrintKind::Ink => rsx! {
                        div { style: control_style,
                            Label { r#for: "{id}-treatment", "Linework" }
                            NativeSelect {
                                id: "{id}-treatment",
                                value: current_treatment.as_str(),
                                onchange: move |event: FormEvent| {
                                    if let Some(next) = InkTreatment::parse(&event.value()) {
                                        treatment_state.set(next);
                                    }
                                },
                                NativeSelectOption { value: "hatch", selected: current_treatment == InkTreatment::Hatch, "Hatch" }
                                NativeSelectOption { value: "crosshatch", selected: current_treatment == InkTreatment::Crosshatch, "Crosshatch" }
                                NativeSelectOption { value: "contour", selected: current_treatment == InkTreatment::Contour, "Contour" }
                            }
                        }
                    },
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if paused() {
                        "Resume sculpture"
                    } else {
                        "Pause sculpture"
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:24px;align-items:center;min-width:0;max-width:100%",
                match kind {
                    PrintKind::Glyph => rsx! {
                        StudioRange {
                            label: "Character size",
                            value: cell_size(),
                            min: 7.0,
                            max: 20.0,
                            step: 1.0,
                            unit: "px",
                            width: "120px",
                            output_min_width: "4ch",
                            on_change: move |next| cell_size.set(next),
                        }
                        div { style: "display:flex;align-items:center;gap:10px",
                            Switch {
                                id: "{id}-edges",
                                checked: Some(edge_matching()),
                                disabled: current_glyph_set != GlyphSet::Density,
                                on_checked_change: move |next| edge_matching.set(next),
                            }
                            Label { r#for: "{id}-edges", "Contour marks" }
                        }
                    },
                    PrintKind::Dither => rsx! {
                        StudioRange {
                            label: "Grain size",
                            value: grain_size(),
                            min: 1.5,
                            max: 9.0,
                            step: 0.5,
                            unit: "px",
                            width: "120px",
                            output_min_width: "4ch",
                            on_change: move |next| grain_size.set(next),
                        }
                    },
                    PrintKind::Ink => rsx! {
                        StudioRange {
                            label: "Line spacing",
                            value: mark_size(),
                            min: 4.0,
                            max: 16.0,
                            step: 1.0,
                            unit: "px",
                            width: "120px",
                            output_min_width: "4ch",
                            on_change: move |next| mark_size.set(next),
                        }
                        StudioRange {
                            label: "Line angle",
                            value: angle(),
                            min: -90.0,
                            max: 90.0,
                            step: 5.0,
                            unit: "°",
                            disabled: current_treatment == InkTreatment::Contour,
                            width: "120px",
                            output_min_width: "4ch",
                            on_change: move |next| angle.set(next),
                        }
                        div { style: "display:flex;gap:10px;align-items:center",
                            Switch {
                                id: "{id}-relief",
                                checked: Some(relief() > 0.0),
                                disabled: current_treatment == InkTreatment::Contour,
                                on_checked_change: move |checked| relief.set(if checked { 0.55 } else { 0.0 }),
                            }
                            Label { r#for: "{id}-relief", "Follow the surface" }
                        }
                    },
                }
                div { style: "display:flex;align-items:center;gap:10px",
                    Switch {
                        id: "{id}-tracking",
                        checked: Some(tracking()),
                        on_checked_change: move |next| tracking.set(next),
                    }
                    Label { r#for: "{id}-tracking", "Follow pointer" }
                }
            }
            SculptureFileImport { help: PRINT_IMPORT_HELP, geometry }
        }
    }
}

/// Interactive studio for [`GlassSculpture`], [`FlowSculpture`], and [`ParticleSculpture`].
#[component]
pub(super) fn MaterialSculptureStudio(
    form: GlyphForm,
    tone: GlyphTone,
    config: MaterialStudioConfig,
) -> Element {
    let id = use_hook(|| next_id("material-studio"));
    let kind = config.kind();

    let mut form_state = use_signal(|| form);
    let mut tone_state = use_signal(|| tone);
    let mut paused = use_signal(|| false);
    let mut tracking = use_signal(|| kind != MaterialKind::Glass);
    let mut pulse = use_signal(|| 0.0_f64);
    let mut renderer = use_signal(|| SculptureRendererState::Pending);
    let mut active = use_signal(|| false);
    let moving_observer = use_hook(|| CopyValue::new(None::<MovingObserver>));

    let mut studio_state = use_signal(|| match config {
        MaterialStudioConfig::Glass { studio } => studio,
        _ => SculptureStudio::Ribbons,
    });
    let mut refraction = use_signal(|| 1.45_f64);
    let mut frost = use_signal(|| 0.08_f64);
    let mut thickness = use_signal(|| 1.2_f64);
    let mut dispersion = use_signal(|| 0.55_f64);

    let mut distortion_state = use_signal(|| match config {
        MaterialStudioConfig::Flow { distortion } => distortion,
        _ => 1.0_f64,
    });
    let mut chromatic = use_signal(|| 0.5_f64);
    let mut spread = use_signal(|| 0.14_f64);
    let mut settle = use_signal(|| 1.0_f64);
    let mut swirl = use_signal(|| 0.35_f64);

    let mut count_state = use_signal(|| match config {
        MaterialStudioConfig::Particle { count } => count,
        _ => 3600.0_f64,
    });
    let mut point_size = use_signal(|| 2.3_f64);
    let mut strength = use_signal(|| 1.0_f64);
    let mut radius = use_signal(|| 0.4_f64);
    let mut spring = use_signal(|| 1.0_f64);
    let mut damping = use_signal(|| 1.0_f64);

    let geometry = use_signal(|| None::<SculptureGeometryInput>);

    use_effect(use_reactive(&form, move |next| {
        if *form_state.peek() != next {
            form_state.set(next);
        }
    }));
    use_effect(use_reactive(&tone, move |next| {
        if *tone_state.peek() != next {
            tone_state.set(next);
        }
    }));
    use_effect(use_reactive(&config, move |next| match next {
        MaterialStudioConfig::Glass { studio } => {
            if *studio_state.peek() != studio {
                studio_state.set(studio);
            }
        }
        MaterialStudioConfig::Flow { distortion } => {
            if (*distortion_state.peek() - distortion).abs() > f64::EPSILON {
                distortion_state.set(distortion);
            }
        }
        MaterialStudioConfig::Particle { count } => {
            if (*count_state.peek() - count).abs() > f64::EPSILON {
                count_state.set(count);
            }
        }
    }));

    let on_moving = use_callback(move |next: bool| {
        if *active.peek() != next {
            active.set(next);
        }
    });
    let on_renderer_change = use_callback(move |next: SculptureRendererState| {
        if *renderer.peek() != next {
            renderer.set(next);
        }
    });
    let observe_moving = use_callback(move |event: MountedEvent| {
        let mut slot = moving_observer;
        #[cfg(target_arch = "wasm32")]
        {
            let observer = event
                .data()
                .downcast::<web_sys::Element>()
                .cloned()
                .map(|el| {
                    el.query_selector("[data-moving]")
                        .ok()
                        .flatten()
                        .or_else(|| el.first_element_child())
                        .unwrap_or(el)
                })
                .and_then(|el| MovingObserver::attach(el, on_moving));
            slot.set(observer);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = event;
            let _ = on_moving;
            slot.set(None);
        }
    });

    let (title, description) = match kind {
        MaterialKind::Glass => (
            "Light, held in a shape.",
            "A translucent sculpture bends an original studio pattern. Turn it, soften it, change the light.",
        ),
        MaterialKind::Flow => (
            "A little current. A living surface.",
            "Sweep across the sculpture to stir a flowing lens. The current stretches color, then quietly settles.",
        ),
        MaterialKind::Particle => (
            "Every point remembers home.",
            "Move through the points and let them wander. Their tiny springs gently rebuild the original surface.",
        ),
    };

    let current_form = form_state();
    let current_tone = tone_state();
    let current_studio = studio_state();
    let current_renderer = renderer();
    let is_active = active();
    let is_paused = paused();
    let has_geometry = geometry().is_some();
    let control_style = "display:grid;gap:8px;min-width:0";

    rsx! {
        div { style: "display:grid;gap:24px;width:100%;min-width:0;max-width:100%;box-sizing:border-box",
            Card { style: "display:grid;gap:16px;width:100%;min-width:0;max-width:100%;box-sizing:border-box;padding:clamp(18px,4vw,30px);background:var(--card)",
                div { style: "display:grid;gap:9px;max-width:550px;min-width:0",
                    SectionTitle {
                        r#as: Some(AsChild::new(|slot: Slot| rsx! {
                            h3 { ..slot.attributes, {slot.children} }
                        })),
                        style: "margin:0",
                        "{title}"
                    }
                    BodySecondary { style: "margin:0", "{description}" }
                }
                SculptureOrbit {
                    label: "Material sculpture",
                    render: move |view: SculptureOrbitState| rsx! {
                        div {
                            onmounted: observe_moving,
                            match kind {
                                MaterialKind::Glass => rsx! {
                                    GlassSculpture {
                                        form: form_state(),
                                        tone: tone_state(),
                                        geometry: geometry(),
                                        turn: view.turn,
                                        pitch: view.pitch,
                                        zoom: view.zoom,
                                        paused: paused() || view.interacting,
                                        pointer_tracking: tracking(),
                                        on_renderer_change,
                                        studio: studio_state(),
                                        refraction: refraction(),
                                        frost: frost(),
                                        thickness: thickness(),
                                        dispersion: dispersion(),
                                    }
                                },
                                MaterialKind::Flow => rsx! {
                                    FlowSculpture {
                                        form: form_state(),
                                        tone: tone_state(),
                                        geometry: geometry(),
                                        turn: view.turn,
                                        pitch: view.pitch,
                                        zoom: view.zoom,
                                        paused: paused() || view.interacting,
                                        pointer_tracking: tracking(),
                                        on_renderer_change,
                                        distortion: distortion_state(),
                                        chromatic: chromatic(),
                                        spread: spread(),
                                        settle: settle(),
                                        swirl: swirl(),
                                        pulse: pulse(),
                                    }
                                },
                                MaterialKind::Particle => rsx! {
                                    ParticleSculpture {
                                        form: form_state(),
                                        tone: tone_state(),
                                        geometry: geometry(),
                                        turn: view.turn,
                                        pitch: view.pitch,
                                        zoom: view.zoom,
                                        paused: paused() || view.interacting,
                                        pointer_tracking: tracking(),
                                        on_renderer_change,
                                        count: count_state(),
                                        size: point_size(),
                                        strength: strength(),
                                        radius: radius(),
                                        spring: spring(),
                                        damping: damping(),
                                        swirl: swirl(),
                                        pulse: pulse(),
                                    }
                                },
                            }
                        }
                    },
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:20px;align-items:end;min-width:0;max-width:100%",
                div { style: control_style,
                    Label { r#for: "{id}-form", "Form" }
                    NativeSelect {
                        id: "{id}-form",
                        value: current_form.as_str(),
                        disabled: has_geometry,
                        onchange: move |event: FormEvent| {
                            if let Some(next) = GlyphForm::parse(&event.value()) {
                                form_state.set(next);
                            }
                        },
                        NativeSelectOption { value: "bloom", selected: current_form == GlyphForm::Bloom, "Bloom" }
                        NativeSelectOption { value: "seed", selected: current_form == GlyphForm::Seed, "Seed" }
                        NativeSelectOption { value: "pebble", selected: current_form == GlyphForm::Pebble, "Pebble" }
                    }
                }
                div { style: control_style,
                    Label { r#for: "{id}-tone", "Color" }
                    NativeSelect {
                        id: "{id}-tone",
                        value: current_tone.as_str(),
                        onchange: move |event: FormEvent| {
                            if let Some(next) = GlyphTone::parse(&event.value()) {
                                tone_state.set(next);
                            }
                        },
                        NativeSelectOption { value: "sky", selected: current_tone == GlyphTone::Sky, "Sky" }
                        NativeSelectOption { value: "rose", selected: current_tone == GlyphTone::Rose, "Rose" }
                        NativeSelectOption { value: "moss", selected: current_tone == GlyphTone::Moss, "Moss" }
                        NativeSelectOption { value: "ink", selected: current_tone == GlyphTone::Ink, "Ink" }
                    }
                }
                if kind == MaterialKind::Glass {
                    div { style: control_style,
                        Label { r#for: "{id}-studio", "Studio backdrop" }
                        NativeSelect {
                            id: "{id}-studio",
                            value: current_studio.as_str(),
                            onchange: move |event: FormEvent| {
                                if let Some(next) = SculptureStudio::parse(&event.value()) {
                                    studio_state.set(next);
                                }
                            },
                            NativeSelectOption { value: "ribbons", selected: current_studio == SculptureStudio::Ribbons, "Ribbons" }
                            NativeSelectOption { value: "petals", selected: current_studio == SculptureStudio::Petals, "Petals" }
                            NativeSelectOption { value: "tiles", selected: current_studio == SculptureStudio::Tiles, "Tiles" }
                        }
                    }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if is_paused { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if is_paused {
                        "Resume material"
                    } else {
                        "Pause material"
                    }
                }
                if kind != MaterialKind::Glass {
                    Button {
                        size: ButtonSize::Sm,
                        disabled: !is_active || is_paused || current_renderer != SculptureRendererState::Webgl,
                        onclick: move |_| {
                            let next = *pulse.peek() + 1.0;
                            pulse.set(next);
                        },
                        Icon { icon: if kind == MaterialKind::Flow { icons::REFRESH } else { icons::SPARKLES } }
                        if kind == MaterialKind::Flow {
                            "Stir the surface"
                        } else {
                            "Scatter and return"
                        }
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:24px 32px;min-width:0;max-width:100%",
                match kind {
                    MaterialKind::Glass => rsx! {
                        StudioRange {
                            label: "Refraction",
                            value: refraction(),
                            min: 1.0,
                            max: 2.2,
                            on_change: move |next| refraction.set(next),
                        }
                        StudioRange {
                            label: "Frost",
                            value: frost(),
                            min: 0.0,
                            max: 0.8,
                            on_change: move |next| frost.set(next),
                        }
                        StudioRange {
                            label: "Thickness",
                            value: thickness(),
                            min: 0.1,
                            max: 3.0,
                            on_change: move |next| thickness.set(next),
                        }
                        StudioRange {
                            label: "Dispersion",
                            value: dispersion(),
                            min: 0.0,
                            max: 2.0,
                            on_change: move |next| dispersion.set(next),
                        }
                    },
                    MaterialKind::Flow => rsx! {
                        StudioRange {
                            label: "Distortion",
                            value: distortion_state(),
                            min: 0.0,
                            max: 2.0,
                            on_change: move |next| distortion_state.set(next),
                        }
                        StudioRange {
                            label: "Color split",
                            value: chromatic(),
                            min: 0.0,
                            max: 1.0,
                            on_change: move |next| chromatic.set(next),
                        }
                        StudioRange {
                            label: "Stir radius",
                            value: spread(),
                            min: 0.035,
                            max: 0.3,
                            step: 0.015,
                            on_change: move |next| spread.set(next),
                        }
                        StudioRange {
                            label: "Settle speed",
                            value: settle(),
                            min: 0.25,
                            max: 3.0,
                            on_change: move |next| settle.set(next),
                        }
                        StudioRange {
                            label: "Swirl",
                            value: swirl(),
                            min: 0.0,
                            max: 1.0,
                            on_change: move |next| swirl.set(next),
                        }
                    },
                    MaterialKind::Particle => rsx! {
                        StudioRange {
                            label: "Point count",
                            value: count_state(),
                            min: 300.0,
                            max: 8000.0,
                            step: 100.0,
                            on_change: move |next| count_state.set(next),
                        }
                        StudioRange {
                            label: "Point size",
                            value: point_size(),
                            min: 1.0,
                            max: 6.0,
                            step: 0.1,
                            on_change: move |next| point_size.set(next),
                        }
                        StudioRange {
                            label: "Push strength",
                            value: strength(),
                            min: 0.0,
                            max: 2.0,
                            on_change: move |next| strength.set(next),
                        }
                        StudioRange {
                            label: "Push radius",
                            value: radius(),
                            min: 0.1,
                            max: 0.8,
                            on_change: move |next| radius.set(next),
                        }
                        StudioRange {
                            label: "Spring",
                            value: spring(),
                            min: 0.25,
                            max: 3.0,
                            on_change: move |next| spring.set(next),
                        }
                        StudioRange {
                            label: "Damping",
                            value: damping(),
                            min: 0.25,
                            max: 2.0,
                            on_change: move |next| damping.set(next),
                        }
                        StudioRange {
                            label: "Swirl",
                            value: swirl(),
                            min: 0.0,
                            max: 1.0,
                            on_change: move |next| swirl.set(next),
                        }
                    },
                }
            }
            div { style: "display:flex;align-items:center;flex-wrap:wrap;gap:12px;min-width:0;max-width:100%",
                Switch {
                    id: "{id}-pointer",
                    checked: Some(tracking()),
                    on_checked_change: move |next| tracking.set(next),
                }
                Label { r#for: "{id}-pointer",
                    if kind == MaterialKind::Glass {
                        "Follow pointer"
                    } else {
                        "Respond to pointer"
                    }
                }
                if !is_active && current_renderer == SculptureRendererState::Webgl {
                    Meta { "Motion is resting. View and material settings remain available." }
                }
            }
            SculptureFileImport { help: MATERIAL_IMPORT_HELP, geometry }
        }
    }
}
