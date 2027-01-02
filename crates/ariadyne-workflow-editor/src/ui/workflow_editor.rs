//! Interactive Dioxus component for the opt-in visual workflow graph editor.

#[cfg(target_arch = "wasm32")]
use crate::model::clamp_position;
use crate::{
    codec::{INVALID_SNAPSHOT_SAMPLE, WORKFLOW_SNAPSHOT_VERSION, decode_snapshot, encode_snapshot},
    history::WorkflowHistory,
    model::{
        CANVAS_HEIGHT, CANVAS_WIDTH, NodeKind, PortDir, WorkflowGraph, WorkflowNode,
        edge_bezier_path, parse_port_ref, port_anchor_at,
    },
};
use ariadyne_foundation::{
    attributes::{attributes, merge},
    id::use_instance_id,
};
#[cfg(target_arch = "wasm32")]
use ariadyne_foundation::{hooks::try_set_if_changed, motion::browser::frame};
use ariadyne_primitives::ui::{
    Alert, AlertBody, AlertDescription, AlertTitle, AlertVariant, Badge, BadgeSize, BadgeVariant,
    Button, ButtonSize, ButtonType, ButtonVariant, Card, CardContent, CardDescription, CardHeader,
    CardSize, CardTitle, CardVariant, Inline, Input, InputSize, LayoutAlign, LayoutJustify,
    Separator, Space, Stack, Textarea,
};
use dioxus::prelude::*;
use std::collections::HashMap;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Debug)]
struct DragSession {
    node_id: String,
    start_client_x: f64,
    start_client_y: f64,
    origin_x: i32,
    origin_y: i32,
    start_graph: WorkflowGraph,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RenderedEdge {
    id: String,
    from: String,
    to: String,
    path: String,
    selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RenderedEdgeListItem {
    id: String,
    label: String,
    selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RenderedPort {
    node_id: String,
    node_label: String,
    port_id: String,
    label: String,
    dir: PortDir,
    port_type_str: &'static str,
    port_type_label: &'static str,
    pending: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RenderedNode {
    id: String,
    kind_str: &'static str,
    kind_title: &'static str,
    label: String,
    x: i32,
    y: i32,
    selected: bool,
    inputs: Vec<RenderedPort>,
    outputs: Vec<RenderedPort>,
}

#[cfg(target_arch = "wasm32")]
struct DragListeners {
    _move: ariadyne_foundation::motion::browser::dom::Listener,
    _up: ariadyne_foundation::motion::browser::dom::Listener,
    _cancel: ariadyne_foundation::motion::browser::dom::Listener,
}

fn palette_testid(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Trigger => "wf-ed-add-trigger",
        NodeKind::Transform => "wf-ed-add-transform",
        NodeKind::Condition => "wf-ed-add-condition",
        NodeKind::Action => "wf-ed-add-action",
        NodeKind::Notify => "wf-ed-add-notify",
    }
}

fn effective_node_xy(node: &WorkflowNode, preview: &Option<(String, i32, i32)>) -> (i32, i32) {
    match preview {
        Some((id, x, y)) if id == &node.id => (*x, *y),
        _ => (node.x, node.y),
    }
}

fn render_edges(
    graph: &WorkflowGraph,
    node_index: &HashMap<String, usize>,
    preview: &Option<(String, i32, i32)>,
    selected_edge: &Option<String>,
) -> Vec<RenderedEdge> {
    let mut rendered = Vec::with_capacity(graph.edges.len());
    for edge in &graph.edges {
        let Some(src) = node_index
            .get(&edge.from_node)
            .and_then(|&idx| graph.nodes.get(idx))
        else {
            continue;
        };
        let Some(dst) = node_index
            .get(&edge.to_node)
            .and_then(|&idx| graph.nodes.get(idx))
        else {
            continue;
        };
        let Some(from_xy) = port_anchor_at(src, effective_node_xy(src, preview), &edge.from_port)
        else {
            continue;
        };
        let Some(to_xy) = port_anchor_at(dst, effective_node_xy(dst, preview), &edge.to_port)
        else {
            continue;
        };
        rendered.push(RenderedEdge {
            id: edge.id.clone(),
            from: format!("{}:{}", edge.from_node, edge.from_port),
            to: format!("{}:{}", edge.to_node, edge.to_port),
            path: edge_bezier_path(from_xy, to_xy),
            selected: selected_edge.as_deref() == Some(edge.id.as_str()),
        });
    }
    rendered
}

fn render_nodes(
    graph: &WorkflowGraph,
    preview: &Option<(String, i32, i32)>,
    selected_node: &Option<String>,
    pending_port: &Option<(String, String)>,
) -> Vec<RenderedNode> {
    graph
        .nodes
        .iter()
        .map(|node| {
            let (x, y) = effective_node_xy(node, preview);
            let mut inputs = Vec::new();
            let mut outputs = Vec::new();
            for port in &node.ports {
                let pending = port.dir == PortDir::Out
                    && pending_port
                        .as_ref()
                        .is_some_and(|(n, p)| n == &node.id && p == &port.id);
                let item = RenderedPort {
                    node_id: node.id.clone(),
                    node_label: node.label.clone(),
                    port_id: port.id.clone(),
                    label: port.label.clone(),
                    dir: port.dir,
                    port_type_str: port.port_type.as_str(),
                    port_type_label: port.port_type.label(),
                    pending,
                };
                match port.dir {
                    PortDir::In => inputs.push(item),
                    PortDir::Out => outputs.push(item),
                }
            }
            RenderedNode {
                id: node.id.clone(),
                kind_str: node.kind.as_str(),
                kind_title: node.kind.title(),
                label: node.label.clone(),
                x,
                y,
                selected: selected_node.as_deref() == Some(node.id.as_str()),
                inputs,
                outputs,
            }
        })
        .collect()
}

fn render_edge_list(
    graph: &WorkflowGraph,
    selected_edge: &Option<String>,
) -> Vec<RenderedEdgeListItem> {
    graph
        .edges
        .iter()
        .map(|edge| RenderedEdgeListItem {
            id: edge.id.clone(),
            label: format!(
                "{}: {}:{} -> {}:{}",
                edge.id, edge.from_node, edge.from_port, edge.to_node, edge.to_port
            ),
            selected: selected_edge.as_deref() == Some(edge.id.as_str()),
        })
        .collect()
}

#[component]
fn WorkflowPortButton(
    port: RenderedPort,
    on_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let dir = port.dir;
    let is_out = dir == PortDir::Out;
    let dir_str = dir.as_str();
    let class = if is_out && port.pending {
        "wf-ed-port is-out is-pending"
    } else if is_out {
        "wf-ed-port is-out"
    } else {
        "wf-ed-port is-in"
    };
    let aria_label = if is_out {
        format!(
            "Output port {} on {}, type {}",
            port.label, port.node_label, port.port_type_label
        )
    } else {
        format!(
            "Input port {} on {}, type {}",
            port.label, port.node_label, port.port_type_label
        )
    };
    let title = format!("{} ({})", port.label, port.port_type_label);
    let node_id = port.node_id.clone();
    let port_id = port.port_id.clone();

    rsx! {
        button {
            r#type: "button",
            class: "{class}",
            "data-slot": "workflow-editor-port",
            "data-testid": "wf-ed-port-{port.node_id}-{port.port_id}",
            "data-node-id": "{port.node_id}",
            "data-port-id": "{port.port_id}",
            "data-port-dir": "{dir_str}",
            "data-port-type": "{port.port_type_str}",
            aria_pressed: if is_out {
                Some(if port.pending { "true" } else { "false" })
            } else {
                None
            },
            title: "{title}",
            aria_label: "{aria_label}",
            onpointerdown: move |ev: PointerEvent| ev.stop_propagation(),
            onclick: move |ev: MouseEvent| {
                ev.stop_propagation();
                on_activate.call((node_id.clone(), port_id.clone(), dir));
            },
            if !is_out {
                span { class: "wf-ed-port-dot", aria_hidden: "true" }
            }
            span { class: "wf-ed-port-text", "{port.label}" }
            if is_out {
                span { class: "wf-ed-port-dot", aria_hidden: "true" }
            }
        }
    }
}

#[component]
fn WorkflowNodeCard(
    node: RenderedNode,
    on_pointer_down: EventHandler<(String, PointerEvent)>,
    on_select: EventHandler<String>,
    on_port_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let class = if node.selected {
        "wf-ed-node is-selected"
    } else {
        "wf-ed-node"
    };
    let selected_str = if node.selected { "true" } else { "false" };
    let drag_id = node.id.clone();
    let select_id = node.id.clone();

    rsx! {
        div {
            class: "{class}",
            "data-slot": "workflow-editor-node",
            "data-testid": "wf-ed-node-{node.id}",
            "data-node-id": "{node.id}",
            "data-node-kind": "{node.kind_str}",
            "data-selected": "{selected_str}",
            "data-x": "{node.x}",
            "data-y": "{node.y}",
            style: "left:{node.x}px;top:{node.y}px;",
            onpointerdown: move |ev: PointerEvent| on_pointer_down.call((drag_id.clone(), ev)),
            div { class: "wf-ed-node-header",
                button {
                    r#type: "button",
                    class: "wf-ed-node-select",
                    aria_pressed: "{selected_str}",
                    onclick: move |_| on_select.call(select_id.clone()),
                    span { class: "wf-ed-node-kind", "{node.kind_title}" }
                    span { class: "wf-ed-node-label", "{node.label}" }
                }
            }
            div { class: "wf-ed-node-ports",
                div { class: "wf-ed-port-col is-in",
                    for port in node.inputs {
                        WorkflowPortButton {
                            key: "{port.node_id}-{port.port_id}",
                            port,
                            on_activate: on_port_activate,
                        }
                    }
                }
                div { class: "wf-ed-port-col is-out",
                    for port in node.outputs {
                        WorkflowPortButton {
                            key: "{port.node_id}-{port.port_id}",
                            port,
                            on_activate: on_port_activate,
                        }
                    }
                }
            }
            p { class: "wf-ed-node-meta", "{node.id} · ({node.x}, {node.y})" }
        }
    }
}

#[component]
fn EdgeListItemButton(item: RenderedEdgeListItem, on_select: EventHandler<String>) -> Element {
    let class = if item.selected {
        "wf-ed-edge-btn is-selected"
    } else {
        "wf-ed-edge-btn"
    };
    let selected_str = if item.selected { "true" } else { "false" };
    let eid = item.id.clone();

    rsx! {
        li {
            button {
                r#type: "button",
                class: "{class}",
                "data-testid": "wf-ed-edge-btn-{item.id}",
                aria_pressed: "{selected_str}",
                onclick: move |_| on_select.call(eid.clone()),
                "{item.label}"
            }
        }
    }
}

fn sync_inspector(
    graph: &WorkflowGraph,
    selected_node: Option<&str>,
    mut label_draft: Signal<String>,
    mut desc_draft: Signal<String>,
) {
    if let Some(node) = selected_node.and_then(|id| graph.node(id)) {
        label_draft.set(node.label.clone());
        desc_draft.set(node.description.clone());
    } else {
        label_draft.set(String::new());
        desc_draft.set(String::new());
    }
}

fn sync_connect_selects(
    graph: &WorkflowGraph,
    mut connect_source: Signal<String>,
    mut connect_target: Signal<String>,
) {
    let sources = graph.output_port_options();
    let targets = graph.input_port_options();
    let current_src = connect_source.peek().clone();
    if !sources.iter().any(|opt| opt.value == current_src) {
        connect_source.set(
            sources
                .first()
                .map(|opt| opt.value.clone())
                .unwrap_or_default(),
        );
    }
    let current_dst = connect_target.peek().clone();
    if !targets.iter().any(|opt| opt.value == current_dst) {
        connect_target.set(
            targets
                .first()
                .map(|opt| opt.value.clone())
                .unwrap_or_default(),
        );
    }
}

fn cycle_selection(graph: &WorkflowGraph, current: Option<&str>, delta: isize) -> Option<String> {
    if graph.nodes.is_empty() {
        return None;
    }
    let len = graph.nodes.len() as isize;
    let current_idx = current
        .and_then(|id| graph.nodes.iter().position(|n| n.id == id))
        .unwrap_or(0) as isize;
    let next_idx = (current_idx + delta).rem_euclid(len) as usize;
    graph.nodes.get(next_idx).map(|node| node.id.clone())
}

#[cfg(target_arch = "wasm32")]
fn is_editable_target(event: &KeyboardEvent) -> bool {
    let data = event.data();
    let Some(web_ev) = data.downcast::<web_sys::KeyboardEvent>() else {
        return false;
    };
    let Some(target) = web_ev.target() else {
        return false;
    };
    if let Some(el) = target.dyn_ref::<web_sys::Element>()
        && matches!(el.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT")
    {
        return true;
    }
    target
        .dyn_ref::<web_sys::HtmlElement>()
        .is_some_and(web_sys::HtmlElement::is_content_editable)
}

#[cfg(not(target_arch = "wasm32"))]
fn is_editable_target(_event: &KeyboardEvent) -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn extract_pointer_down(event: &PointerEvent) -> Option<(f64, f64, i16)> {
    let data = event.data();
    let pe = data.downcast::<web_sys::PointerEvent>()?;
    let (cx, cy) = ariadyne_foundation::motion::browser::dom::position(pe);
    Some((cx, cy, pe.button()))
}

#[cfg(not(target_arch = "wasm32"))]
fn extract_pointer_down(_event: &PointerEvent) -> Option<(f64, f64, i16)> {
    None
}

#[cfg(target_arch = "wasm32")]
fn focus_selector(selector: &str) {
    if let Some(el) = ariadyne_foundation::motion::browser::dom::document()
        .and_then(|doc| doc.query_selector(selector).ok().flatten())
        .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok())
    {
        let _ = el.focus();
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn focus_selector(_selector: &str) {}

/// Interactive data-only visual workflow graph editor with typed ports, DAG cycle detection,
/// pointer and keyboard editing, bounded undo/redo, and strict versioned JSON snapshots.
#[component]
pub fn WorkflowEditor(
    /// Optional externally owned graph signal; when omitted, the editor owns local state.
    #[props(default)]
    graph: Option<Signal<WorkflowGraph>>,
    /// Initial graph seeded when `graph` is omitted (defaults to [`WorkflowGraph::sample`]) and
    /// restored by the Reset control.
    #[props(default)]
    initial_graph: Option<WorkflowGraph>,
    /// Optional callback fired after every committed graph mutation.
    #[props(default)]
    on_change: Option<EventHandler<WorkflowGraph>>,
    /// Whether to display the header row with title, subtitle, and live metrics badges.
    #[props(default = true)]
    show_header: bool,
    /// Optional custom heading shown when `show_header` is `true`.
    #[props(into, default)]
    title: Option<String>,
    /// Optional custom subtitle shown when `show_header` is `true`.
    #[props(into, default)]
    subtitle: Option<String>,
    /// Whether to display the JSON snapshot panel and Export/Load/Test Invalid toolbar buttons.
    #[props(default = true)]
    show_snapshot_panel: bool,
    /// Accessible label for the interactive graph canvas region.
    #[props(into, default)]
    aria_label: Option<String>,
    /// Additional CSS classes appended to the root `.wf-ed` container.
    #[props(into, default)]
    class: String,
    /// Additional HTML attributes and event handlers forwarded to the root container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let uid = use_instance_id("wf-ed");
    let label_input_id = format!("{uid}-label");
    let desc_input_id = format!("{uid}-desc");
    let connect_src_id = format!("{uid}-connect-source");
    let connect_dst_id = format!("{uid}-connect-target");
    let snapshot_input_id = format!("{uid}-snapshot");
    let e_focus_selector = format!("#{label_input_id}");

    let seed_graph = use_hook(|| {
        CopyValue::new(match (&graph, initial_graph) {
            (Some(sig), None) => sig.peek().clone(),
            (_, Some(init)) => init,
            (None, None) => WorkflowGraph::sample(),
        })
    });

    let local_graph = use_signal(|| seed_graph.peek().clone());
    let mut graph = graph.unwrap_or(local_graph);
    let mut cfg_on_change = use_hook(|| CopyValue::new(on_change));
    cfg_on_change.set(on_change);
    let mut history = use_signal(WorkflowHistory::new);
    let mut selected_node = use_signal(|| seed_graph.peek().nodes.first().map(|n| n.id.clone()));
    let mut selected_edge = use_signal(|| None::<String>);
    let mut pending_port = use_signal(|| None::<(String, String)>);
    let mut connect_source = use_signal(|| {
        seed_graph
            .peek()
            .output_port_options()
            .first()
            .map(|o| o.value.clone())
            .unwrap_or_default()
    });
    let mut connect_target = use_signal(|| {
        seed_graph
            .peek()
            .input_port_options()
            .first()
            .map(|o| o.value.clone())
            .unwrap_or_default()
    });
    let mut label_draft = use_signal(|| {
        seed_graph
            .peek()
            .nodes
            .first()
            .map(|n| n.label.clone())
            .unwrap_or_default()
    });
    let mut desc_draft = use_signal(|| {
        seed_graph
            .peek()
            .nodes
            .first()
            .map(|n| n.description.clone())
            .unwrap_or_default()
    });
    let mut snapshot_draft = use_signal(|| encode_snapshot(&seed_graph.peek()));
    let mut error_msg = use_signal(|| None::<String>);
    let mut live_status = use_signal(|| {
        "Ready. Select a node, add from the palette, or connect typed ports.".to_string()
    });
    let mut drag_session = use_signal(|| None::<DragSession>);
    let drag_preview = use_signal(|| None::<(String, i32, i32)>);

    let add_node_action = use_callback(move |kind: NodeKind| {
        let before = graph.peek().clone();
        let mut next = before.clone();
        let id = next.add_node(kind);
        history.write().push_undo(before);
        selected_node.set(Some(id.clone()));
        selected_edge.set(None);
        pending_port.set(None);
        error_msg.set(None);
        sync_inspector(&next, Some(&id), label_draft, desc_draft);
        sync_connect_selects(&next, connect_source, connect_target);
        graph.set(next);
        if let Some(cb) = cfg_on_change() {
            cb.call(graph.peek().clone());
        }
        live_status.set(format!("Added {} node ({id}).", kind.title()));
    });

    let apply_connect = use_callback(move |(src_raw, dst_raw): (String, String)| {
        let Some((from_node, from_port)) = parse_port_ref(&src_raw) else {
            let msg = "Select a valid source output port before connecting.".to_string();
            error_msg.set(Some(msg.clone()));
            live_status.set(msg);
            return;
        };
        let Some((to_node, to_port)) = parse_port_ref(&dst_raw) else {
            let msg = "Select a valid target input port before connecting.".to_string();
            error_msg.set(Some(msg.clone()));
            live_status.set(msg);
            return;
        };
        let before = graph.peek().clone();
        let mut next = before.clone();
        match next.connect(from_node, from_port, to_node, to_port) {
            Ok(edge_id) => {
                history.write().push_undo(before);
                selected_edge.set(Some(edge_id.clone()));
                selected_node.set(None);
                pending_port.set(None);
                error_msg.set(None);
                sync_inspector(&next, None, label_draft, desc_draft);
                graph.set(next);
                if let Some(cb) = cfg_on_change() {
                    cb.call(graph.peek().clone());
                }
                live_status.set(format!(
                    "Connected {from_node}:{from_port} to {to_node}:{to_port} ({edge_id})."
                ));
            }
            Err(err) => {
                let msg = err.to_string();
                pending_port.set(None);
                error_msg.set(Some(msg.clone()));
                live_status.set(format!("Connection rejected: {msg}"));
            }
        }
    });

    let delete_selected = use_callback(move |()| {
        let node_sel = selected_node.peek().clone();
        let edge_sel = selected_edge.peek().clone();
        let before = graph.peek().clone();
        let mut next = before.clone();
        if let Some(node_id) = node_sel {
            if let Some((removed, edges)) = next.delete_node_atomic(&node_id) {
                let edge_count = edges.len();
                history.write().push_undo(before);
                let next_sel = next.nodes.first().map(|n| n.id.clone());
                selected_node.set(next_sel.clone());
                selected_edge.set(None);
                pending_port.set(None);
                error_msg.set(None);
                sync_inspector(&next, next_sel.as_deref(), label_draft, desc_draft);
                sync_connect_selects(&next, connect_source, connect_target);
                graph.set(next);
                if let Some(cb) = cfg_on_change() {
                    cb.call(graph.peek().clone());
                }
                live_status.set(format!(
                    "Deleted node \"{}\" ({node_id}) and {edge_count} incident edge(s).",
                    removed.label
                ));
            }
        } else if let Some(edge_id) = edge_sel
            && let Some(removed) = next.delete_edge(&edge_id)
        {
            history.write().push_undo(before);
            selected_edge.set(None);
            error_msg.set(None);
            graph.set(next);
            if let Some(cb) = cfg_on_change() {
                cb.call(graph.peek().clone());
            }
            live_status.set(format!(
                "Deleted edge {} ({}:{} -> {}:{}).",
                removed.id, removed.from_node, removed.from_port, removed.to_node, removed.to_port
            ));
        }
    });

    let undo_action = use_callback(move |()| {
        let current = graph.peek().clone();
        let restored = history.write().undo(current);
        if let Some(prev) = restored {
            let sel = selected_node
                .peek()
                .clone()
                .filter(|id| prev.node(id).is_some())
                .or_else(|| prev.nodes.first().map(|n| n.id.clone()));
            selected_node.set(sel.clone());
            selected_edge.set(None);
            pending_port.set(None);
            error_msg.set(None);
            sync_inspector(&prev, sel.as_deref(), label_draft, desc_draft);
            sync_connect_selects(&prev, connect_source, connect_target);
            graph.set(prev);
            if let Some(cb) = cfg_on_change() {
                cb.call(graph.peek().clone());
            }
            live_status.set("Undid last workflow edit.".to_string());
        }
    });

    let redo_action = use_callback(move |()| {
        let current = graph.peek().clone();
        let next_state = history.write().redo(current);
        if let Some(restored) = next_state {
            let sel = selected_node
                .peek()
                .clone()
                .filter(|id| restored.node(id).is_some())
                .or_else(|| restored.nodes.first().map(|n| n.id.clone()));
            selected_node.set(sel.clone());
            selected_edge.set(None);
            pending_port.set(None);
            error_msg.set(None);
            sync_inspector(&restored, sel.as_deref(), label_draft, desc_draft);
            sync_connect_selects(&restored, connect_source, connect_target);
            graph.set(restored);
            if let Some(cb) = cfg_on_change() {
                cb.call(graph.peek().clone());
            }
            live_status.set("Redid workflow edit.".to_string());
        }
    });

    let reset_action = use_callback(move |()| {
        let before = graph.peek().clone();
        let reset_graph = seed_graph.peek().clone();
        history.write().push_undo(before);
        let sel = reset_graph.nodes.first().map(|n| n.id.clone());
        let json = encode_snapshot(&reset_graph);
        selected_node.set(sel.clone());
        selected_edge.set(None);
        pending_port.set(None);
        error_msg.set(None);
        snapshot_draft.set(json);
        sync_inspector(&reset_graph, sel.as_deref(), label_draft, desc_draft);
        sync_connect_selects(&reset_graph, connect_source, connect_target);
        graph.set(reset_graph);
        if let Some(cb) = cfg_on_change() {
            cb.call(graph.peek().clone());
        }
        live_status.set("Reset graph to its initial state.".to_string());
    });

    let apply_inspector = use_callback(move |()| {
        let Some(node_id) = selected_node.peek().clone() else {
            return;
        };
        let next_label = label_draft.peek().clone();
        if next_label.trim().is_empty() {
            let msg = "Node label cannot be empty.".to_string();
            error_msg.set(Some(msg.clone()));
            live_status.set(msg);
            return;
        }
        let next_desc = desc_draft.peek().clone();
        let before = graph.peek().clone();
        let mut next = before.clone();
        if next.update_node_meta(&node_id, &next_label, &next_desc) {
            history.write().push_undo(before);
            error_msg.set(None);
            sync_inspector(&next, Some(&node_id), label_draft, desc_draft);
            graph.set(next);
            if let Some(cb) = cfg_on_change() {
                cb.call(graph.peek().clone());
            }
            live_status.set(format!("Updated metadata for node {node_id}."));
        } else {
            error_msg.set(None);
            live_status.set(format!("No changes to apply for node {node_id}."));
        }
    });

    let export_snapshot = use_callback(move |()| {
        let current = graph.peek().clone();
        let json = encode_snapshot(&current);
        let n_count = current.nodes.len();
        let e_count = current.edges.len();
        snapshot_draft.set(json);
        error_msg.set(None);
        live_status.set(format!(
            "Exported snapshot v{WORKFLOW_SNAPSHOT_VERSION} ({n_count} nodes, {e_count} edges)."
        ));
    });

    let load_snapshot = use_callback(move |()| {
        let raw = snapshot_draft.peek().clone();
        match decode_snapshot(&raw) {
            Ok(loaded) => {
                let before = graph.peek().clone();
                let n_count = loaded.nodes.len();
                let e_count = loaded.edges.len();
                let sel = loaded.nodes.first().map(|n| n.id.clone());
                history.write().push_undo(before);
                selected_node.set(sel.clone());
                selected_edge.set(None);
                pending_port.set(None);
                error_msg.set(None);
                sync_inspector(&loaded, sel.as_deref(), label_draft, desc_draft);
                sync_connect_selects(&loaded, connect_source, connect_target);
                graph.set(loaded);
                if let Some(cb) = cfg_on_change() {
                    cb.call(graph.peek().clone());
                }
                live_status.set(format!(
                    "Loaded snapshot v{WORKFLOW_SNAPSHOT_VERSION} ({n_count} nodes, {e_count} edges)."
                ));
            }
            Err(err) => {
                let msg = err.to_string();
                error_msg.set(Some(msg.clone()));
                live_status.set(format!("Snapshot rejected: {msg}"));
            }
        }
    });

    let load_invalid_sample = use_callback(move |()| {
        snapshot_draft.set(INVALID_SNAPSHOT_SAMPLE.to_string());
        if let Err(err) = decode_snapshot(INVALID_SNAPSHOT_SAMPLE) {
            let msg = err.to_string();
            error_msg.set(Some(msg.clone()));
            live_status.set(format!("Snapshot rejected: {msg}"));
        }
    });

    let on_port_activate = use_callback(
        move |(node_id, port_id, dir): (String, String, PortDir)| match dir {
            PortDir::Out => {
                let ref_key = (node_id.clone(), port_id.clone());
                if pending_port.peek().as_ref() == Some(&ref_key) {
                    pending_port.set(None);
                    live_status.set("Cancelled pending connection.".to_string());
                } else {
                    pending_port.set(Some(ref_key));
                    error_msg.set(None);
                    live_status.set(format!(
                        "Selected output port {node_id}:{port_id}. Choose an input port to connect."
                    ));
                }
            }
            PortDir::In => {
                let pending = pending_port.peek().clone();
                if let Some((src_node, src_port)) = pending {
                    apply_connect.call((
                        format!("{src_node}:{src_port}"),
                        format!("{node_id}:{port_id}"),
                    ));
                } else {
                    let msg = format!(
                        "Start a connection from an out port before clicking input port {node_id}:{port_id}."
                    );
                    error_msg.set(Some(msg.clone()));
                    live_status.set(msg);
                }
            }
        },
    );

    #[cfg(target_arch = "wasm32")]
    let mut drag_listeners = use_hook(|| CopyValue::new(None::<DragListeners>));
    #[cfg(target_arch = "wasm32")]
    let mut pending_drag_pos = use_hook(|| CopyValue::new(None::<(f64, f64)>));
    #[cfg(target_arch = "wasm32")]
    let mut drag_raf = use_hook(|| CopyValue::new(None::<frame::OnceHandle>));
    #[cfg(target_arch = "wasm32")]
    let on_drag_move = use_callback(move |(cx, cy): (f64, f64)| {
        let Some(session) = drag_session.peek().clone() else {
            return;
        };
        let dx = (cx - session.start_client_x).round() as i32;
        let dy = (cy - session.start_client_y).round() as i32;
        let (x, y) = clamp_position(
            session.origin_x.saturating_add(dx),
            session.origin_y.saturating_add(dy),
        );
        try_set_if_changed(drag_preview, Some((session.node_id, x, y)));
    });
    #[cfg(target_arch = "wasm32")]
    let on_drag_end = use_callback(move |(cx, cy): (f64, f64)| {
        let _ = drag_raf.try_write().map(|mut slot| *slot = None);
        let _ = pending_drag_pos.try_write().map(|mut slot| *slot = None);
        let Some(session) = drag_session.peek().clone() else {
            return;
        };
        let dx = (cx - session.start_client_x).round() as i32;
        let dy = (cy - session.start_client_y).round() as i32;
        let (final_x, final_y) = clamp_position(
            session.origin_x.saturating_add(dx),
            session.origin_y.saturating_add(dy),
        );
        drag_session.set(None);
        try_set_if_changed(drag_preview, None);
        if (final_x, final_y) != (session.origin_x, session.origin_y) {
            let mut next = graph.peek().clone();
            if next.move_node(&session.node_id, final_x, final_y) {
                history.write().push_undo(session.start_graph);
                error_msg.set(None);
                graph.set(next);
                if let Some(cb) = cfg_on_change() {
                    cb.call(graph.peek().clone());
                }
                live_status.set(format!(
                    "Moved node {} to ({final_x}, {final_y}).",
                    session.node_id
                ));
            }
        }
    });
    #[cfg(target_arch = "wasm32")]
    let on_drag_cancel = use_callback(move |()| {
        let _ = drag_raf.try_write().map(|mut slot| *slot = None);
        let _ = pending_drag_pos.try_write().map(|mut slot| *slot = None);
        if drag_session.peek().is_some() {
            drag_session.set(None);
            try_set_if_changed(drag_preview, None);
            live_status.set("Cancelled node drag.".to_string());
        }
    });
    #[cfg(target_arch = "wasm32")]
    let active_drag = use_memo(move || drag_session().is_some());
    #[cfg(target_arch = "wasm32")]
    {
        use_effect(move || {
            if !active_drag() {
                drag_raf.set(None);
                pending_drag_pos.set(None);
                drag_listeners.set(None);
            }
        });
        use_drop(move || {
            let _ = drag_raf.try_write().map(|mut slot| *slot = None);
            let _ = pending_drag_pos.try_write().map(|mut slot| *slot = None);
            let _ = drag_listeners.try_write().map(|mut slot| *slot = None);
        });
    }

    let on_node_pointer_down = use_callback(move |(node_id, ev): (String, PointerEvent)| {
        let Some((cx, cy, button)) = extract_pointer_down(&ev) else {
            return;
        };
        if button != 0 {
            return;
        }
        let current = graph.peek().clone();
        let Some(target) = current.node(&node_id) else {
            return;
        };
        let (ox, oy) = (target.x, target.y);
        selected_node.set(Some(node_id.clone()));
        selected_edge.set(None);
        sync_inspector(&current, Some(&node_id), label_draft, desc_draft);
        #[cfg(target_arch = "wasm32")]
        if drag_listeners.peek().is_none()
            && let Some(win) = ariadyne_foundation::motion::browser::dom::window()
        {
            drag_listeners.set(Some(DragListeners {
                _move: ariadyne_foundation::motion::browser::dom::listen(
                    &win,
                    "pointermove",
                    move |ev: web_sys::PointerEvent| {
                        let (cx, cy) = ariadyne_foundation::motion::browser::dom::position(&ev);
                        let _ = pending_drag_pos
                            .try_write()
                            .map(|mut slot| *slot = Some((cx, cy)));
                        if drag_raf.try_read().is_ok_and(|slot| slot.is_none()) {
                            let handle = frame::once(move |_| {
                                let _ = drag_raf.try_write().map(|mut slot| *slot = None);
                                let next = pending_drag_pos
                                    .try_write()
                                    .ok()
                                    .and_then(|mut slot| slot.take());
                                if let Some((px, py)) = next {
                                    on_drag_move.call((px, py));
                                }
                            });
                            let _ = drag_raf.try_write().map(|mut slot| *slot = Some(handle));
                        }
                    },
                ),
                _up: ariadyne_foundation::motion::browser::dom::listen(
                    &win,
                    "pointerup",
                    move |ev: web_sys::PointerEvent| {
                        let (cx, cy) = ariadyne_foundation::motion::browser::dom::position(&ev);
                        on_drag_end.call((cx, cy));
                    },
                ),
                _cancel: ariadyne_foundation::motion::browser::dom::listen(
                    &win,
                    "pointercancel",
                    move |_: web_sys::PointerEvent| {
                        on_drag_cancel.call(());
                    },
                ),
            }));
        }
        drag_session.set(Some(DragSession {
            node_id,
            start_client_x: cx,
            start_client_y: cy,
            origin_x: ox,
            origin_y: oy,
            start_graph: current,
        }));
    });

    let on_node_select = use_callback(move |node_id: String| {
        let current = graph.peek().clone();
        let label = current
            .node(&node_id)
            .map(|n| n.label.clone())
            .unwrap_or_else(|| node_id.clone());
        selected_node.set(Some(node_id.clone()));
        selected_edge.set(None);
        sync_inspector(&current, Some(&node_id), label_draft, desc_draft);
        live_status.set(format!("Selected node \"{label}\" ({node_id})."));
    });

    let on_edge_select = use_callback(move |edge_id: String| {
        let current = graph.peek().clone();
        selected_edge.set(Some(edge_id.clone()));
        selected_node.set(None);
        sync_inspector(&current, None, label_draft, desc_draft);
        live_status.set(format!("Selected edge {edge_id}. Press Delete to remove."));
    });

    let handle_keydown = move |event: KeyboardEvent| {
        if is_editable_target(&event) || event.is_composing() {
            return;
        }
        let mods = event.modifiers();
        let cmd_or_ctrl = mods.ctrl() || mods.meta();
        let shift = mods.shift();
        let key = event.key();

        // Always yield Ctrl/Cmd+K to host search palettes.
        if cmd_or_ctrl && matches!(&key, Key::Character(s) if s.eq_ignore_ascii_case("k")) {
            return;
        }

        if cmd_or_ctrl {
            match &key {
                Key::Character(s) if s.eq_ignore_ascii_case("z") => {
                    event.prevent_default();
                    if shift {
                        redo_action.call(());
                    } else {
                        undo_action.call(());
                    }
                }
                Key::Character(s) if s.eq_ignore_ascii_case("y") => {
                    event.prevent_default();
                    redo_action.call(());
                }
                _ => {}
            }
            return;
        }

        if mods.alt() {
            return;
        }

        match key {
            Key::Character(s) if s == "1" => {
                event.prevent_default();
                add_node_action.call(NodeKind::Trigger);
            }
            Key::Character(s) if s == "2" => {
                event.prevent_default();
                add_node_action.call(NodeKind::Transform);
            }
            Key::Character(s) if s == "3" => {
                event.prevent_default();
                add_node_action.call(NodeKind::Condition);
            }
            Key::Character(s) if s == "4" => {
                event.prevent_default();
                add_node_action.call(NodeKind::Action);
            }
            Key::Character(s) if s == "5" => {
                event.prevent_default();
                add_node_action.call(NodeKind::Notify);
            }
            Key::Character(s) if s == "[" => {
                event.prevent_default();
                let current = graph.peek().clone();
                let sel = cycle_selection(&current, selected_node.peek().as_deref(), -1);
                selected_node.set(sel.clone());
                selected_edge.set(None);
                sync_inspector(&current, sel.as_deref(), label_draft, desc_draft);
                if let Some(id) = sel {
                    live_status.set(format!("Selected node {id}."));
                }
            }
            Key::Character(s) if s == "]" => {
                event.prevent_default();
                let current = graph.peek().clone();
                let sel = cycle_selection(&current, selected_node.peek().as_deref(), 1);
                selected_node.set(sel.clone());
                selected_edge.set(None);
                sync_inspector(&current, sel.as_deref(), label_draft, desc_draft);
                if let Some(id) = sel {
                    live_status.set(format!("Selected node {id}."));
                }
            }
            Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight => {
                let Some(node_id) = selected_node.peek().clone() else {
                    return;
                };
                event.prevent_default();
                let step = if shift { 48 } else { 16 };
                let (dx, dy) = match key {
                    Key::ArrowUp => (0, -step),
                    Key::ArrowDown => (0, step),
                    Key::ArrowLeft => (-step, 0),
                    _ => (step, 0),
                };
                let before = graph.peek().clone();
                let mut next = before.clone();
                if next.nudge_node(&node_id, dx, dy)
                    && let Some(moved) = next.node(&node_id)
                {
                    let (nx, ny) = (moved.x, moved.y);
                    history.write().push_undo(before);
                    graph.set(next);
                    if let Some(cb) = cfg_on_change() {
                        cb.call(graph.peek().clone());
                    }
                    live_status.set(format!("Nudged node {node_id} to ({nx}, {ny})."));
                }
            }
            Key::Character(s) if s.eq_ignore_ascii_case("c") => {
                event.prevent_default();
                if pending_port.peek().is_some() {
                    pending_port.set(None);
                    live_status.set("Cancelled pending connection.".to_string());
                } else if let Some(node_id) = selected_node.peek().clone() {
                    let current = graph.peek();
                    if let Some(out_port) = current
                        .node(&node_id)
                        .and_then(WorkflowNode::first_output_port)
                    {
                        pending_port.set(Some((node_id.clone(), out_port.id.clone())));
                        error_msg.set(None);
                        live_status.set(format!(
                            "Selected output port {node_id}:{}. Choose an input port to connect.",
                            out_port.id
                        ));
                    } else {
                        let msg = format!("Node {node_id} has no output port.");
                        error_msg.set(Some(msg.clone()));
                        live_status.set(msg);
                    }
                }
            }
            Key::Character(s) if s.eq_ignore_ascii_case("e") => {
                event.prevent_default();
                focus_selector(&e_focus_selector);
            }
            Key::Delete | Key::Backspace => {
                if selected_node.peek().is_some() || selected_edge.peek().is_some() {
                    event.prevent_default();
                    delete_selected.call(());
                }
            }
            Key::Escape if pending_port.peek().is_some() || error_msg.peek().is_some() => {
                event.prevent_default();
                pending_port.set(None);
                error_msg.set(None);
                live_status.set("Cleared pending connection and error banner.".to_string());
            }
            _ => {}
        }
    };

    let source_options = use_memo(move || graph.read().output_port_options());
    let target_options = use_memo(move || graph.read().input_port_options());
    let current_graph = graph();
    let current_history = history();
    let current_selected_node = selected_node();
    let current_selected_edge = selected_edge();
    let current_src = connect_source();
    let current_dst = connect_target();
    let source_options = source_options();
    let target_options = target_options();
    let rendered_edge_list = render_edge_list(&current_graph, &current_selected_edge);
    let node_count = current_graph.nodes.len();
    let edge_count = current_graph.edges.len();
    let undo_depth = current_history.undo_depth();
    let redo_depth = current_history.redo_depth();
    let can_undo = current_history.can_undo();
    let can_redo = current_history.can_redo();
    let has_selection = current_selected_node.is_some() || current_selected_edge.is_some();
    let inspector_node = current_selected_node
        .as_deref()
        .and_then(|id| current_graph.node(id));

    let header_title = title.unwrap_or_else(|| "Visual Workflow Editor".to_string());
    let header_subtitle = subtitle.unwrap_or_else(|| {
        "Build typed node-and-edge automation graphs locally with cycle detection, drag or keyboard positioning, bounded undo/redo, and strict versioned JSON snapshots. No execution engine or network calls.".to_string()
    });
    let canvas_aria_label = aria_label.unwrap_or_else(|| {
        "Workflow graph canvas. Use [ and ] to select nodes, arrow keys to nudge, C to connect, E to edit label, Delete to remove.".to_string()
    });
    let root_class = if class.trim().is_empty() {
        "wf-ed".to_string()
    } else {
        format!("wf-ed {}", class.trim())
    };
    let base = attributes!(div {
        class: root_class,
        "data-slot": "workflow-editor",
        onkeydown: handle_keydown,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            if show_header {
                header { class: "wf-ed-header",
                    Stack { gap: Space::Sm,
                        Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                                "Workflow Graph"
                            }
                            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm,
                                "Data-only · Snapshot v{WORKFLOW_SNAPSHOT_VERSION}"
                            }
                        }
                        h1 { class: "wf-ed-title", "{header_title}" }
                        p { class: "wf-ed-subtitle", "{header_subtitle}" }
                    }
                    div {
                        class: "wf-ed-metrics",
                        "data-testid": "wf-ed-metrics",
                        "data-node-count": "{node_count}",
                        "data-edge-count": "{edge_count}",
                        "data-undo-depth": "{undo_depth}",
                        "data-redo-depth": "{redo_depth}",
                        Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "Nodes: {node_count}" }
                        Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Edges: {edge_count}" }
                        Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "Undo: {undo_depth}" }
                        Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "Redo: {redo_depth}" }
                    }
                }
            }

            // Palette & toolbar controls
            section { class: "wf-ed-controls", aria_label: "Workflow palette and actions",
                div { class: "wf-ed-control-group", role: "group", aria_label: "Add node",
                    span { class: "wf-ed-group-label", "Palette (1–5)" }
                    Inline { gap: Space::Xs, wrap: true,
                        for kind in NodeKind::ALL {
                            Button {
                                key: "{kind.as_str()}",
                                "data-testid": "{palette_testid(kind)}",
                                r#type: ButtonType::Button,
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| add_node_action.call(kind),
                                "+ {kind.title()}"
                            }
                        }
                    }
                }
                div { class: "wf-ed-control-group", role: "group", aria_label: "Edit history and snapshot",
                    span { class: "wf-ed-group-label", "Actions" }
                    Inline { gap: Space::Xs, wrap: true,
                        Button {
                            "data-testid": "wf-ed-undo",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            disabled: !can_undo,
                            onclick: move |_| undo_action.call(()),
                            "Undo"
                        }
                        Button {
                            "data-testid": "wf-ed-redo",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            disabled: !can_redo,
                            onclick: move |_| redo_action.call(()),
                            "Redo"
                        }
                        Button {
                            "data-testid": "wf-ed-delete",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Danger,
                            disabled: !has_selection,
                            onclick: move |_| delete_selected.call(()),
                            "Delete selected"
                        }
                        Button {
                            "data-testid": "wf-ed-reset",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| reset_action.call(()),
                            "Reset"
                        }
                        if show_snapshot_panel {
                            Button {
                                "data-testid": "wf-ed-snapshot-export",
                                r#type: ButtonType::Button,
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                onclick: move |_| export_snapshot.call(()),
                                "Export JSON"
                            }
                            Button {
                                "data-testid": "wf-ed-snapshot-load",
                                r#type: ButtonType::Button,
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Accent,
                                onclick: move |_| load_snapshot.call(()),
                                "Load JSON"
                            }
                            Button {
                                "data-testid": "wf-ed-snapshot-invalid",
                                r#type: ButtonType::Button,
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| load_invalid_sample.call(()),
                                "Test Invalid"
                            }
                        }
                    }
                }
            }

            if let Some(err) = error_msg() {
                Alert {
                    "data-testid": "wf-ed-error",
                    variant: AlertVariant::Danger,
                    AlertBody {
                        AlertTitle { "Workflow validation error" }
                        AlertDescription { "{err}" }
                    }
                }
            }

            div {
                class: "wf-ed-live-status",
                "data-testid": "wf-ed-live-status",
                role: "status",
                aria_live: "polite",
                "{live_status}"
            }

            // Workspace: canvas + inspector sidebar
            div { class: "wf-ed-workspace",
                WorkflowCanvas {
                    graph,
                    drag_preview,
                    selected_node,
                    selected_edge,
                    pending_port,
                    canvas_aria_label,
                    on_pointer_down: on_node_pointer_down,
                    on_select: on_node_select,
                    on_port_activate,
                }

                aside { class: "wf-ed-sidebar", aria_label: "Node inspector and connections",
                    // Inspector card
                    Card { variant: CardVariant::Cream, size: CardSize::Sm,
                        CardHeader {
                            CardTitle { "Inspector" }
                            CardDescription {
                                if let Some(node) = inspector_node {
                                    "Editing {node.id} ({node.kind.title()})"
                                } else {
                                    "Select a node to edit its label and description."
                                }
                            }
                        }
                        CardContent {
                            Stack { gap: Space::Sm,
                                Stack { gap: Space::Xs,
                                    label { r#for: "{label_input_id}", class: "wf-ed-field-label", "Label" }
                                    Input {
                                        id: "{label_input_id}",
                                        "data-testid": "wf-ed-label-input",
                                        size: InputSize::Sm,
                                        disabled: inspector_node.is_none(),
                                        value: label_draft,
                                        oninput: move |ev: FormEvent| label_draft.set(ev.value()),
                                    }
                                }
                                Stack { gap: Space::Xs,
                                    label { r#for: "{desc_input_id}", class: "wf-ed-field-label", "Description" }
                                    Textarea {
                                        id: "{desc_input_id}",
                                        "data-testid": "wf-ed-desc-input",
                                        rows: "3",
                                        disabled: inspector_node.is_none(),
                                        value: desc_draft,
                                        oninput: move |ev: FormEvent| desc_draft.set(ev.value()),
                                    }
                                }
                                Button {
                                    "data-testid": "wf-ed-apply-inspector",
                                    r#type: ButtonType::Button,
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Accent,
                                    disabled: inspector_node.is_none(),
                                    onclick: move |_| apply_inspector.call(()),
                                    "Apply changes"
                                }
                            }
                        }
                    }

                    // Keyboard connect panel
                    Card { variant: CardVariant::Default, size: CardSize::Sm,
                        CardHeader {
                            CardTitle { "Connect ports" }
                            CardDescription { "Keyboard-accessible typed edge builder." }
                        }
                        CardContent {
                            Stack { gap: Space::Sm,
                                Stack { gap: Space::Xs,
                                    label { r#for: "{connect_src_id}", class: "wf-ed-field-label", "Source (out)" }
                                    select {
                                        id: "{connect_src_id}",
                                        class: "wf-ed-select",
                                        "data-testid": "wf-ed-connect-source",
                                        value: "{current_src}",
                                        onchange: move |ev: FormEvent| connect_source.set(ev.value()),
                                        for opt in source_options {
                                            option {
                                                key: "{opt.value}",
                                                value: "{opt.value}",
                                                selected: current_src == opt.value,
                                                "{opt.text}"
                                            }
                                        }
                                    }
                                }
                                Stack { gap: Space::Xs,
                                    label { r#for: "{connect_dst_id}", class: "wf-ed-field-label", "Target (in)" }
                                    select {
                                        id: "{connect_dst_id}",
                                        class: "wf-ed-select",
                                        "data-testid": "wf-ed-connect-target",
                                        value: "{current_dst}",
                                        onchange: move |ev: FormEvent| connect_target.set(ev.value()),
                                        for opt in target_options {
                                            option {
                                                key: "{opt.value}",
                                                value: "{opt.value}",
                                                selected: current_dst == opt.value,
                                                "{opt.text}"
                                            }
                                        }
                                    }
                                }
                                Button {
                                    "data-testid": "wf-ed-connect-submit",
                                    r#type: ButtonType::Button,
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    disabled: current_src.is_empty() || current_dst.is_empty(),
                                    onclick: move |_| {
                                        apply_connect.call((
                                            connect_source.peek().clone(),
                                            connect_target.peek().clone(),
                                        ));
                                    },
                                    "Connect edge"
                                }
                            }
                        }
                    }

                    // Accessible edge list
                    Card { variant: CardVariant::Default, size: CardSize::Sm,
                        CardHeader {
                            CardTitle { "Edges ({edge_count})" }
                            CardDescription { "Select an edge to inspect or delete." }
                        }
                        CardContent {
                            if current_graph.edges.is_empty() {
                                p { class: "wf-ed-empty", "No edges yet." }
                            } else {
                                ul { class: "wf-ed-edge-list",
                                    for item in rendered_edge_list {
                                        EdgeListItemButton {
                                            key: "{item.id}",
                                            item,
                                            on_select: on_edge_select,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            if show_snapshot_panel {
                Separator { decorative: true }

                // Snapshot JSON panel
                Card { variant: CardVariant::Cream, size: CardSize::Sm,
                    CardHeader {
                        Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Sm, wrap: true,
                            CardTitle { "Versioned snapshot JSON" }
                            Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "schema v{WORKFLOW_SNAPSHOT_VERSION}" }
                        }
                        CardDescription { "Malformed JSON, unsupported versions, duplicate IDs, dangling endpoints, type mismatches, and cycles are rejected without altering the current graph." }
                    }
                    CardContent {
                        Stack { gap: Space::Sm,
                            label { r#for: "{snapshot_input_id}", class: "wf-ed-field-label", "Snapshot payload" }
                            Textarea {
                                id: "{snapshot_input_id}",
                                class: "wf-ed-snapshot-textarea",
                                "data-testid": "wf-ed-snapshot-json",
                                rows: "10",
                                "spellcheck": "false",
                                value: snapshot_draft,
                                oninput: move |ev: FormEvent| snapshot_draft.set(ev.value()),
                            }
                            p { class: "wf-ed-shortcuts",
                                "Shortcuts (when focus is outside text fields): 1–5 add nodes · [ / ] select · Arrows move (Shift for 48px) · C connect · E edit label · Delete remove · Ctrl/Cmd+Z undo · Ctrl/Cmd+Shift+Z or Ctrl+Y redo · Esc clear."
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkflowCanvas(
    graph: Signal<WorkflowGraph>,
    drag_preview: Signal<Option<(String, i32, i32)>>,
    selected_node: Signal<Option<String>>,
    selected_edge: Signal<Option<String>>,
    pending_port: Signal<Option<(String, String)>>,
    canvas_aria_label: String,
    on_pointer_down: EventHandler<(String, PointerEvent)>,
    on_select: EventHandler<String>,
    on_port_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let node_index = use_memo(move || {
        graph
            .read()
            .nodes
            .iter()
            .enumerate()
            .map(|(idx, node)| (node.id.clone(), idx))
            .collect::<HashMap<String, usize>>()
    });
    let current_graph = graph.read();
    let current_index = node_index.read();
    let current_preview = drag_preview();
    let current_selected_node = selected_node();
    let current_selected_edge = selected_edge();
    let current_pending = pending_port();
    let rendered_edges = render_edges(
        &current_graph,
        &current_index,
        &current_preview,
        &current_selected_edge,
    );
    let rendered_nodes = render_nodes(
        &current_graph,
        &current_preview,
        &current_selected_node,
        &current_pending,
    );
    drop(current_index);
    drop(current_graph);

    rsx! {
        div {
            class: "wf-ed-canvas",
            "data-slot": "workflow-editor-canvas",
            "data-testid": "wf-ed-canvas",
            tabindex: "0",
            role: "region",
            aria_label: "{canvas_aria_label}",
            div {
                class: "wf-ed-stage",
                style: "width:{CANVAS_WIDTH}px;height:{CANVAS_HEIGHT}px;",
                svg {
                    class: "wf-ed-edges",
                    width: "{CANVAS_WIDTH}",
                    height: "{CANVAS_HEIGHT}",
                    view_box: "0 0 {CANVAS_WIDTH} {CANVAS_HEIGHT}",
                    "aria-hidden": "true",
                    "focusable": "false",
                    for edge in rendered_edges {
                        path {
                            key: "{edge.id}",
                            class: if edge.selected { "wf-ed-edge is-selected" } else { "wf-ed-edge" },
                            "data-slot": "workflow-editor-edge",
                            "data-edge-id": "{edge.id}",
                            "data-from": "{edge.from}",
                            "data-to": "{edge.to}",
                            d: "{edge.path}",
                        }
                    }
                }

                for node in rendered_nodes {
                    WorkflowNodeCard {
                        key: "{node.id}",
                        node,
                        on_pointer_down,
                        on_select,
                        on_port_activate,
                    }
                }
            }
        }
    }
}
