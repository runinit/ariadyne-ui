use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:8px",
            Dropzone { id: "default" }
            Dropzone {
                id: "filtered",
                variant: DropzoneVariant::Compact,
                accept: "image/*,.pdf,.txt",
                max_size: 1024 * 1024,
            }
            Dropzone {
                id: "single",
                variant: DropzoneVariant::Compact,
                multiple: false,
            }
            Dropzone {
                id: "disabled",
                variant: DropzoneVariant::Compact,
                disabled: true,
            }
        }
    }
}
