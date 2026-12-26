//! Tactile compositions with a static preview. Use onmounted for the root ref.

use super::{SculptureRendererState as State, Shape, ShapeName};
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod gpu;

macro_rules! silhouettes {
    ($($shape:ident),*) => {
        /// Silhouettes supported by the scene extruder.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[allow(missing_docs, reason = "variant names describe the silhouettes")]
        pub enum SceneShape { $($shape),* }

        impl SceneShape {
            /// Name in the shared path catalogue.
            pub const fn as_str(self) -> &'static str {
                self.to_shape_name().name()
            }

            /// Recognize a supported silhouette.
            pub fn parse(value: &str) -> Option<Self> {
                [$(Self::$shape),*].into_iter().find(|s| s.as_str() == value)
            }

            /// Matching static preview shape.
            pub const fn to_shape_name(self) -> ShapeName {
                match self { $(Self::$shape => ShapeName::$shape),* }
            }
        }
    };
}

silhouettes!(
    Star4,
    Blob4,
    Heart,
    Crescent,
    Daisy12,
    Petal7,
    Aster9,
    Sunburst24,
    CloverSoft,
    Cloud3,
    PebbleSoft,
    PebbleTall,
    RibbonSoft,
    ScallopedSquare,
    Cushion,
    SeedWing
);

/// Colours for both the static and live compositions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeScenePalette {
    /// Follow the appearance provider.
    #[default]
    Cojeev,
    /// Pink, yellow, beige and olive.
    Warm,
    /// Blue, olive, pink and mist.
    Cool,
}

impl ShapeScenePalette {
    /// Palette attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cojeev => "cojeev",
            Self::Warm => "warm",
            Self::Cool => "cool",
        }
    }

    fn colors(self) -> [&'static str; 4] {
        match self {
            Self::Cojeev => ["#F5B8DB", "#9AAB63", "#B6CAEB", "#F5D867"],
            Self::Warm => ["#F5B8DB", "#F5D867", "#E1CDB2", "#9AAB63"],
            Self::Cool => ["#B6CAEB", "#9AAB63", "#F5B8DB", "#D5DFEC"],
        }
    }

    fn preview(self, index: usize) -> String {
        if self == Self::Cojeev {
            format!("var({})", TONES[index % 4])
        } else {
            self.colors()[index % 4].into()
        }
    }
}

const TONES: [&str; 4] = ["--v-pink", "--v-olive", "--v-blue", "--v-yellow"];

/// Number of pieces to display.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeSceneDensity {
    /// Three pieces.
    Sparse,
    /// Four pieces.
    #[default]
    Balanced,
    /// Six pieces.
    Full,
}

/// Procedural surface finish.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SculptureMaterial {
    /// Matte with fine noise.
    Clay,
    /// Glossy with a soft wash.
    Glazed,
    /// Rough and speckled.
    Grain,
    /// Flowing contour bands.
    Ripple,
    /// Cycle through grain, glazed, ripple and clay.
    #[default]
    Mixed,
}

impl SculptureMaterial {
    /// Material attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Clay => "clay",
            Self::Glazed => "glazed",
            Self::Grain => "grain",
            Self::Ripple => "ripple",
            Self::Mixed => "mixed",
        }
    }
}

const DEFAULTS: [SceneShape; 6] = [
    SceneShape::CloverSoft,
    SceneShape::PebbleSoft,
    SceneShape::Cushion,
    SceneShape::RibbonSoft,
    SceneShape::Petal7,
    SceneShape::Heart,
];

const MESSAGE: &str = "3D is unavailable. Showing the static composition.";

/// A lazily rendered sculpture with an accessible static fallback.
#[component]
pub fn ShapeScene(
    /// Colour scheme.
    #[props(default)]
    palette: ShapeScenePalette,
    /// Silhouettes in placement order. Short lists repeat and empty lists use the defaults.
    #[props(default, into)]
    shapes: Vec<SceneShape>,
    /// Number of pieces.
    #[props(default)]
    density: ShapeSceneDensity,
    /// Tilt in response to a hover pointer.
    #[props(default = true)]
    interactive: bool,
    /// Float the pieces and animate the ripple finish.
    #[props(default = true)]
    animate: bool,
    /// Object-space surface finish.
    #[props(default)]
    material: SculptureMaterial,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let count = match density {
        ShapeSceneDensity::Sparse => 3,
        ShapeSceneDensity::Balanced => 4,
        ShapeSceneDensity::Full => 6,
    };
    let names = if shapes.is_empty() {
        &DEFAULTS[..]
    } else {
        &shapes[..]
    };
    let pieces: Vec<_> = names.iter().copied().cycle().take(count).collect();
    #[cfg(target_arch = "wasm32")]
    let (mount, state) = browser::use_scene(&pieces, palette, material, animate, interactive);
    #[cfg(not(target_arch = "wasm32"))]
    let (mount, state) = {
        let _ = (animate, interactive);
        (use_callback(|_: MountedEvent| {}), State::Pending)
    };
    let fallback = state == State::Fallback;
    let base = attributes!(div {
        class: "v-shape-scene",
        "data-slot": "shape-scene",
        "data-renderer": state.as_str(),
        "data-palette": palette.as_str(),
        "data-material": material.as_str(),
        role: "img",
        aria_label: "A tactile composition of softly sculpted Cojeev shapes",
        "aria-description": fallback.then_some(MESSAGE),
        onmounted: mount,
    });
    let attributes = merge(vec![base, attributes]);
    rsx! {
        div { ..attributes,
            div { "data-slot": "shape-scene-fallback", aria_hidden: "true",
                for (index, piece) in pieces.iter().enumerate() {
                    span { style: format!("--scene-color: {}", palette.preview(index)),
                        Shape { name: piece.to_shape_name() }
                    }
                }
            }
            div { "data-slot": "shape-scene-surface", aria_hidden: "true" }
            if fallback {
                span { "data-slot": "shape-scene-status", role: "status", {MESSAGE} }
            }
            {children}
        }
    }
}
