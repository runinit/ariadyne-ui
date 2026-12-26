use ariadyne_ui::ui::*;
use dioxus::prelude::*;

use super::reference_studies::studio_images;

const SHAPES: [SignatureShape; 3] = [
    SignatureShape::CloverSoft,
    SignatureShape::Daisy12,
    SignatureShape::PebbleSoft,
];

#[component]
pub fn Specimen() -> Element {
    let mut shape = use_signal(|| SignatureShape::CloverSoft);
    let image = use_hook(|| studio_images().into_iter().next());
    let Some(image) = image else {
        return rsx! {};
    };

    rsx! {
        div { style: "display:grid;gap:20px;width:100%",
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:20px;width:100%",
                ImageMasking {
                    id: "mask-demo",
                    src: image.src.clone(),
                    alt: image.alt.clone(),
                    shape: shape(),
                    method: ImageMaskingMethod::Mask,
                    caption: rsx! { "CSS mask method." },
                }
                ImageMasking {
                    id: "clip-demo",
                    src: image.src.clone(),
                    alt: image.alt.clone(),
                    shape: shape(),
                    method: ImageMaskingMethod::Clip,
                    caption: rsx! { "SVG clip path method." },
                }
            }
            div { style: "display:flex;flex-wrap:wrap;justify-content:center;gap:10px",
                for candidate in SHAPES {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        "aria-pressed": if shape() == candidate { "true" } else { "false" },
                        onclick: move |_| shape.set(candidate),
                        {candidate.name().replace('-', " ")}
                    }
                }
            }
        }
    }
}
