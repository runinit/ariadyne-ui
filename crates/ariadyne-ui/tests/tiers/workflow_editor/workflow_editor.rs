//! SSR and pure-logic integration tests for the opt-in `workflow-editor` tier.

use crate::common::render;
use ariadyne_ui::ui::{
    ConnectionError, NodeKind, SnapshotError, WORKFLOW_SNAPSHOT_VERSION, WorkflowEditor,
    WorkflowGraph, WorkflowHistory, decode_snapshot, encode_snapshot,
};
use dioxus::prelude::*;

fn assert_contains_all(html: &str, needles: &[&str]) {
    for needle in needles {
        assert!(html.contains(needle), "missing `{needle}` in:\n{html}");
    }
}

#[test]
fn workflow_editor_renders_slots_aria_quoted_attrs_and_forwards_attrs() {
    let html = render(|| {
        rsx! {
            WorkflowEditor {
                class: "host-extra",
                "data-testid": "wf-ed-test-root",
            }
        }
    });
    assert_contains_all(
        &html,
        &[
            r#"data-slot="workflow-editor""#,
            r#"data-slot="workflow-editor-canvas""#,
            r#"data-slot="workflow-editor-node""#,
            r#"data-slot="workflow-editor-edge""#,
            r#"data-slot="workflow-editor-port""#,
            r#"data-testid="wf-ed-test-root""#,
            "host-extra",
            r#"role="status""#,
            r#"aria-live="polite""#,
            r#"data-selected="true""#,
            r#"data-selected="false""#,
            r#"data-testid="wf-ed-metrics""#,
            r#"data-testid="wf-ed-snapshot-json""#,
        ],
    );
}

#[test]
fn two_workflow_editor_instances_generate_distinct_control_ids() {
    let html = render(|| {
        rsx! {
            WorkflowEditor { "data-testid": "wf-a" }
            WorkflowEditor { "data-testid": "wf-b" }
        }
    });
    assert_contains_all(
        &html,
        &[
            r#"data-testid="wf-a""#,
            r#"data-testid="wf-b""#,
            r#"id="wf-ed-0-label""#,
            r#"id="wf-ed-1-label""#,
            r#"id="wf-ed-0-desc""#,
            r#"id="wf-ed-1-desc""#,
            r#"id="wf-ed-0-connect-source""#,
            r#"id="wf-ed-1-connect-source""#,
            r#"id="wf-ed-0-connect-target""#,
            r#"id="wf-ed-1-connect-target""#,
            r#"id="wf-ed-0-snapshot""#,
            r#"id="wf-ed-1-snapshot""#,
        ],
    );
    assert_eq!(html.matches(r#"id="wf-ed-0-label""#).count(), 1);
    assert_eq!(html.matches(r#"id="wf-ed-1-label""#).count(), 1);
}

#[test]
fn workflow_editor_embedded_props_hide_header_and_snapshot_panel() {
    let html = render(|| {
        rsx! {
            WorkflowEditor {
                show_header: false,
                show_snapshot_panel: false,
            }
        }
    });
    assert_contains_all(
        &html,
        &[
            r#"data-slot="workflow-editor""#,
            r#"data-slot="workflow-editor-canvas""#,
            r#"data-testid="wf-ed-label-input""#,
        ],
    );
    for omitted in [
        "wf-ed-header",
        r#"data-testid="wf-ed-metrics""#,
        r#"data-testid="wf-ed-snapshot-json""#,
        r#"data-testid="wf-ed-snapshot-export""#,
        r#"data-testid="wf-ed-snapshot-load""#,
        r#"data-testid="wf-ed-snapshot-invalid""#,
    ] {
        assert!(
            !html.contains(omitted),
            "expected `{omitted}` to be omitted when header and snapshot panel are disabled"
        );
    }
}

#[test]
fn workflow_editor_facade_model_codec_and_history_round_trip() {
    assert_eq!(WORKFLOW_SNAPSHOT_VERSION, 1);
    let mut graph = WorkflowGraph::sample();
    let mut history = WorkflowHistory::new();

    // Reject invalid typed connection without mutating graph.
    assert!(matches!(
        graph.connect("node-1", "event", "node-3", "record"),
        Err(ConnectionError::TypeMismatch { .. })
    ));
    assert_eq!(graph.edges.len(), 3);

    // Atomic delete + undo/redo preserves exact node and edge IDs.
    let before = graph.clone();
    history.push_undo(before.clone());
    let deleted = graph.delete_node_atomic("node-2");
    assert!(deleted.is_some());
    assert_eq!(graph.nodes.len(), 3);
    assert_eq!(graph.edges.len(), 1);

    let restored = history.undo(graph);
    assert_eq!(restored.as_ref(), Some(&before));
    let Some(restored_graph) = restored else {
        panic!("undo must restore prior graph");
    };
    let re_deleted = history.redo(restored_graph);
    assert_eq!(re_deleted.as_ref().map(|g| g.nodes.len()), Some(3));
    let Some(re_deleted_graph) = re_deleted else {
        panic!("redo must replay atomic delete");
    };
    let mut final_graph = history.undo(re_deleted_graph).unwrap_or_else(|| {
        panic!("second undo must restore prior graph");
    });

    // Add node, serialize, reload, and reject unsupported version.
    let added = final_graph.add_node(NodeKind::Notify);
    assert_eq!(added, "node-5");
    let encoded = encode_snapshot(&final_graph);
    let decoded = decode_snapshot(&encoded);
    assert_eq!(decoded, Ok(final_graph));
    assert!(matches!(
        decode_snapshot(r#"{"version": 99}"#),
        Err(SnapshotError::UnsupportedVersion(Some(99)))
    ));
}
