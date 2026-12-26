//! Masked or SVG-clipped square image frame using signature shapes.
//!
//! Ported from `upstream/registry/cojeev/ui/image-masking.tsx` and
//! `upstream/registry/cojeev/styles/image-masking.css`.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::{
    attributes::merge,
    motion::use_motion_visibility,
    ui::{SignatureShape, reference_effect_geometry::encode_uri_component},
};

/// How [`ImageMasking`] cuts the image frame into a signature shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageMaskingMethod {
    /// Uses CSS `mask-image` with an encoded inline SVG data URL.
    #[default]
    Mask,
    /// Uses an inline SVG `<clipPath>` referenced via `clip-path: url(#...)`.
    Clip,
}

impl ImageMaskingMethod {
    /// Upstream string value for `data-method`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mask => "mask",
            Self::Clip => "clip",
        }
    }
}

/// How the image fills the masked square frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ImageMaskingFit {
    /// Crops to fill the entire frame.
    #[default]
    Cover,
    /// Scales to keep the entire image visible inside the frame.
    Contain,
}

impl ImageMaskingFit {
    /// CSS `object-fit` value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Contain => "contain",
        }
    }
}

fn next_mask_id() -> String {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
    format!("image-mask-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

/// A square image cropped into a [`SignatureShape`] using either a CSS mask or an SVG clip path.
#[component]
pub fn ImageMasking(
    /// Image source URL or data URI.
    #[props(into)]
    src: String,
    /// Alternative text for the `<img>`.
    #[props(into)]
    alt: String,
    /// Signature silhouette used to mask or clip the image.
    #[props(default = SignatureShape::CloverSoft)]
    shape: SignatureShape,
    /// Masking technique: CSS `mask-image` or SVG `<clipPath>`.
    #[props(default)]
    method: ImageMaskingMethod,
    /// Optional caption rendered inside `<figcaption>`.
    caption: Option<Element>,
    /// CSS `object-fit` mode for the image.
    #[props(default)]
    fit: ImageMaskingFit,
    /// CSS `object-position` value for the image.
    #[props(into, default = "center".to_string())]
    image_position: String,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(next_mask_id);
    let (watch, stage) = use_motion_visibility();
    let path = shape.path();
    let shape_style = match method {
        ImageMaskingMethod::Mask => {
            let svg = format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><path d="{path}" fill="black"/></svg>"#
            );
            let mask = format!(
                r#"url("data:image/svg+xml,{}")"#,
                encode_uri_component(&svg)
            );
            format!("mask-image:{mask};-webkit-mask-image:{mask}")
        }
        ImageMaskingMethod::Clip => format!("clip-path:url(#{id})"),
    };
    let img_style = format!(
        "object-fit:{};object-position:{image_position}",
        fit.as_str()
    );
    let motion = if stage().enabled && stage().in_view {
        "on"
    } else {
        "off"
    };
    let base = attributes!(figure {
        class: "v-image-masking",
        "data-slot": "image-masking",
        "data-method": method.as_str(),
        "data-motion": motion,
        onmounted: move |event: MountedEvent| watch.call(event),
    });

    rsx! {
        figure { ..merge(vec![base, attributes]),
            if method == ImageMaskingMethod::Clip {
                svg {
                    width: "0",
                    height: "0",
                    "aria-hidden": "true",
                    class: "v-image-masking__defs",
                    defs {
                        clipPath {
                            id: "{id}",
                            "clipPathUnits": "objectBoundingBox",
                            path { transform: "scale(.01)", d: "{path}" }
                        }
                    }
                }
            }
            div { class: "v-image-masking__frame", style: "{shape_style}",
                img {
                    src: "{src}",
                    alt: "{alt}",
                    class: "v-image-masking__image",
                    style: "{img_style}",
                }
            }
            if let Some(caption) = caption {
                figcaption { {caption} }
            }
        }
    }
}
