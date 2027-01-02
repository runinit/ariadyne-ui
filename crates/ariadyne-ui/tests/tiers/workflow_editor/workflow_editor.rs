//! SSR and pure-logic integration tests for the opt-in `workflow-editor` tier.

use crate::common::render;
use ariadyne_ui::{
    prelude::{SurfaceStyle, ThemeScope},
    ui::{
        ConnectionError, NodeBackgroundShape, NodeKind, NodeStyle, PatternBackgroundVariant,
        SnapshotError, WORKFLOW_SNAPSHOT_VERSION, WorkflowEditor, WorkflowGraph, WorkflowHistory,
        decode_snapshot, encode_snapshot,
    },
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
            r#"data-slot="toolbar""#,
            r#"data-slot="native-select""#,
            r#"data-slot="pattern-background""#,
            r#"data-slot="copy-button""#,
            "v-node v-workflow__node",
            "v-node__port v-workflow__port",
            r#"data-node-style="merged-corner""#,
            r#"data-show-shape-token="true""#,
            r#"data-bg-shape="theme""#,
            r#"data-morph="none""#,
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
    assert_contains_all(&html, &[r#"data-testid="wf-a""#, r#"data-testid="wf-b""#]);
    for suffix in [
        "label",
        "desc",
        "connect-source",
        "connect-target",
        "snapshot",
    ] {
        let needle_suffix = format!("-{suffix}\"");
        let ids: Vec<&str> = html
            .match_indices(r#" id="wf-ed-"#)
            .filter_map(|(idx, _)| {
                let rest = &html[idx + 5..];
                let end = rest.find('"')?;
                let id = &rest[..end + 1];
                id.ends_with(&needle_suffix).then_some(&id[..end])
            })
            .collect();
        assert_eq!(
            ids.len(),
            2,
            "expected 2 distinct wf-ed-*-{suffix} ids, got {ids:?}"
        );
        assert_ne!(
            ids[0], ids[1],
            "expected distinct wf-ed-*-{suffix} ids across instances"
        );
    }
    let piece_ids: Vec<&str> = html
        .match_indices(r#" id="wf-ed-"#)
        .filter_map(|(idx, _)| {
            let rest = &html[idx + 5..];
            let end = rest.find('"')?;
            let id = &rest[..end];
            id.ends_with("-node-1-piece").then_some(id)
        })
        .collect();
    assert_eq!(
        piece_ids.len(),
        2,
        "expected 2 distinct SVG piece defs ids, got {piece_ids:?}"
    );
    assert_ne!(piece_ids[0], piece_ids[1]);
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
        "v-workflow__header",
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

fn render_editor(
    initial_node_style: NodeStyle,
    initial_show_shape_token: bool,
    initial_background_shape: NodeBackgroundShape,
    initial_canvas_pattern: PatternBackgroundVariant,
) -> String {
    #[derive(Clone, PartialEq, Props)]
    struct HarnessProps {
        style: NodeStyle,
        show_token: bool,
        bg: NodeBackgroundShape,
        pattern: PatternBackgroundVariant,
    }
    #[component]
    fn Harness(props: HarnessProps) -> Element {
        rsx! {
            WorkflowEditor {
                initial_node_style: props.style,
                initial_show_shape_token: props.show_token,
                initial_background_shape: props.bg,
                initial_canvas_pattern: props.pattern,
            }
        }
    }
    let mut dom = VirtualDom::new_with_props(
        Harness,
        HarnessProps {
            style: initial_node_style,
            show_token: initial_show_shape_token,
            bg: initial_background_shape,
            pattern: initial_canvas_pattern,
        },
    );
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn node_styles_token_toggle_and_background_shape_render_distinct_shells() {
    let merged = render(|| rsx! { WorkflowEditor {} });
    assert_contains_all(
        &merged,
        &[
            r#"data-testid="wf-ed-node-style""#,
            r#"data-testid="wf-ed-toggle-shape-token""#,
            r#"data-testid="wf-ed-bg-shape""#,
            r#"data-testid="wf-ed-canvas-pattern""#,
            r#"data-node-style="merged-corner""#,
            r#"data-show-shape-token="true""#,
            r#"data-bg-shape="theme""#,
            "v-node__shell",
            "v-node__inlay",
            r#"data-morph="none""#,
        ],
    );

    let tokens = render(|| {
        rsx! {
            WorkflowEditor {
                initial_node_style: NodeStyle::ShapeToken,
            }
        }
    });
    assert_contains_all(
        &tokens,
        &[
            r#"data-node-style="shape-token""#,
            "v-node__token-svg",
            "v-node__caption",
            r#"data-morph="none""#,
        ],
    );

    let medallion = render(|| {
        rsx! {
            WorkflowEditor {
                initial_node_style: NodeStyle::Medallion,
            }
        }
    });
    assert_contains_all(
        &medallion,
        &[
            r#"data-node-style="medallion""#,
            "v-node__medallion",
            r#"data-morph="both""#,
        ],
    );

    let atelier = render(|| {
        rsx! {
            WorkflowEditor {
                initial_node_style: NodeStyle::Atelier,
            }
        }
    });
    assert_contains_all(
        &atelier,
        &[
            r#"data-node-style="atelier""#,
            "v-node__atelier-stock",
            "v-node__wax-seal",
            r#"data-morph="none""#,
        ],
    );

    for style in NodeStyle::ALL {
        let no_token = render_editor(
            style,
            false,
            NodeBackgroundShape::Theme,
            PatternBackgroundVariant::Dots,
        );
        assert_contains_all(
            &no_token,
            &[r#"data-show-shape-token="false""#, "v-node__inline-badge"],
        );
        for omitted in [
            "v-node__inlay",
            "v-node__token-svg",
            "v-node__medallion",
            "v-node__wax-seal",
        ] {
            assert!(
                !no_token.contains(omitted),
                "style {style:?} with token disabled must omit `{omitted}`"
            );
        }
    }

    let cut_inherited = render(|| {
        rsx! {
            ThemeScope {
                surface: Some(SurfaceStyle::cut(10.0)),
                WorkflowEditor {
                    initial_node_style: NodeStyle::Medallion,
                }
            }
        }
    });
    assert_contains_all(
        &cut_inherited,
        &[
            r#"data-bg-shape="theme""#,
            r#"data-surface-corners="cut""#,
            r#"data-surface-cut="true""#,
            r#"data-slot="surface-face""#,
        ],
    );

    for (bg, expected_corner) in [
        (
            NodeBackgroundShape::Round,
            r#"data-surface-corners="round""#,
        ),
        (NodeBackgroundShape::Soft, r#"data-surface-corners="soft""#),
        (
            NodeBackgroundShape::Square,
            r#"data-surface-corners="square""#,
        ),
        (NodeBackgroundShape::Cut, r#"data-surface-corners="cut""#),
    ] {
        let html = render_editor(
            NodeStyle::MergedCorner,
            true,
            bg,
            PatternBackgroundVariant::None,
        );
        assert_contains_all(&html, &[expected_corner, r#"data-canvas-pattern="none""#]);
    }
}
