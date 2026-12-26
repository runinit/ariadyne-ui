use ariadyne_ui::ui::{
    Body, ResizableHandle, ResizableOrientation, ResizablePanel, ResizablePanelGroup, Title,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0",
            ResizablePanelGroup {
                id: "h-group",
                style: "height:170px;min-width:0",
                ResizablePanel {
                    id: "h-left",
                    default_size: "35%",
                    min_size: "20%",
                    "aria-label": "Notes panel",
                    div { style: "padding:16px",
                        Title { "Notes" }
                        Body { "Morning pages" }
                        Body { "Reading list" }
                    }
                }
                ResizableHandle {
                    id: "h-handle",
                    with_handle: true,
                    "aria-label": "Resize notebook panels",
                }
                ResizablePanel {
                    id: "h-right",
                    default_size: "65%",
                    min_size: "25%",
                    "aria-label": "Editor panel",
                    div { style: "padding:16px",
                        Title { "Room to think" }
                        Body { "Drag the handle or use arrow keys to adjust your space." }
                    }
                }
            }
            ResizablePanelGroup {
                id: "v-group",
                orientation: ResizableOrientation::Vertical,
                style: "height:160px;min-width:0",
                ResizablePanel {
                    id: "v-top",
                    default_size: "45%",
                    min_size: "25%",
                    "aria-label": "Outline panel",
                    div { style: "padding:12px 16px",
                        Title { "Outline" }
                        Body { "Chapter one" }
                    }
                }
                ResizableHandle {
                    id: "v-handle",
                    with_handle: true,
                    "aria-label": "Resize vertical panels",
                }
                ResizablePanel {
                    id: "v-bottom",
                    default_size: "55%",
                    min_size: "25%",
                    "aria-label": "Preview panel",
                    div { style: "padding:12px 16px",
                        Title { "Preview" }
                        Body { "Stacked layout with row-resize handle." }
                    }
                }
            }
            ResizablePanelGroup {
                id: "three-group",
                style: "height:110px;min-width:0",
                ResizablePanel {
                    id: "t-left",
                    default_size: "25%",
                    min_size: "15%",
                    "aria-label": "Left pane",
                    div { style: "padding:12px",
                        Body { "Nav" }
                    }
                }
                ResizableHandle {
                    id: "t-h1",
                    with_handle: false,
                    "aria-label": "Resize left pane",
                }
                ResizablePanel {
                    id: "t-mid",
                    default_size: "50%",
                    min_size: "20%",
                    "aria-label": "Center pane",
                    div { style: "padding:12px",
                        Body { "Main" }
                    }
                }
                ResizableHandle {
                    id: "t-h2",
                    disabled: true,
                    with_handle: true,
                    "aria-label": "Locked right pane",
                }
                ResizablePanel {
                    id: "t-right",
                    default_size: "25%",
                    min_size: "15%",
                    "aria-label": "Right pane",
                    div { style: "padding:12px",
                        Body { "Info" }
                    }
                }
            }
        }
    }
}
