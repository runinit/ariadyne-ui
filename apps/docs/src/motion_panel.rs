//! Site-wide choreography and appearance controls.
use crate::route::Route;
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, AppearanceControls, Button, ButtonSize, ButtonVariant, IconSize,
        MotionControls, Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle,
        SheetTrigger, icons,
    },
};
use dioxus::prelude::*;

#[component]
pub(crate) fn DocsMotionPanel(
    #[props(default = "Motion".to_string())] label: String,
    #[props(default)] icon_only: bool,
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
) -> Element {
    let mut open = use_signal(|| false);
    rsx! {
        Sheet { open: Some(open()), on_open_change: move |v| open.set(v),
            SheetTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button {
                        size: ButtonSize::Sm,
                        variant,
                        class: "docs-motion-launch",
                        aria_label: icon_only.then_some("Motion settings"),
                        attributes: slot.attributes,
                        {slot.children}
                    }
                },
                AnimatedIcon { icon: icons::SLIDERS_HORIZONTAL, size: IconSize::Sm }
                if !icon_only {
                    "{label}"
                }
            }
            SheetContent { class: "docs-motion-panel", show_close_button: true,
                SheetHeader {
                    SheetTitle { "Make it feel right" }
                    SheetDescription { "Tune motion and appearance across the library." }
                }
                MotionControls {}
                Link {
                    to: Route::Component {
                        name: "adjuster".into(),
                    },
                    onclick: move |_| open.set(false),
                    "Explore advanced motion settings →"
                }
                AppearanceControls {}
            }
        }
    }
}
