//! Server-rendered markup contract for `ResizablePanelGroup`, `ResizablePanel`, and `ResizableHandle`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_horizontal_group_panels_and_handle_with_aria_contract() {
    let html = render(|| {
        rsx! {
            ResizablePanelGroup { id: "rg-h",
                ResizablePanel { id: "rp-left", default_size: "35%", min_size: "20%", "aria-label": "Notes",
                    div { "Morning pages" }
                }
                ResizableHandle { id: "rh-main", "aria-label": "Resize notebook panels" }
                ResizablePanel { id: "rp-right", default_size: "65%", min_size: "25%", "aria-label": "Body",
                    div { "Room to think" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="rg-h""#,
            r#"class="v-resizable""#,
            r#"data-group="true""#,
            r#"data-slot="resizable""#,
            r#"data-part="root""#,
            r#"data-resizable="""#,
            "flex-direction:row",
            r#"id="rp-left""#,
            r#"data-panel="true""#,
            r#"data-slot="resizable-panel""#,
            r#"data-part="content""#,
            "flex-grow:35",
            "flex-grow:65",
            r#"class="v-resizable__pane min-w-0 overflow-hidden""#,
            r#"data-slot="scroll-area""#,
            r#"aria-label="Notes""#,
            r#"aria-label="Body""#,
            r#"id="rh-main""#,
            r#"role="separator""#,
            r#"data-slot="resizable-handle""#,
            r#"data-part="thumb""#,
            r#"data-separator="inactive""#,
            r#"data-with-handle="true""#,
            r#"aria-orientation="vertical""#,
            r#"aria-controls="rp-left""#,
            r#"aria-label="Resize notebook panels""#,
            r#"aria-valuenow="35""#,
            r#"aria-valuemin="20""#,
            r#"tabindex="0""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"aria-disabled="true""#, r#"data-disabled="true""#],
    );
}

#[test]
fn renders_vertical_group_with_horizontal_separator_orientation() {
    let html = render(|| {
        rsx! {
            ResizablePanelGroup { id: "rg-v", orientation: ResizableOrientation::Vertical,
                ResizablePanel { id: "rp-top", default_size: "40%",
                    div { "Top" }
                }
                ResizableHandle { id: "rh-v", with_handle: false }
                ResizablePanel { id: "rp-bot", default_size: "60%",
                    div { "Bottom" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"class="v-resizable -v""#,
            "flex-direction:column",
            r#"aria-orientation="horizontal""#,
            r#"aria-controls="rp-top""#,
        ],
    );
    assert_lacks(&html, &["data-with-handle"]);
}

#[test]
fn renders_disabled_handle_and_panel_states_and_merges_caller_overrides() {
    let html = render(|| {
        rsx! {
            ResizablePanelGroup {
                id: "rg-custom",
                class: "custom-group",
                style: "height:280px;min-width:220px",
                "data-testid": "group-test",
                ResizablePanel {
                    id: "rp-a",
                    disabled: true,
                    default_size: "50%",
                    class: "custom-panel",
                    div { "Locked" }
                }
                ResizableHandle {
                    id: "rh-dis",
                    disabled: true,
                    class: "custom-handle",
                    "data-slot": "custom-handle",
                }
                ResizablePanel { id: "rp-b", default_size: "50%",
                    div { "Other" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"class="v-resizable custom-group""#,
            r#"data-testid="group-test""#,
            "height:280px;min-width:220px",
            r#"class="custom-panel""#,
            r#"data-disabled="true""#,
            r#"data-slot="custom-handle""#,
            r#"class="v-resizable__handle grid place-items-center touch-none shrink-0 basis-2 custom-handle""#,
            r#"data-separator="disabled""#,
            r#"aria-disabled="true""#,
            "cursor:not-allowed",
        ],
    );
    let handle_start = html
        .find(r#"id="rh-dis""#)
        .expect("disabled handle rendered");
    let handle_open = html[..handle_start].rfind('<').expect("handle opening tag");
    let handle_end = html[handle_start..].find('>').expect("handle tag closed") + handle_start + 1;
    let handle_tag = &html[handle_open..handle_end];
    assert_lacks(handle_tag, &["tabindex"]);
}
