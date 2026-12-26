use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center";
    let plain_trigger = "padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer;min-height:44px";
    rsx! {
        TooltipProvider { delay_duration: 200.0, skip_delay_duration: 300.0,
            div { style: row,
                Tooltip {
                    TooltipTrigger { id: "tip-plain", style: plain_trigger, "Plain" }
                    TooltipContent { side: Side::Bottom, side_offset: 8.0,
                        "Make a little room for ideas."
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        id: "tip-callout",
                        r#as: move |slot: Slot| rsx! {
                            Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                        },
                        Icon { icon: icons::CHECK, "aria-hidden": "true" }
                        "Save note"
                    }
                    TooltipPortal {
                        TooltipContent { appearance: TooltipAppearance::Callout, side: Side::Top, side_offset: 12.0,
                            "Keep this note in the local preview."
                        }
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        id: "tip-shortcut",
                        r#as: move |slot: Slot| rsx! {
                            Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                        },
                        "Shortcut"
                    }
                    TooltipContent { appearance: TooltipAppearance::Shortcut, side: Side::Top, side_offset: 12.0,
                        span { "Save this note" }
                        kbd { "⌘ / Ctrl S" }
                    }
                }
                Tooltip {
                    TooltipTrigger {
                        id: "tip-annotation",
                        r#as: move |slot: Slot| rsx! {
                            Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                        },
                        "Annotation"
                    }
                    TooltipContent { appearance: TooltipAppearance::Annotation, side: Side::Bottom, side_offset: 12.0,
                        strong { "One small detail" }
                        "Only this local example is updated."
                    }
                }
                Tooltip {
                    TooltipTrigger { id: "tip-inline", style: plain_trigger, "Inline" }
                    TooltipContent { portal: false, side: Side::Bottom, side_offset: 8.0,
                        "Rendered inline without top layer."
                    }
                }
                Tooltip {
                    TooltipTrigger { id: "tip-edge", style: "margin-left:auto;padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer;min-height:44px", "Edge" }
                    TooltipContent { appearance: TooltipAppearance::Callout, side: Side::Right, collision_padding: Padding::all(12.0),
                        "Flips inward near the edge."
                    }
                }
            }
        }
    }
}
