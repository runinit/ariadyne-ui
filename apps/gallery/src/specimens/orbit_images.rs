use super::reference_studies::studio_images;
use ariadyne_ui::ui::{Button, ButtonVariant, OrbitImage, OrbitImages};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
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
        div { style: "width: 100%; display: grid; gap: 20px;",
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
