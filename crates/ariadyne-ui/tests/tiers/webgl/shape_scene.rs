//! Pending scene markup, preview selection and caller overrides.

use crate::common;

use ariadyne_ui::ui::{
    SceneShape, SculptureMaterial, ShapeScene, ShapeSceneDensity, ShapeScenePalette, SignatureShape,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn balanced_preview_precedes_browser_initialization() {
    let html = render(|| rsx! { ShapeScene {} });
    assert_has(
        &html,
        &[
            "class=\"v-shape-scene\"",
            "data-slot=\"shape-scene\"",
            "data-renderer=\"pending\"",
            "data-material=\"mixed\"",
            "data-palette=\"cojeev\"",
            "role=\"img\"",
            "aria-label=\"A tactile composition of softly sculpted Cojeev shapes\"",
            "data-slot=\"shape-scene-fallback\"",
            "data-slot=\"shape-scene-surface\"",
            "aria-hidden=\"true\"",
            "var(--v-pink)",
            "var(--v-olive)",
            "var(--v-blue)",
            "var(--v-yellow)",
            "v-shape -clover-soft",
            "v-shape -pebble-soft",
            "v-shape -cushion",
            "v-shape -ribbon-soft",
        ],
    );
    assert_eq!(html.matches("data-slot=\"shape\"").count(), 4);
    assert_lacks(
        &html,
        &[
            "<canvas",
            "aria-description",
            "role=\"status\"",
            "shape-scene-status",
        ],
    );
}

#[test]
fn custom_list_repeats_and_empty_list_restores_defaults() {
    let sparse = render(|| {
        rsx! {
            ShapeScene {
                shapes: &[SceneShape::Star4, SceneShape::Blob4][..],
                density: ShapeSceneDensity::Sparse, palette: ShapeScenePalette::Warm,
                material: SculptureMaterial::Glazed,
            }
        }
    });
    assert_eq!(sparse.matches("data-slot=\"shape\"").count(), 3);
    assert_eq!(sparse.matches("v-shape -star-4").count(), 2);
    assert_has(
        &sparse,
        &[
            "v-shape -blob-4",
            "data-palette=\"warm\"",
            "data-material=\"glazed\"",
            "#F5B8DB",
            "#F5D867",
            "#E1CDB2",
        ],
    );
    let full = render(|| {
        rsx! {
            ShapeScene {
                shapes: Vec::<SceneShape>::new(),
                density: ShapeSceneDensity::Full, palette: ShapeScenePalette::Cool,
                material: SculptureMaterial::Grain,
            }
        }
    });
    assert_eq!(full.matches("data-slot=\"shape\"").count(), 6);
    assert_has(
        &full,
        &[
            "v-shape -petal-7",
            "v-shape -heart",
            "data-palette=\"cool\"",
            "data-material=\"grain\"",
            "#B6CAEB",
            "#D5DFEC",
        ],
    );
}

#[test]
fn caller_attributes_and_children_survive_still_mode() {
    let html = render(|| {
        rsx! {
            ShapeScene {
                class: "custom", role: "presentation", aria_label: "Decorative",
                animate: false, interactive: false, material: SculptureMaterial::Clay,
                "Overlay"
            }
            ShapeScene { material: SculptureMaterial::Ripple }
        }
    });
    assert_has(
        &html,
        &[
            "v-shape-scene custom",
            "role=\"presentation\"",
            "aria-label=\"Decorative\"",
            "Overlay",
            "data-material=\"clay\"",
            "data-material=\"ripple\"",
        ],
    );
    assert_eq!(html.matches("role=\"img\"").count(), 1);
}

#[test]
fn accepts_signature_shapes_but_excludes_other_masks() {
    for shape in SignatureShape::ALL {
        assert_eq!(
            SceneShape::parse(shape.name()).map(SceneShape::as_str),
            Some(shape.name())
        );
    }
    assert_eq!(SceneShape::parse("circle"), None);
}
