use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center";
    let plain_trigger = "display:inline-flex;align-items:center;padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);text-decoration:none;cursor:pointer;min-height:44px";
    let initials_badge = "width:40px;height:40px;border-radius:999px;background:var(--v-pink);color:var(--v-on-ink);display:inline-flex;align-items:center;justify-content:center;font-family:var(--font-display);font-size:var(--fs-small);flex-shrink:0";
    rsx! {
        div { style: row,
            HoverCard {
                HoverCardTrigger { id: "hc-plain", href: "#plain", style: plain_trigger, "Plain" }
                HoverCardContent { side: Side::Bottom, align: Align::Start, side_offset: 8.0,
                    "Make a little room for quiet previews."
                }
            }
            HoverCard {
                HoverCardTrigger {
                    id: "hc-identity",
                    r#as: move |slot: Slot| rsx! {
                        Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                    },
                    "Identity"
                }
                HoverCardPortal {
                    HoverCardContent {
                        appearance: HoverCardAppearance::Identity,
                        side: Side::Bottom,
                        align: Align::Start,
                        "aria-label": "Identity preview",
                        div { class: "v-hovercard-detail",
                            div { class: "v-hovercard-detail__top",
                                span { style: initials_badge, "MS" }
                                div {
                                    h3 { "Mira Sen" }
                                    span { class: "v-hovercard-detail__meta", "Design · Sample author" }
                                }
                            }
                            p { "Collecting useful little discoveries about type, motion and everyday interfaces." }
                            div { class: "v-hovercard-detail__footer",
                                span { class: "v-hovercard-detail__meta", "12 sample notes" }
                                span { class: "v-hovercard-detail__meta", "Local preview" }
                            }
                        }
                    }
                }
            }
            HoverCard {
                HoverCardTrigger {
                    id: "hc-preview",
                    r#as: move |slot: Slot| rsx! {
                        Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                    },
                    "Preview"
                }
                HoverCardContent {
                    appearance: HoverCardAppearance::Preview,
                    side: Side::Bottom,
                    align: Align::Start,
                    "aria-label": "Excerpt preview",
                    div { class: "v-hovercard-detail",
                        span { class: "v-hovercard-detail__meta", "Excerpt · 01 / 12" }
                        h3 { "Make room for the small things." }
                        p { class: "v-hovercard-detail__excerpt",
                            "A useful interface does not need to shout. One considered detail can make the next step feel obvious."
                        }
                        div { class: "v-hovercard-detail__footer",
                            span { class: "v-hovercard-detail__meta", "12 sample notes" }
                            span { class: "v-hovercard-detail__meta", "Local preview" }
                        }
                    }
                }
            }
            HoverCard {
                HoverCardTrigger {
                    id: "hc-media",
                    r#as: move |slot: Slot| rsx! {
                        Button { variant: ButtonVariant::Secondary, attributes: slot.attributes, {slot.children} }
                    },
                    "Media"
                }
                HoverCardContent {
                    appearance: HoverCardAppearance::Media,
                    side: Side::Bottom,
                    align: Align::Start,
                    "aria-label": "Media preview",
                    div { class: "v-hovercard-detail",
                        svg {
                            class: "v-hovercard-detail__art",
                            view_box: "0 0 320 160",
                            role: "img",
                            "aria-label": "An abstract notebook study with a pink flower and a winding ink line",
                            rect { width: "320", height: "160", fill: "var(--v-blue-soft)" }
                            path { d: "M-10 150Q70 40 160 112T340 30V170H-10Z", fill: "var(--v-olive-soft)" }
                            path { d: "M75 90C39 87 38 55 65 47C58 12 98 1 109 30C140 10 161 44 138 63C169 82 146 115 121 99C107 133 72 119 75 90Z", fill: "var(--v-pink)" }
                            path { d: "M28 131C104 59 169 160 280 35", stroke: "var(--v-text)", stroke_width: "2", fill: "none" }
                            circle { cx: "248", cy: "51", r: "7", fill: "var(--v-yellow)" }
                        }
                        h3 { "A little field study" }
                        p { "Authored shapes, one ink line and room to breathe." }
                    }
                }
            }
            HoverCard {
                HoverCardTrigger { id: "hc-inline", href: "#inline", style: plain_trigger, "Inline" }
                HoverCardContent { portal: false, side: Side::Bottom, align: Align::Start, side_offset: 8.0,
                    "Rendered inline without top layer."
                }
            }
            HoverCard { open_delay: 0.0, close_delay: 0.0,
                HoverCardTrigger { id: "hc-instant", href: "#instant", style: plain_trigger, "Instant" }
                HoverCardContent { side: Side::Bottom, align: Align::Start, side_offset: 8.0,
                    "Opens immediately with zero delay."
                }
            }
            HoverCard {
                HoverCardTrigger {
                    id: "hc-edge",
                    href: "#edge",
                    style: "margin-left:auto;display:inline-flex;align-items:center;padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);text-decoration:none;cursor:pointer;min-height:44px",
                    "Edge"
                }
                HoverCardContent {
                    appearance: HoverCardAppearance::Preview,
                    side: Side::Right,
                    collision_padding: Padding::all(12.0),
                    "aria-label": "Edge preview",
                    div { class: "v-hovercard-detail",
                        span { class: "v-hovercard-detail__meta", "Collision check" }
                        h3 { "Flips inward near the edge." }
                        p { "Stays inside the viewport with comfortable padding." }
                    }
                }
            }
        }
    }
}
