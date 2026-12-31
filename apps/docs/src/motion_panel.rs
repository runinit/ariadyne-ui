//! Site-wide choreography and appearance controls.
use crate::{
    route::Route,
    shell::{CollapsedStyle, DocsSidebarContext},
};
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, AppearanceControls, Button, ButtonSize, ButtonVariant, IconSize,
        MotionControls, Separator, Sheet, SheetClose, SheetContent, SheetDescription, SheetHeader,
        SheetTitle, SheetTrigger, icons,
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
    let sidebar_ctx = try_use_context::<DocsSidebarContext>();
    rsx! {
        Sheet { open, on_open_change: move |v| open.set(v),
            SheetTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button {
                        size: ButtonSize::Sm,
                        variant,
                        class: "docs-motion-launch",
                        aria_label: Some("Motion settings".to_string()),
                        title: icon_only.then_some("Motion settings".to_string()),
                        attributes: slot.attributes,
                        {slot.children}
                    }
                },
                AnimatedIcon { icon: icons::SETTINGS, size: IconSize::Sm }
                if !icon_only {
                    span { class: "docs-motion-launch__label", "{label}" }
                }
            }
            SheetContent { class: "docs-motion-panel",
                SheetHeader {
                    div { class: "docs-motion-heading",
                        SheetTitle { "Make it feel right" }
                        SheetDescription { "Nine characters. One shared motion system." }
                    }
                    SheetClose {
                        r#as: move |slot: Slot| rsx! {
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Ghost,
                                aria_label: "Close motion settings",
                                attributes: slot.attributes,
                                {slot.children}
                            }
                        },
                        AnimatedIcon { icon: icons::X, size: IconSize::Sm }
                        "Close"
                    }
                }
                MotionControls {}
                Link {
                    class: "docs-advanced-link",
                    to: Route::Component {
                        name: "adjuster".into(),
                    },
                    onclick: move |_| open.set(false),
                    "Explore body shapes and advanced tuning →"
                }
                if let Some(ctx) = sidebar_ctx {
                    Separator { decorative: true }
                    div { class: "docs-sidebar-style-panel",
                        div { class: "docs-sidebar-style-panel__head",
                            strong { "Collapsed sidebar style" }
                            p { "Pick how the navigation rail folds when collapsed." }
                        }
                        div {
                            class: "docs-sidebar-style-choices",
                            role: "group",
                            "aria-label": "Collapsed sidebar style",
                            for style in CollapsedStyle::ALL {
                                Button {
                                    key: "{style.as_str()}",
                                    size: ButtonSize::Sm,
                                    variant: if (ctx.style)() == style {
                                        ButtonVariant::Secondary
                                    } else {
                                        ButtonVariant::Ghost
                                    },
                                    "aria-pressed": if (ctx.style)() == style { "true" } else { "false" },
                                    onclick: move |_| ctx.set_style(style),
                                    "{style.label()}"
                                }
                            }
                        }
                    }
                }
                Separator { decorative: true }
                AppearanceControls {}
            }
        }
    }
}
