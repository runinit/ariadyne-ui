use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RetryState {
    Error,
    Ready,
}

fn build_nodes(retry_state: RetryState, on_more: EventHandler<MouseEvent>) -> Vec<TreeNode> {
    let remote = match retry_state {
        RetryState::Error => TreeNode {
            status: TreeNodeStatus::Error,
            message: Some("References were not supplied.".to_string()),
            ..TreeNode::folder("failed", "Remote references")
        },
        RetryState::Ready => TreeNode {
            children: Some(vec![TreeNode::file("source", "source-note.md")]),
            ..TreeNode::folder("failed", "Remote references")
        },
    };

    vec![
        TreeNode {
            children: Some(vec![
                TreeNode {
                    children: Some(vec![
                        TreeNode::file("morning", "morning-walk.md"),
                        TreeNode {
                            trailing: Some(rsx! {
                                IconButton {
                                    id: "tree-more",
                                    size: IconButtonSize::Sm,
                                    aria_label: "More actions for the branch ledger note",
                                    onclick: on_more,
                                    Icon { icon: icons::ELLIPSIS, size: IconSize::Sm, feedback: false }
                                }
                            }),
                            ..TreeNode::file(
                                "branch-ledger",
                                "the-branch-ledger-keeps-its-full-accessible-name.md",
                            )
                        },
                        TreeNode::file("evening", "evening-light.md"),
                    ]),
                    ..TreeNode::folder("drafts", "drafts")
                },
                TreeNode {
                    children: Some(vec![TreeNode::file("chapter-one", "01-small-beginnings.md")]),
                    ..TreeNode::folder("chapters", "chapters")
                },
            ]),
            ..TreeNode::folder("workspace", "Workspace")
        },
        TreeNode {
            children: Some(vec![]),
            ..TreeNode::folder("empty", "Empty archive")
        },
        TreeNode {
            status: TreeNodeStatus::Loading,
            message: Some("Waiting for supplied notes…".to_string()),
            ..TreeNode::folder("loading", "Incoming notes")
        },
        remote,
        TreeNode {
            children: Some(vec![TreeNode::file("archive-1", "archive-1.md")]),
            truncated: true,
            ..TreeNode::folder("older", "Older notes")
        },
        TreeNode {
            disabled: true,
            ..TreeNode::file("locked", "Locked record")
        },
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut expanded = use_signal(|| {
        vec![
            "workspace".to_string(),
            "drafts".to_string(),
            "empty".to_string(),
            "loading".to_string(),
            "failed".to_string(),
            "older".to_string(),
        ]
    });
    let mut selected = use_signal(|| Some("branch-ledger".to_string()));
    let mut retry_state = use_signal(|| RetryState::Error);
    let mut announcement =
        use_signal(|| "Branch state is supplied by this local example.".to_string());

    let on_more = use_callback(move |_: MouseEvent| {
        announcement.set("The note action stayed separate from selection.".to_string());
    });
    let nodes = use_memo(move || build_nodes(retry_state(), on_more));

    rsx! {
        section { class: "v-tree-example", "data-compact": "true",
            div { class: "v-tree-example__card",
                Tree {
                    id: "tree-main",
                    aria_label: "Example project files",
                    nodes,
                    expanded_ids: expanded,
                    selected_id: selected,
                    on_expanded_change: move |(id, open): (String, bool)| {
                        let mut list = expanded.peek().clone();
                        if open {
                            if !list.iter().any(|value| value == &id) {
                                list.push(id.clone());
                            }
                        } else {
                            list.retain(|value| value != &id);
                        }
                        expanded.set(list);
                        announcement.set(format!("{} {id}.", if open { "Expanded" } else { "Collapsed" }));
                    },
                    on_selection_change: move |id: String| {
                        selected.set(Some(id.clone()));
                        announcement.set(format!("Selected {id}."));
                    },
                    on_retry: move |id: String| {
                        if id != "failed" {
                            return;
                        }
                        retry_state.set(RetryState::Ready);
                        announcement.set("The local example supplied one reference.".to_string());
                    },
                }
            }
            p { class: "v-tree-example__status", role: "status", "{announcement}" }
        }
    }
}
