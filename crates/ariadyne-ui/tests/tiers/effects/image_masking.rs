//! SSR markup tests for [`ImageMasking`].

use std::collections::HashSet;

use ariadyne_ui::ui::{ImageMasking, ImageMaskingFit, ImageMaskingMethod, SignatureShape};
use dioxus::prelude::*;
use dioxus_ssr::render_element;

fn render(element: Element) -> String {
    render_element(element)
}

#[test]
fn image_masking_renders_mask_method_with_encoded_svg_data_url() {
    let html = render(rsx! {
        ImageMasking {
            src: "/study.svg",
            alt: "An ink landscape",
            caption: rsx! { "A small study" },
        }
    });

    assert!(html.contains(r#"class="v-image-masking""#));
    assert!(html.contains(r#"data-slot="image-masking""#));
    assert!(html.contains(r#"data-method="mask""#));
    assert!(html.contains("data-motion="));
    assert!(html.contains("mask-image:"));
    assert!(html.contains("-webkit-mask-image:"));
    assert!(html.contains("data:image/svg+xml,"));
    assert!(!html.contains("<clipPath"));
    assert!(html.contains(r#"src="/study.svg""#));
    assert!(html.contains(r#"alt="An ink landscape""#));
    assert!(html.contains("<figcaption>A small study</figcaption>"));
    assert!(html.contains("object-fit:cover"));
    assert!(html.contains("object-position:center"));
}

#[test]
fn image_masking_renders_clip_method_with_unique_clip_path_ids() {
    let html = render(rsx! {
        div {
            ImageMasking {
                src: "/study.svg",
                alt: "First landscape",
                method: ImageMaskingMethod::Clip,
                shape: SignatureShape::Daisy12,
            }
            ImageMasking {
                src: "/study.svg",
                alt: "Second landscape",
                method: ImageMaskingMethod::Clip,
                shape: SignatureShape::PebbleSoft,
            }
        }
    });

    assert!(html.contains(r#"data-method="clip""#));
    assert!(html.contains(r#"aria-hidden="true""#));
    assert!(html.contains(r#"clipPathUnits="objectBoundingBox""#));
    assert!(html.contains(r#"transform="scale(.01)""#));
    assert!(html.contains("clip-path:url(#image-mask-"));

    let mut ids = Vec::new();
    let mut rest = html.as_str();
    while let Some(idx) = rest.find(r#"<clipPath id=""#) {
        let after = &rest[idx + r#"<clipPath id=""#.len()..];
        let end = after.find('"').expect("closing quote on clipPath id");
        ids.push(&after[..end]);
        rest = &after[end + 1..];
    }
    assert_eq!(ids.len(), 2);
    let unique: HashSet<_> = ids.iter().copied().collect();
    assert_eq!(unique.len(), 2);
    for id in ids {
        assert!(id.starts_with("image-mask-"));
        assert!(html.contains(&format!("clip-path:url(#{id})")));
    }
}

#[test]
fn image_masking_applies_fit_image_position_and_optional_caption() {
    let html = render(rsx! {
        ImageMasking {
            src: "/study.svg",
            alt: "Centered study",
            fit: ImageMaskingFit::Contain,
            image_position: "top left",
        }
    });

    assert!(html.contains("object-fit:contain"));
    assert!(html.contains("object-position:top left"));
    assert!(!html.contains("<figcaption"));
}

#[test]
fn image_masking_merges_caller_attributes_class_and_style() {
    let html = render(rsx! {
        ImageMasking {
            id: "my-mask",
            class: "custom-mask",
            style: "max-width:300px",
            "data-test": "ok",
            src: "/study.svg",
            alt: "Merged attributes",
        }
    });

    assert!(html.contains(r#"id="my-mask""#));
    assert!(html.contains("v-image-masking custom-mask"));
    assert!(html.contains("max-width:300px"));
    assert!(html.contains(r#"data-test="ok""#));
}
