use ariadyne_ui::ui::{AccordionGallery, AccordionGalleryItem, AccordionGalleryOrientation};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut vertical = use_signal(|| false);
    let items = super::reference_studies::gallery_studies()
        .into_iter()
        .take(4)
        .map(|study| AccordionGalleryItem {
            id: study.id.into(),
            src: study.src,
            alt: study.alt,
            title: study.title.into(),
            description: Some(study.description.into()),
            href: None,
        })
        .collect::<Vec<_>>();
    rsx! {
        button {
            r#type: "button",
            id: "gallery-vertical",
            aria_pressed: if vertical() { "true" } else { "false" },
            onclick: move |_| vertical.toggle(),
            "Vertical"
        }
        AccordionGallery {
            items,
            orientation: if vertical() { AccordionGalleryOrientation::Vertical } else { AccordionGalleryOrientation::Horizontal },
        }
    }
}
