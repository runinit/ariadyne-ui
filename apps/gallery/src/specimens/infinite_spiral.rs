use ariadyne_ui::ui::{Button, ButtonVariant, InfiniteSpiral, InfiniteSpiralItem};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut replaced = use_signal(|| false);
    let items = use_memo(move || {
        let studies = super::reference_studies::gallery_studies();
        if replaced() {
            studies
                .into_iter()
                .rev()
                .map(|study| InfiniteSpiralItem {
                    id: format!("{}-replacement", study.id),
                    src: study.src,
                    alt: study.alt,
                    title: Some(study.title.into()),
                    href: None,
                })
                .collect::<Vec<_>>()
        } else {
            studies
                .into_iter()
                .map(|study| InfiniteSpiralItem {
                    id: study.id.into(),
                    src: study.src,
                    alt: study.alt,
                    title: Some(study.title.into()),
                    href: None,
                })
                .collect::<Vec<_>>()
        }
    });

    rsx! {
        div { style: "display: grid; gap: 16px; width: 100%; min-width: 0;",
            InfiniteSpiral { items }
            Button {
                variant: ButtonVariant::Secondary,
                aria_pressed: if replaced() { "true" } else { "false" },
                onclick: move |_| replaced.toggle(),
                "Replace images"
            }
        }
    }
}
