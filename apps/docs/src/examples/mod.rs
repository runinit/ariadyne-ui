//! Registry of live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! with synchronous metadata and independently loaded examples.

mod batch_a;
mod batch_b;
mod batch_c;
mod batch_d;
mod phase3_overlays;
mod phase4_content_a;
mod phase4_content_b;
mod phase5_charts_tools;
mod phase6_effects;
mod phase7_webgl;

use crate::preview::PreviewConfig;
use dioxus::prelude::*;
use std::rc::Rc;

/// Extra dropdown axis rendered in the preview workbench strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExtraControl {
    /// Target field on [`PreviewConfig`] (`"tone"`, `"appearance"`, or `"secondary"`).
    pub(crate) key: &'static str,
    /// Human-readable control label.
    pub(crate) label: &'static str,
    /// Available option values (first is the default).
    pub(crate) options: &'static [&'static str],
}

/// Static documentation metadata for one live component page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ComponentGuide {
    /// Upstream slug, matching `docs/inventory.json`.
    pub(crate) name: &'static str,
    /// One-sentence component summary.
    pub(crate) description: &'static str,
    /// Available variants for the workbench dropdown and comparison gallery.
    pub(crate) variants: &'static [&'static str],
    /// Available sizes for the workbench dropdown.
    pub(crate) sizes: &'static [&'static str],
    /// Whether the preview exposes a corner-radius selector.
    pub(crate) configurable_radius: bool,
    /// Additional workbench dropdown axes (tone, appearance, secondary).
    pub(crate) extra_controls: &'static [ExtraControl],
    /// Rust/Dioxus usage notes adapted from upstream `component-guides.json`.
    pub(crate) usage: &'static [&'static str],
    /// Accessibility notes adapted for Rust/Dioxus.
    pub(crate) accessibility: &'static [&'static str],
    /// Related component slugs (may include upcoming phases).
    pub(crate) related: &'static [&'static str],
    /// Rust/Dioxus exported symbols from `crates/ariadyne-ui/src/ui/<module>.rs`.
    pub(crate) rust_exports: &'static [&'static str],
    /// Signature shape name shown as intro artwork on the docs page.
    pub(crate) artwork_shape: &'static str,
}

/// Looks up guide metadata for any registered guide.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    batch_a::guide(name)
        .or_else(|| batch_b::guide(name))
        .or_else(|| batch_c::guide(name))
        .or_else(|| batch_d::guide(name))
        .or_else(|| phase3_overlays::guide(name))
        .or_else(|| phase4_content_a::guide(name))
        .or_else(|| phase4_content_b::guide(name))
        .or_else(|| phase5_charts_tools::guide(name))
        .or_else(|| phase6_effects::guide(name))
        .or_else(|| phase7_webgl::guide(name))
}

/// Renders the interactive live example for `name` using `config`.
pub(crate) fn render_example(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    if batch_a::guide(name).is_some() {
        batch_a::render(name, config, compact)
    } else if batch_b::guide(name).is_some() {
        batch_b::render(name, config, compact)
    } else if batch_c::guide(name).is_some() {
        batch_c::render(name, config, compact)
    } else if batch_d::guide(name).is_some() {
        batch_d::render(name, config, compact)
    } else if let Some(chunk) = chunk_for(name) {
        let args = LazyRenderArgs {
            name: name.to_owned(),
            config: config.clone(),
            compact,
        };
        rsx! { LazyExampleHost { key: "{name}", chunk, args } }
    } else {
        rsx! { p { "No live example registered for {name}." } }
    }
}

/// Returns copyable Rust/RSX source code reflecting the active `config`.
pub(crate) fn example_code(name: &str, config: &PreviewConfig) -> String {
    if batch_a::guide(name).is_some() {
        batch_a::code(name, config)
    } else if batch_b::guide(name).is_some() {
        batch_b::code(name, config)
    } else if batch_c::guide(name).is_some() {
        batch_c::code(name, config)
    } else if batch_d::guide(name).is_some() {
        batch_d::code(name, config)
    } else {
        match chunk_for(name) {
            Some(ExampleChunk::Overlays) => phase3_overlays::code(name, config),
            Some(ExampleChunk::ContentA) => phase4_content_a::code(name, config),
            Some(ExampleChunk::ContentB) => phase4_content_b::code(name, config),
            Some(ExampleChunk::ChartsTools) => phase5_charts_tools::code(name, config),
            Some(ExampleChunk::Effects) => phase6_effects::code(name, config),
            Some(ExampleChunk::WebGl) => phase7_webgl::code(name, config),
            None => String::new(),
        }
    }
}

use ariadyne_ui::ui::{Shape, ShapeName, Spinner};
use wasm_split::LazyLoader;
use wasm_splitter as wasm_split;

#[derive(Clone, PartialEq)]
pub(crate) struct LazyRenderArgs {
    pub(crate) name: String,
    pub(crate) config: PreviewConfig,
    pub(crate) compact: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExampleChunk {
    Overlays,
    ContentA,
    ContentB,
    ChartsTools,
    Effects,
    WebGl,
}

pub(crate) fn chunk_for(name: &str) -> Option<ExampleChunk> {
    use ExampleChunk::*;
    Some(match crate::inventory::find_entry(name)?.phase {
        3 => Overlays,
        4 if name == "separator" => return None,
        4 if name <= "invite-card" => ContentA,
        4 => ContentB,
        5 => ChartsTools,
        6 => Effects,
        7 => WebGl,
        _ => return None,
    })
}

// Native preloaded calls cross a C ABI boundary. Pass one pointer, since a
// by-value Rust struct and a C aggregate have different calling conventions.
macro_rules! example_loader {
    ($loader:ident, $module:ident, $chunk:literal, $entry:ident) => {
        fn $entry(args: Rc<SplitRequest>) -> Element {
            let SplitRequest::Example(args) = args.as_ref() else {
                return rsx! {};
            };
            $module::render(&args.name, &args.config, args.compact)
        }
        static $loader: LazyLoader<Rc<SplitRequest>, Element> =
    wasm_splitter::lazy_loader!(extern $chunk fn $entry(args: Rc<SplitRequest>) -> Element);
    };
}

example_loader!(
    OVERLAYS,
    phase3_overlays,
    "phase3_overlays",
    render_overlays_split
);
example_loader!(
    CONTENT_A,
    phase4_content_a,
    "phase4_content_a",
    render_content_a_split
);
example_loader!(
    CONTENT_B,
    phase4_content_b,
    "phase4_content_b",
    render_content_b_split
);
example_loader!(
    CHARTS,
    phase5_charts_tools,
    "phase5_charts_tools",
    render_charts_split
);
example_loader!(
    EFFECTS,
    phase6_effects,
    "phase6_effects",
    render_effects_split
);
// dx 0.7 emits one module per loader even for identical extern names.
// Share this entry to keep the shaders and scene in one physical module.
enum SplitRequest {
    Example(LazyRenderArgs),
    Atmosphere,
    Playground,
    Pigment,
}

fn render_webgl_split(request: Rc<SplitRequest>) -> Element {
    match request.as_ref() {
        SplitRequest::Example(args) => phase7_webgl::render(&args.name, &args.config, args.compact),
        SplitRequest::Atmosphere => phase7_webgl::render_atmosphere(),
        SplitRequest::Playground => phase7_webgl::render_shape_playground(),
        SplitRequest::Pigment => phase7_webgl::render_pigment_bg(),
    }
}

static WEBGL: LazyLoader<Rc<SplitRequest>, Element> = wasm_splitter::lazy_loader!(extern "phase7_webgl" fn render_webgl_split(request: Rc<SplitRequest>) -> Element);

#[component]
fn LazyExampleHost(chunk: ExampleChunk, args: LazyRenderArgs) -> Element {
    use ExampleChunk::*;
    let loader = match chunk {
        Overlays => &OVERLAYS,
        ContentA => &CONTENT_A,
        ContentB => &CONTENT_B,
        ChartsTools => &CHARTS,
        Effects => &EFFECTS,
        WebGl => &WEBGL,
    };
    use_split(
        loader,
        Rc::new(SplitRequest::Example(args)),
        rsx! { Spinner {} },
        rsx! { p {role:"status", "Example unavailable. Reload to try again."} },
    )
}

// Keep loading local so the router can resolve a cold deep link immediately.
fn use_split<A: 'static>(
    loader: &'static LazyLoader<A, Element>,
    args: A,
    loading: Element,
    fallback: Element,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let ready = use_resource(move || loader.load());
        match ready() {
            None => return loading,
            Some(false) => return fallback,
            Some(true) => {}
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        // The preloaded native future completes on first poll. call() only reads its cache.
        let _ = loading;
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let _ = std::pin::pin!(loader.load()).poll(&mut cx);
    }
    loader.call(args).unwrap_or(fallback)
}

#[component]
pub(crate) fn DocsAtmosphere() -> Element {
    use_split(&WEBGL, Rc::new(SplitRequest::Atmosphere), rsx! {}, rsx! {})
}

#[component]
pub(crate) fn PigmentBackground() -> Element {
    use_split(&WEBGL, Rc::new(SplitRequest::Pigment), rsx! {}, rsx! {})
}

#[component]
pub(crate) fn ShapePlayground() -> Element {
    let still =
        rsx! { Shape { name: ShapeName::Daisy12, class:"docs-shape-still", aria_hidden:"true" } };
    use_split(
        &WEBGL,
        Rc::new(SplitRequest::Playground),
        still.clone(),
        still,
    )
}
