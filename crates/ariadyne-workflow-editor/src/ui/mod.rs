//! Visual workflow editor UI component and re-exported graph model, codec, and history APIs.

mod geometry;
mod workflow_editor;

pub use crate::codec::{
    INVALID_SNAPSHOT_SAMPLE, SnapshotError, WORKFLOW_SNAPSHOT_VERSION, decode_snapshot,
    encode_snapshot,
};
pub use crate::history::{MAX_HISTORY_DEPTH, WorkflowHistory};
pub use crate::model::{
    CANVAS_HEIGHT, CANVAS_WIDTH, ConnectionError, MAX_NODE_X, MAX_NODE_Y, NODE_HEIGHT, NODE_WIDTH,
    NodeBackgroundShape, NodeKind, NodeStyle, PORT_ROW_HEIGHT, PORT_TOP_OFFSET, PortDir,
    PortOption, PortSpec, PortType, WorkflowEdge, WorkflowGraph, WorkflowNode, clamp_position,
    edge_bezier_path, node_card_height, parse_port_ref, port_anchor_at, port_anchor_for_style,
};
pub use workflow_editor::{WorkflowEditor, WorkflowEditorProps};
