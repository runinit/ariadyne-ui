//! Markup contract tests for `Tree`, including the ported checks from `upstream/tests/tree.test.ts`.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_nodes() -> Vec<TreeNode> {
    vec![
        TreeNode {
            children: Some(vec![
                TreeNode::file("readme", "README.md"),
                TreeNode {
                    children: Some(vec![]),
                    ..TreeNode::folder("empty", "Empty archive")
                },
            ]),
            ..TreeNode::folder("workspace", "Workspace")
        },
        TreeNode {
            status: TreeNodeStatus::Error,
            message: Some("Could not load this branch.".to_string()),
            ..TreeNode::folder("failed", "Failed branch")
        },
    ]
}

#[test]
fn tree_renders_labelled_native_disclosure_lists_without_tree_roles() {
    // Ported from upstream/tests/tree.test.ts.
    let html = common::render(|| {
        rsx! {
            Tree {
                aria_label: "Project files",
                nodes: sample_nodes(),
                expanded_ids: vec![
                    "workspace".to_string(),
                    "empty".to_string(),
                    "failed".to_string(),
                ],
                selected_id: Some("readme".to_string()),
                on_expanded_change: move |_| {},
                on_selection_change: move |_| {},
                on_retry: move |_| {},
            }
        }
    });

    assert!(html.starts_with("<ul"), "{html}");
    assert!(html.contains(r#"aria-label="Project files""#), "{html}");
    assert!(html.contains(r#"data-slot="tree""#), "{html}");
    assert!(html.contains(r#"data-flow-group="""#), "{html}");
    assert!(
        html.contains(r#"aria-label="Collapse Workspace""#),
        "{html}"
    );
    assert!(html.contains(r#"aria-expanded="true""#), "{html}");
    assert!(html.contains(r#"aria-controls="tree-branch-"#), "{html}");
    assert!(html.contains(r#"data-slot="tree-select""#), "{html}");
    assert!(html.contains("README.md"), "{html}");
    assert!(html.contains(r#"aria-current="true""#), "{html}");
    assert!(html.contains(r#"data-selected="true""#), "{html}");
    assert!(!html.contains(r#"data-selected="false""#), "{html}");
    assert!(!html.contains(r#"data-disabled="false""#), "{html}");
    assert!(html.contains("This branch is empty."), "{html}");
    assert!(html.contains("Could not load this branch."), "{html}");
    assert!(html.contains(r#"data-slot="tree-retry""#), "{html}");
    assert!(html.contains("Retry"), "{html}");
    assert!(html.contains("v-tree__retry"), "{html}");
    assert!(!html.contains(r#"role="tree""#), "{html}");
    assert!(!html.contains(r#"role="treeitem""#), "{html}");
    assert!(!html.contains(r#"role="treegrid""#), "{html}");
}

#[test]
fn tree_renders_loading_unsupplied_truncated_disabled_and_trailing_states() {
    let html = common::render(|| {
        let nodes = vec![
            TreeNode {
                status: TreeNodeStatus::Loading,
                message: Some("Waiting for supplied notes…".to_string()),
                ..TreeNode::folder("loading", "Incoming notes")
            },
            TreeNode::folder("unsupplied", "Deferred folder"),
            TreeNode {
                children: Some(vec![TreeNode::file("old-1", "archive-1.md")]),
                truncated: true,
                ..TreeNode::folder("older", "Older notes")
            },
            TreeNode {
                disabled: true,
                ..TreeNode::file("locked", "Locked record")
            },
            TreeNode {
                trailing: Some(rsx! {
                    button { r#type: "button", aria_label: "More actions", "..." }
                }),
                icon: Some(rsx! {
                    span { "data-slot": "custom-icon", "*" }
                }),
                ..TreeNode::file("custom", "Custom entry")
            },
        ];
        rsx! {
            Tree {
                aria_label: "All states",
                class: "custom-tree",
                "data-test": "tree-root",
                nodes,
                expanded_ids: vec![
                    "loading".to_string(),
                    "unsupplied".to_string(),
                    "older".to_string(),
                ],
                on_expanded_change: move |_| {},
                on_selection_change: move |_| {},
            }
        }
    });

    assert!(html.contains("custom-tree"), "{html}");
    assert!(html.contains("v-tree"), "{html}");
    assert!(html.contains(r#"data-test="tree-root""#), "{html}");
    assert!(html.contains(r#"aria-busy="true""#), "{html}");
    assert!(html.contains(r#"role="status""#), "{html}");
    assert!(html.contains("Waiting for supplied notes…"), "{html}");
    assert!(html.contains(r#"data-status="loading""#), "{html}");
    assert!(html.contains("Children have not been supplied."), "{html}");
    assert!(html.contains(r#"data-status="truncated""#), "{html}");
    assert!(
        html.contains("This branch is truncated by the consumer."),
        "{html}"
    );
    assert!(html.contains(r#"data-disabled="true""#), "{html}");
    assert!(html.contains(r#"data-slot="tree-trailing""#), "{html}");
    assert!(html.contains(r#"aria-label="More actions""#), "{html}");
    assert!(html.contains(r#"data-slot="custom-icon""#), "{html}");
    assert!(html.contains(r#"data-slot="tree-expand-spacer""#), "{html}");
}

#[test]
fn tree_hides_collapsed_branch_and_omits_retry_without_handler() {
    let html = common::render(|| {
        let nodes = vec![
            TreeNode {
                children: Some(vec![TreeNode::file("a", "a.md")]),
                ..TreeNode::folder("closed", "Closed folder")
            },
            TreeNode {
                status: TreeNodeStatus::Error,
                ..TreeNode::folder("err", "Broken")
            },
        ];
        rsx! {
            Tree {
                aria_label: "Collapsed",
                nodes,
                expanded_ids: vec!["err".to_string()],
                on_expanded_change: move |_| {},
                on_selection_change: move |_| {},
            }
        }
    });

    assert!(
        html.contains(r#"aria-label="Expand Closed folder""#),
        "{html}"
    );
    assert!(html.contains(r#"aria-expanded="false""#), "{html}");
    assert!(
        html.contains(r#"hidden="""#) || html.contains(r#"hidden="true""#),
        "{html}"
    );
    assert!(html.contains("This branch could not be loaded."), "{html}");
    assert!(!html.contains(r#"data-slot="tree-retry""#), "{html}");
}
