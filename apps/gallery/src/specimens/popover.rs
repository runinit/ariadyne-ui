use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let live = crate::parity::query("fixture").as_deref() == Some("live-position");
    let mut above = use_signal(|| false);
    let row = "display:flex;flex-wrap:wrap;gap:16px;align-items:center";
    let trigger_style = "padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer";
    let close_style = "margin-top:12px;padding:6px 12px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer";
    rsx! {
        div { style: row,
            Popover {
                PopoverTrigger { id: "open", style: trigger_style, "Open popover" }
                PopoverPortal {
                    PopoverContent {
                        "aria-label": "Project details",
                        side: if above() { Side::Top } else { Side::Bottom },
                        side_offset: if above() { 18.0 } else { 6.0 },
                        h3 { style: "margin:0 0 6px;font-size:15px;font-weight:600", "Project details" }
                        p { style: "margin:0;color:var(--v-text-2);font-size:14px", "Quick settings anchored next to the trigger." }
                        if live {
                            button { id: "move", onclick: move |_| above.toggle(), "Move panel" }
                        }
                        PopoverClose { id: "close", style: close_style, "Done" }
                    }
                }
            }
            Popover {
                PopoverTrigger { id: "side-top", style: trigger_style, "Top end" }
                PopoverContent { side: Side::Top, align: Align::End, side_offset: 10.0,
                    h3 { style: "margin:0 0 6px;font-size:15px;font-weight:600", "Above trigger" }
                    p { style: "margin:0;color:var(--v-text-2);font-size:14px", "Aligned to the trailing edge." }
                }
            }
            Popover {
                div { style: "display:inline-flex;align-items:center;gap:8px",
                    PopoverAnchor { style: "padding:4px 8px;border:1px dashed var(--v-border);border-radius:var(--r-sm);font-size:13px", "Anchor" }
                    PopoverTrigger { id: "anchored", style: trigger_style, "Anchored" }
                }
                PopoverContent {
                    p { style: "margin:0;font-size:14px", "Anchored to the dashed badge." }
                }
            }
            Popover {
                PopoverTrigger { id: "edge", style: "margin-left:auto;padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer", "Edge" }
                PopoverContent { side: Side::Right, align: Align::Start, collision_padding: Padding::all(12.0),
                    h3 { style: "margin:0 0 6px;font-size:15px;font-weight:600", "Edge panel" }
                    p { style: "margin:0;color:var(--v-text-2);font-size:14px", "Flips inward when near the viewport edge." }
                }
            }
        }
    }
}
