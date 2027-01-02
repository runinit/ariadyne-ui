//! Live documentation guide and standalone RSX snippets for `WorkflowEditor`.

use super::ComponentGuide;
use crate::preview::PreviewConfig;
use ariadyne_ui::ui::WorkflowEditor;
use dioxus::prelude::*;

static WORKFLOW_EDITOR_GUIDE: ComponentGuide = ComponentGuide {
    name: "workflow-editor",
    description: "Organic Living Graph editor with shaped morphing nodes, magnetic typed ports, layered pigment splines, DAG cycle detection, bounded undo/redo, and strict versioned JSON snapshots.",
    variants: &["default", "embedded"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Enable the opt-in `workflow-editor` Cargo feature (`default-features = false, features = [\"workflow-editor\"]`) so minimal and core consumers pay zero compile or Wasm cost.",
        "Pass `initial_graph` for uncontrolled local editing or `graph: Signal<WorkflowGraph>` for application-owned state; subscribe to `on_change` to observe every committed mutation.",
        "Set `show_header: false` and `show_snapshot_panel: false` when embedding the interactive canvas and inspector inside an existing application workspace.",
        "Use `initial_node_style` (`NodeStyle::MergedCorner`, `ShapeToken`, `Medallion`, or `Atelier`) to switch node silhouettes, `initial_show_shape_token` to disable or enable shape tokens, `initial_background_shape` (`Theme`, `Round`, `Soft`, `Square`, or `Cut`) to override card corners, and `initial_canvas_pattern` (`Dots`, `Contours`, `Pebbles`, `Grid`, or `None`) for the canvas backdrop.",
        "The codec uses manual `serde_json::Value` parsing (`WORKFLOW_SNAPSHOT_VERSION = 1`) and rejects unknown versions, duplicate IDs, dangling endpoints, type mismatches, and cycles without mutating the active graph.",
    ],
    accessibility: &[
        "Exposes keyboard node creation (`1`-`5`), selection cycling (`[`/`]`), nudging (Arrows / Shift+Arrows), port connection (`C` or the Connect ports select form), label editing (`E`), atomic deletion (`Delete`/`Backspace`), and undo/redo (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z`, `Ctrl+Y`).",
        "Shortcuts stay scoped to the editor, ignore text inputs and IME composition, and always yield `Ctrl/Cmd+K` to host command palettes.",
        "Announces state changes via `role=\"status\" aria-live=\"polite\"`, validation errors via `role=\"alert\"`, and provides unique per-instance label/input IDs via `use_instance_id`.",
    ],
    related: &["editable-grid", "toolbar", "pattern-background", "shape"],
    rust_exports: &[
        "WorkflowEditor",
        "WorkflowGraph",
        "WorkflowNode",
        "WorkflowEdge",
        "NodeKind",
        "NodeStyle",
        "NodeBackgroundShape",
        "PortDir",
        "PortType",
        "PortSpec",
        "PortOption",
        "ConnectionError",
        "WorkflowHistory",
        "SnapshotError",
        "WORKFLOW_SNAPSHOT_VERSION",
        "MAX_HISTORY_DEPTH",
        "INVALID_SNAPSHOT_SAMPLE",
        "encode_snapshot",
        "decode_snapshot",
        "clamp_position",
        "node_card_height",
        "port_anchor_at",
        "port_anchor_for_style",
        "edge_bezier_path",
        "parse_port_ref",
    ],
    artwork_shape: "seed-wing",
};

/// Looks up guide metadata for `"workflow-editor"`.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    (name == "workflow-editor").then_some(&WORKFLOW_EDITOR_GUIDE)
}

/// Renders the interactive inline preview for `"workflow-editor"`.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    if name == "workflow-editor" {
        let embedded = config.variant == "embedded" || compact;
        rsx! {
            WorkflowEditor {
                show_header: !embedded,
                show_snapshot_panel: !embedded,
            }
        }
    } else {
        rsx! { p { "No live example registered for {name}." } }
    }
}

/// Returns standalone copyable RSX source for the active workflow-editor guide variant.
pub(crate) fn code(_name: &str, config: &PreviewConfig) -> String {
    let embedded = config.variant == "embedded";
    format!(
        r#"use ariadyne_ui::ui::{{NodeBackgroundShape, NodeStyle, PatternBackgroundVariant, WorkflowEditor, WorkflowGraph}};
use dioxus::prelude::*;

#[component]
pub fn WorkflowEditorExample() -> Element {{
    let mut node_count = use_signal(|| WorkflowGraph::sample().nodes.len());
    rsx! {{
        WorkflowEditor {{
            initial_graph: WorkflowGraph::sample(),
            initial_node_style: NodeStyle::MergedCorner,
            initial_show_shape_token: true,
            initial_background_shape: NodeBackgroundShape::Theme,
            initial_canvas_pattern: PatternBackgroundVariant::Dots,
            show_header: {show_chrome},
            show_snapshot_panel: {show_chrome},
            on_change: move |next: WorkflowGraph| node_count.set(next.nodes.len()),
        }}
        p {{ "Nodes: {{node_count}}" }}
    }}
}}"#,
        show_chrome = !embedded,
    )
}
