//! Controlled branch ledger for supplied hierarchical data, with separate disclosure, selection,
//! and trailing actions.
//!
//! Exports [`Tree`], along with its node data types [`TreeNode`], [`TreeNodeKind`], and
//! [`TreeNodeStatus`].
//!
//! Upstream intentionally uses native nested lists (`<ul>`/`<li>`) and labelled disclosure buttons
//! with `aria-expanded` and `aria-controls` rather than the ARIA `tree`/`treeitem`/`treegrid`
//! arrow-key pattern: `Tab` moves normally across expansion, selection, and trailing controls,
//! `Enter` and `Space` invoke each native button, and collapsing a controlled ancestor returns
//! focus from any hidden descendant to that ancestor's disclosure button.

use super::{Button, ButtonSize, ButtonVariant, Icon, IconSize, icons};
use crate::{
    attributes::merge,
    motion::{BROWSER, FlowKind, FlowOptions, use_behaviour, use_choreography, use_flow_group},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

static NEXT_TREE_ID: AtomicUsize = AtomicUsize::new(1);

/// Whether a [`TreeNode`] is a leaf file or an expandable folder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeNodeKind {
    /// A leaf entry rendered with a spacer instead of a disclosure button.
    #[default]
    File,
    /// A container entry rendered with a disclosure button and nested branch list.
    Folder,
}

impl TreeNodeKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Folder => "folder",
        }
    }
}

/// Branch-local fetch status for a folder [`TreeNode`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TreeNodeStatus {
    /// No active branch request or error.
    #[default]
    Idle,
    /// Waiting for caller-supplied children; marks the item `aria-busy` and shows a status notice.
    Loading,
    /// Loading failed; shows an error notice and, when `on_retry` is wired, a Retry button.
    Error,
}

/// A single entry in a [`Tree`], owned and keyed by the caller.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeNode {
    /// Stable, unique identity owned by the caller.
    pub id: String,
    /// Accessible and visible label (truncated visually with full text kept in accessible name).
    pub label: String,
    /// Whether this node is a file or a folder.
    pub kind: TreeNodeKind,
    /// Nested entries. `None` means not supplied yet; `Some(vec![])` means loaded and empty.
    pub children: Option<Vec<TreeNode>>,
    /// Custom icon replacing the default folder/file glyph.
    pub icon: Option<Element>,
    /// Branch-local status (`idle`, `loading`, or `error`).
    pub status: TreeNodeStatus,
    /// Optional status, error, or truncation message overriding the default notice text.
    pub message: Option<String>,
    /// Shows a truncation notice at the end of the branch when `true`.
    pub truncated: bool,
    /// Sibling control rendered after the selection button inside the row.
    pub trailing: Option<Element>,
    /// Prevents interaction and focus on this node's disclosure and selection controls.
    pub disabled: bool,
}

impl TreeNode {
    /// Constructs a leaf file node with default options.
    pub fn file(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: TreeNodeKind::File,
            ..Self::default()
        }
    }

    /// Constructs a folder node with default options (`children: None` until supplied).
    pub fn folder(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: TreeNodeKind::Folder,
            ..Self::default()
        }
    }
}

/// Percent-encodes a node id to match ECMAScript `encodeURIComponent`.
fn encode_uri_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        let unreserved = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unreserved {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(hex_upper(byte >> 4));
            out.push(hex_upper(byte & 0x0f));
        }
    }
    out
}

fn hex_upper(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        _ => (b'A' + (nibble - 10)) as char,
    }
}

/// Builds the DOM `id` linking a folder disclosure button's `aria-controls` to its branch list.
fn branch_id(tree_id: &str, id: &str) -> String {
    format!("{tree_id}-{}", encode_uri_component(id))
}

/// Maps each child node id to its immediate parent node id.
fn parent_ids(nodes: &[TreeNode]) -> HashMap<String, String> {
    fn visit(entries: &[TreeNode], parent: Option<&str>, parents: &mut HashMap<String, String>) {
        for node in entries {
            if let Some(parent_id) = parent {
                parents.insert(node.id.clone(), parent_id.to_string());
            }
            if let Some(children) = &node.children {
                visit(children, Some(&node.id), parents);
            }
        }
    }

    let mut parents = HashMap::new();
    visit(nodes, None, &mut parents);
    parents
}

/// Finds the outermost collapsed ancestor of `focused` so focus returns to its disclosure button.
fn recovery_target(
    focused: Option<&str>,
    parents: &HashMap<String, String>,
    collapsed: &HashSet<String>,
) -> Option<String> {
    let mut ancestor = focused.and_then(|id| parents.get(id)).map(String::as_str);
    let mut target = None;
    while let Some(id) = ancestor {
        if collapsed.contains(id) {
            target = Some(id.to_string());
        }
        ancestor = parents.get(id).map(String::as_str);
    }
    target
}

/// Resolves the branch notice text and `data-status` attribute for a folder node.
fn branch_notice(node: &TreeNode) -> Option<(String, &'static str)> {
    let has_children = node.children.as_ref().is_some_and(|c| !c.is_empty());
    match node.status {
        TreeNodeStatus::Loading => Some((
            node.message
                .clone()
                .unwrap_or_else(|| "Loading this branch…".to_string()),
            "loading",
        )),
        TreeNodeStatus::Error => Some((
            node.message
                .clone()
                .unwrap_or_else(|| "This branch could not be loaded.".to_string()),
            "error",
        )),
        TreeNodeStatus::Idle => {
            if node.children.is_none() {
                Some(("Children have not been supplied.".to_string(), "empty"))
            } else if !has_children {
                Some(("This branch is empty.".to_string(), "empty"))
            } else {
                None
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct FocusTracker {
    _listeners: Vec<crate::motion::browser::dom::Listener>,
}

#[cfg(target_arch = "wasm32")]
fn mount_focus_tracker(root: HtmlElement, focused: Rc<RefCell<Option<String>>>) -> FocusTracker {
    use crate::motion::browser::dom;
    use web_sys::{Element, FocusEvent, Node};

    let focus_in = {
        let focused = focused.clone();
        dom::capture(&root, "focusin", move |event: FocusEvent| {
            let Some(item) = event
                .target()
                .and_then(|t| t.dyn_into::<Element>().ok())
                .and_then(|el| el.closest("[data-tree-node-id]").ok().flatten())
            else {
                return;
            };
            if let Some(id) = item.get_attribute("data-tree-node-id") {
                *focused.borrow_mut() = Some(id);
            }
        })
    };
    let focus_out = {
        let root_check = root.clone();
        let focused = focused.clone();
        dom::capture(&root, "focusout", move |event: FocusEvent| {
            let related = event
                .related_target()
                .and_then(|t| t.dyn_into::<Node>().ok());
            if let Some(next) = related
                && !root_check.contains(Some(&next))
            {
                *focused.borrow_mut() = None;
            }
        })
    };
    // Clear tracked focus when a pointer presses outside the tree (e.g. clicking empty page space)
    // without clearing synchronously on `hidden=""` blur while collapsing an ancestor branch.
    let pointer_outside = {
        let root_check = root.clone();
        dom::document()
            .into_iter()
            .map(move |doc| {
                let root_check = root_check.clone();
                let focused = focused.clone();
                dom::capture(&doc, "pointerdown", move |event: web_sys::Event| {
                    let target = event.target().and_then(|t| t.dyn_into::<Node>().ok());
                    if !root_check.contains(target.as_ref()) {
                        *focused.borrow_mut() = None;
                    }
                })
            })
            .collect::<Vec<_>>()
    };

    let mut listeners = vec![focus_in, focus_out];
    listeners.extend(pointer_outside);
    FocusTracker {
        _listeners: listeners,
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct FocusTracker;

#[cfg(not(target_arch = "wasm32"))]
fn mount_focus_tracker(_root: HtmlElement, _focused: Rc<RefCell<Option<String>>>) -> FocusTracker {
    FocusTracker
}

#[cfg(target_arch = "wasm32")]
fn focus_expand_button(root: &HtmlElement, node_id: &str) {
    let Ok(items) = root.query_selector_all("[data-tree-node-id]") else {
        return;
    };
    for idx in 0..items.length() {
        let Some(item) = items
            .item(idx)
            .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
        else {
            continue;
        };
        if item.get_attribute("data-tree-node-id").as_deref() != Some(node_id) {
            continue;
        }
        let Ok(Some(button)) =
            item.query_selector(r#":scope > [data-slot="tree-row"] > [data-slot="tree-expand"]"#)
        else {
            return;
        };
        if let Ok(html_btn) = button.dyn_into::<HtmlElement>() {
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = html_btn.focus_with_options(&options);
        }
        return;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_expand_button(_root: &HtmlElement, _node_id: &str) {}

/// Renders one recursive branch item and, for folders, its nested branch list.
#[component]
fn TreeBranch(
    node: TreeNode,
    expanded: ReadSignal<HashSet<String>>,
    selected_id: ReadSignal<Option<String>>,
    tree_id: String,
    on_expanded_change: Callback<(String, bool)>,
    on_selection_change: Callback<String>,
    on_retry: Option<Callback<String>>,
) -> Element {
    let is_folder = node.kind == TreeNodeKind::Folder;
    let is_expanded = is_folder && expanded.read().contains(&node.id);
    let is_selected = selected_id.read().as_deref() == Some(node.id.as_str());
    let content_id = branch_id(&tree_id, &node.id);
    let notice = if is_folder {
        branch_notice(&node)
    } else {
        None
    };
    let expand_id = node.id.clone();
    let select_id = node.id.clone();
    let retry_id = node.id.clone();
    let status = node.status;
    let label = node.label.clone();
    let label_title = node.label.clone();
    let expand_label = format!(
        "{} {}",
        if is_expanded { "Collapse" } else { "Expand" },
        node.label
    );

    rsx! {
        li {
            "data-slot": "tree-item",
            "data-tree-node-id": node.id.clone(),
            "data-kind": node.kind.as_str(),
            "data-selected": is_selected.then_some("true"),
            "data-disabled": node.disabled.then_some("true"),
            aria_busy: (status == TreeNodeStatus::Loading).then_some("true"),
            div {
                "data-slot": "tree-row",
                "data-selected": is_selected.then_some("true"),
                "data-disabled": node.disabled.then_some("true"),
                if is_folder {
                    button {
                        r#type: "button",
                        "data-slot": "tree-expand",
                        aria_label: expand_label,
                        aria_expanded: if is_expanded { "true" } else { "false" },
                        aria_controls: content_id.clone(),
                        disabled: node.disabled,
                        onclick: move |_| on_expanded_change.call((expand_id.clone(), !is_expanded)),
                        Icon { icon: icons::CHEVRON_RIGHT, size: IconSize::Sm, feedback: false }
                    }
                } else {
                    span { "data-slot": "tree-expand-spacer", "aria-hidden": "true" }
                }
                button {
                    r#type: "button",
                    "data-slot": "tree-select",
                    aria_current: is_selected.then_some("true"),
                    disabled: node.disabled,
                    onclick: move |_| on_selection_change.call(select_id.clone()),
                    span { "data-slot": "tree-icon", "aria-hidden": "true",
                        if let Some(icon) = node.icon {
                            {icon}
                        } else {
                            Icon {
                                icon: if is_folder {
                                    if is_expanded {
                                        icons::FOLDER_OPEN
                                    } else {
                                        icons::FOLDER
                                    }
                                } else {
                                    icons::FILE_TEXT
                                },
                                size: IconSize::Sm,
                                feedback: false,
                            }
                        }
                    }
                    span { "data-slot": "tree-label", title: label_title, dir: "auto",
                        {label}
                    }
                }
                if let Some(trailing) = node.trailing {
                    span { "data-slot": "tree-trailing", {trailing} }
                }
            }
            if is_folder {
                ul {
                    id: content_id,
                    "data-slot": "tree-branch",
                    hidden: !is_expanded,
                    if let Some(children) = node.children {
                        for child in children {
                            TreeBranch {
                                key: "{child.id}",
                                node: child,
                                expanded,
                                selected_id,
                                tree_id: tree_id.clone(),
                                on_expanded_change,
                                on_selection_change,
                                on_retry,
                            }
                        }
                    }
                    if let Some((text, notice_status)) = notice {
                        li {
                            "data-slot": "tree-notice",
                            "data-status": notice_status,
                            role: (status == TreeNodeStatus::Loading).then_some("status"),
                            span { "data-slot": "tree-notice-icon", "aria-hidden": "true",
                                match status {
                                    TreeNodeStatus::Loading => rsx! {
                                        Icon { icon: icons::LOADER, size: IconSize::Sm, feedback: false }
                                    },
                                    TreeNodeStatus::Error => rsx! {
                                        Icon { icon: icons::TRIANGLE_ALERT, size: IconSize::Sm, feedback: false }
                                    },
                                    TreeNodeStatus::Idle => rsx! {
                                        Icon { icon: icons::CIRCLE_DASHED, size: IconSize::Sm, feedback: false }
                                    },
                                }
                            }
                            span { dir: "auto", {text} }
                            if status == TreeNodeStatus::Error {
                                if let Some(on_retry) = on_retry {
                                    Button {
                                        size: ButtonSize::Sm,
                                        variant: ButtonVariant::Outline,
                                        "data-slot": "tree-retry",
                                        class: "v-tree__retry",
                                        style: "--mstroke: currentColor",
                                        onclick: move |_| on_retry.call(retry_id.clone()),
                                        Icon { icon: icons::REFRESH_CW, size: IconSize::Sm }
                                        "Retry"
                                    }
                                }
                            }
                        }
                    }
                    if node.truncated {
                        li { "data-slot": "tree-notice", "data-status": "truncated",
                            span { "data-slot": "tree-notice-icon", "aria-hidden": "true",
                                Icon { icon: icons::ELLIPSIS, size: IconSize::Sm, feedback: false }
                            }
                            span { dir: "auto",
                                {node.message.unwrap_or_else(|| "This branch is truncated by the consumer.".to_string())}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Controlled branch ledger rendering hierarchical nodes as native nested disclosure lists with
/// independent expansion, selection, and trailing controls.
///
/// Give `Tree` an accessible name (such as `aria_label`). A shared flow surface glides between
/// selected rows unless Flow Off, Motion Off, or reduced motion is active.
#[component]
pub fn Tree(
    /// Supplied hierarchical tree entries.
    nodes: ReadSignal<Vec<TreeNode>>,
    /// Ids of currently expanded folders.
    expanded_ids: ReadSignal<Vec<String>>,
    /// Id of the currently selected node, if any.
    #[props(default)]
    selected_id: ReadSignal<Option<String>>,
    /// Fired with `(id, expanded)` when a folder disclosure button is clicked.
    on_expanded_change: Callback<(String, bool)>,
    /// Fired with `id` when a node's selection button is clicked.
    on_selection_change: Callback<String>,
    /// Fired with `id` when a failed branch's Retry button is clicked.
    on_retry: Option<Callback<String>>,
    #[props(extends = GlobalAttributes, extends = ul)] attributes: Vec<Attribute>,
) -> Element {
    let timing = use_choreography();
    let quiet = timing().quiet;
    let tree_id = use_hook(|| {
        let id = NEXT_TREE_ID.fetch_add(1, Ordering::Relaxed);
        format!("tree-branch-{id}")
    });
    let flow = use_flow_group(FlowOptions {
        kind: Some(FlowKind::Pill),
        items: Some(r#"[data-slot="tree-row"]"#),
        active: Some(r#"[data-selected="true"]"#),
    });
    let focused_node = use_hook(|| Rc::new(RefCell::new(None::<String>)));
    let root_el = use_signal(|| None::<HtmlElement>);
    let tracker_focus = focused_node.clone();
    let focus_tracker = use_behaviour(move |el| mount_focus_tracker(el, tracker_focus.clone()));
    let expanded = use_memo(move || expanded_ids.read().iter().cloned().collect::<HashSet<_>>());
    let mut previous_expanded = use_hook(|| CopyValue::new(HashSet::<String>::new()));
    let mut initialized = use_hook(|| CopyValue::new(false));

    let effect_focus = focused_node.clone();
    use_effect(move || {
        let current_nodes = nodes();
        let current_expanded = expanded();
        if !*initialized.peek() {
            initialized.set(true);
            previous_expanded.set(current_expanded);
            return;
        }
        let prev = previous_expanded.peek().clone();
        let collapsed: HashSet<String> = prev.difference(&current_expanded).cloned().collect();
        previous_expanded.set(current_expanded);
        if !BROWSER || collapsed.is_empty() {
            return;
        }
        let parents = parent_ids(&current_nodes);
        let focused = effect_focus.borrow().clone();
        if let Some(target) = recovery_target(focused.as_deref(), &parents, &collapsed) {
            if let Some(root) = root_el.peek().as_ref() {
                focus_expand_button(root, &target);
            }
            *effect_focus.borrow_mut() = Some(target);
        }
    });

    let base = attributes!(ul {
        class: "v-tree",
        "data-slot": "tree",
        "data-flow-group": "",
        "data-motion-quiet": quiet.then_some("true"),
        onmounted: move |event: MountedEvent| {
            let _ = root_el;
            #[cfg(target_arch = "wasm32")]
            {
                let mut root_el = root_el;
                let el = event
                    .data()
                    .downcast::<web_sys::Element>()
                    .cloned()
                    .map(|el| el.unchecked_into::<HtmlElement>());
                root_el.set(el);
            }
            flow.call(event.clone());
            focus_tracker.call(event);
        },
    });

    let current_nodes = nodes.read();
    rsx! {
        ul { ..merge(vec![base, attributes]),
            for node in current_nodes.iter().cloned() {
                TreeBranch {
                    key: "{node.id}",
                    node,
                    expanded,
                    selected_id,
                    tree_id: tree_id.clone(),
                    on_expanded_change,
                    on_selection_change,
                    on_retry,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_nodes() -> Vec<TreeNode> {
        vec![TreeNode {
            children: Some(vec![TreeNode {
                children: Some(vec![TreeNode {
                    children: Some(vec![TreeNode::file("deep-file", "ledger.tsx")]),
                    ..TreeNode::folder("deep", "deep")
                }]),
                ..TreeNode::folder("src", "src")
            }]),
            ..TreeNode::folder("workspace", "Workspace")
        }]
    }

    #[test]
    fn encodes_branch_ids_like_encode_uri_component() {
        assert_eq!(
            branch_id("tree-branch-1", "simple_id-1.0"),
            "tree-branch-1-simple_id-1.0"
        );
        assert_eq!(
            branch_id("tree-branch-1", "a/b c:d?e#f"),
            "tree-branch-1-a%2Fb%20c%3Ad%3Fe%23f"
        );
    }

    #[test]
    fn parent_ids_maps_nested_descendants() {
        let parents = parent_ids(&sample_nodes());
        assert_eq!(parents.get("workspace"), None);
        assert_eq!(parents.get("src").map(String::as_str), Some("workspace"));
        assert_eq!(parents.get("deep").map(String::as_str), Some("src"));
        assert_eq!(parents.get("deep-file").map(String::as_str), Some("deep"));
    }

    #[test]
    fn recovery_target_returns_outermost_collapsed_ancestor() {
        let parents = parent_ids(&sample_nodes());
        let mut collapsed = HashSet::new();
        collapsed.insert("deep".to_string());
        collapsed.insert("workspace".to_string());
        assert_eq!(
            recovery_target(Some("deep-file"), &parents, &collapsed).as_deref(),
            Some("workspace")
        );

        let mut single = HashSet::new();
        single.insert("src".to_string());
        assert_eq!(
            recovery_target(Some("deep-file"), &parents, &single).as_deref(),
            Some("src")
        );
        assert_eq!(recovery_target(Some("workspace"), &parents, &single), None);
        assert_eq!(recovery_target(None, &parents, &collapsed), None);
    }

    #[test]
    fn branch_notice_distinguishes_loading_error_unsupplied_and_empty() {
        let loading = TreeNode {
            status: TreeNodeStatus::Loading,
            ..TreeNode::folder("l", "Loading")
        };
        assert_eq!(
            branch_notice(&loading),
            Some(("Loading this branch…".to_string(), "loading"))
        );

        let error = TreeNode {
            status: TreeNodeStatus::Error,
            message: Some("Could not load this branch.".to_string()),
            ..TreeNode::folder("e", "Error")
        };
        assert_eq!(
            branch_notice(&error),
            Some(("Could not load this branch.".to_string(), "error"))
        );

        let unsupplied = TreeNode::folder("u", "Unsupplied");
        assert_eq!(
            branch_notice(&unsupplied),
            Some(("Children have not been supplied.".to_string(), "empty"))
        );

        let empty = TreeNode {
            children: Some(vec![]),
            ..TreeNode::folder("em", "Empty")
        };
        assert_eq!(
            branch_notice(&empty),
            Some(("This branch is empty.".to_string(), "empty"))
        );

        let populated = TreeNode {
            children: Some(vec![TreeNode::file("f", "a.md")]),
            ..TreeNode::folder("p", "Populated")
        };
        assert_eq!(branch_notice(&populated), None);
    }
}
