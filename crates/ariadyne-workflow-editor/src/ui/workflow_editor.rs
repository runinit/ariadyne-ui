//! Interactive Dioxus component for the opt-in Ariadyne Living Graph workflow editor.

#[cfg(target_arch = "wasm32")]
use crate::model::clamp_position;
use crate::{
    codec::{INVALID_SNAPSHOT_SAMPLE, WORKFLOW_SNAPSHOT_VERSION, decode_snapshot, encode_snapshot},
    history::WorkflowHistory,
    model::{
        CANVAS_HEIGHT, CANVAS_WIDTH, NODE_WIDTH, NodeBackgroundShape, NodeKind, NodeStyle, PortDir,
        PortType, WorkflowGraph, WorkflowNode, edge_bezier_path, node_card_height, parse_port_ref,
        port_anchor_for_style,
    },
    ui::geometry::{
        SurfaceKind, bezier_midpoint_arrow, card_outline_path, merged_corner_geometry,
        resolve_background_surface, signature_path, surface_kind,
    },
};
use ariadyne_foundation::{
    attributes::{attributes, merge},
    id::use_instance_id,
    motion::{MorphCategory, use_choreography, use_flow_press, use_morph},
    surface::{SurfaceRole, SurfaceStyle, render_surface_face, use_resolved_surface},
};
#[cfg(target_arch = "wasm32")]
use ariadyne_foundation::{hooks::try_set_if_changed, motion::browser::frame};
use ariadyne_primitives::ui::{
    Alert, AlertBody, AlertDescription, AlertTitle, AlertVariant, AnimatedIcon, Badge, BadgeSize,
    BadgeVariant, Button, ButtonGroup, ButtonGroupItem, ButtonSize, ButtonType, ButtonVariant,
    Card, CardContent, CardDescription, CardHeader, CardSize, CardTitle, CardVariant, CodeBlock,
    Collapsible, CollapsibleContent, CollapsibleTrigger, CopyButton, IconSize, Inline, Input,
    InputSize, Kbd, LayoutAlign, LayoutJustify, NativeSelect, NativeSelectOption,
    PatternBackground, PatternBackgroundVariant, Separator, Shape, ShapeName, Space, Stack,
    Textarea, Toolbar, ToolbarGroup, ToolbarToggle, icons,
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
    from_xy: (i32, i32),
    to_xy: (i32, i32),
    port_type_str: &'static str,
    path: String,
    arrow_transform: String,
    selected: bool,
    active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RenderedEdgeListItem {
    id: String,
    label: String,
    port_type_str: &'static str,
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
    shape: ShapeName,
    orbit_offset_y: i32,
    pending: bool,
    compatible: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RenderedNode {
    id: String,
    index_label: String,
    kind: NodeKind,
    kind_str: &'static str,
    kind_title: &'static str,
    shape: ShapeName,
    shape_path: String,
    card_height: i32,
    lobes: &'static str,
    asym: &'static str,
    label: String,
    x: i32,
    y: i32,
    selected: bool,
    dragging: bool,
    has_compatible_port: bool,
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

fn palette_shortcut(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Trigger => "1",
        NodeKind::Transform => "2",
        NodeKind::Condition => "3",
        NodeKind::Action => "4",
        NodeKind::Notify => "5",
    }
}

fn node_shape(kind: NodeKind) -> ShapeName {
    match kind {
        NodeKind::Trigger => ShapeName::Sunburst24,
        NodeKind::Transform => ShapeName::Cushion,
        NodeKind::Condition => ShapeName::CloverSoft,
        NodeKind::Action => ShapeName::SeedWing,
        NodeKind::Notify => ShapeName::Cloud3,
    }
}

const RESET_SURFACE_STYLE: &str = "--v-control-radius:var(--r-card);--v-cut-ss:0px;--v-cut-se:0px;--v-cut-ee:0px;--v-cut-es:0px;--v-corner-ss:0px;--v-corner-se:0px;--v-corner-ee:0px;--v-corner-es:0px;--v-surface-pad-start:0px;--v-surface-pad-end:0px;";

fn render_node_icon(kind: NodeKind, size: IconSize) -> Element {
    match kind {
        NodeKind::Trigger => rsx! { AnimatedIcon { icon: icons::ZAP, size } },
        NodeKind::Transform => rsx! { AnimatedIcon { icon: icons::LAYERS, size } },
        NodeKind::Condition => rsx! { AnimatedIcon { icon: icons::SPLIT, size } },
        NodeKind::Action => rsx! { AnimatedIcon { icon: icons::SEND, size } },
        NodeKind::Notify => rsx! { AnimatedIcon { icon: icons::BELL, size } },
    }
}

fn surface_corners_attr(surface: Option<SurfaceStyle>) -> &'static str {
    match surface_kind(surface) {
        SurfaceKind::Cut(_) => "cut",
        SurfaceKind::Square => "square",
        SurfaceKind::Soft(_) => "soft",
        SurfaceKind::Round(_) => "round",
    }
}

fn node_morph_profile(kind: NodeKind) -> (&'static str, &'static str) {
    match kind {
        NodeKind::Trigger => ("5", "0.22"),
        NodeKind::Transform => ("4", "0.14"),
        NodeKind::Condition => ("6", "0.26"),
        NodeKind::Action => ("5", "0.24"),
        NodeKind::Notify => ("7", "0.18"),
    }
}

fn port_shape(port_type: PortType) -> ShapeName {
    match port_type {
        PortType::TriggerEvent => ShapeName::Sunburst24,
        PortType::DataRecord => ShapeName::Cushion,
        PortType::DecisionBranch => ShapeName::CloverSoft,
        PortType::ActionResult => ShapeName::SeedWing,
    }
}

fn pattern_key(variant: PatternBackgroundVariant) -> &'static str {
    match variant {
        PatternBackgroundVariant::Dots => "dots",
        PatternBackgroundVariant::Contours => "contours",
        PatternBackgroundVariant::Pebbles => "pebbles",
        PatternBackgroundVariant::Grid => "grid",
        PatternBackgroundVariant::None => "none",
        _ => "dots",
    }
}

fn parse_pattern(raw: &str) -> PatternBackgroundVariant {
    match raw {
        "contours" => PatternBackgroundVariant::Contours,
        "pebbles" => PatternBackgroundVariant::Pebbles,
        "grid" => PatternBackgroundVariant::Grid,
        "none" => PatternBackgroundVariant::None,
        _ => PatternBackgroundVariant::Dots,
    }
}

const CANVAS_PATTERNS: &[(PatternBackgroundVariant, &str)] = &[
    (PatternBackgroundVariant::Dots, "Dots"),
    (PatternBackgroundVariant::Contours, "Contours"),
    (PatternBackgroundVariant::Pebbles, "Pebbles"),
    (PatternBackgroundVariant::Grid, "Grid"),
    (PatternBackgroundVariant::None, "None"),
];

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
    selected_node: &Option<String>,
    selected_edge: &Option<String>,
    node_style: NodeStyle,
    show_shape_token: bool,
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
        let Some(from_xy) = port_anchor_for_style(
            src,
            effective_node_xy(src, preview),
            &edge.from_port,
            node_style,
            show_shape_token,
        ) else {
            continue;
        };
        let Some(to_xy) = port_anchor_for_style(
            dst,
            effective_node_xy(dst, preview),
            &edge.to_port,
            node_style,
            show_shape_token,
        ) else {
            continue;
        };
        let port_type_str = src
            .port(&edge.from_port)
            .map(|spec| spec.port_type.as_str())
            .unwrap_or("data-record");
        let selected = selected_edge.as_deref() == Some(edge.id.as_str());
        let incident = selected_node
            .as_deref()
            .is_some_and(|id| edge.from_node == id || edge.to_node == id);
        let (mx, my, angle) = bezier_midpoint_arrow(from_xy, to_xy);
        rendered.push(RenderedEdge {
            id: edge.id.clone(),
            from: format!("{}:{}", edge.from_node, edge.from_port),
            to: format!("{}:{}", edge.to_node, edge.to_port),
            from_xy,
            to_xy,
            port_type_str,
            path: edge_bezier_path(from_xy, to_xy),
            arrow_transform: format!("translate({mx:.2} {my:.2}) rotate({angle:.2})"),
            selected,
            active: selected || incident,
        });
    }
    rendered
}

fn render_nodes(
    graph: &WorkflowGraph,
    preview: &Option<(String, i32, i32)>,
    dragging_node: Option<&str>,
    selected_node: &Option<String>,
    pending_port: &Option<(String, String)>,
) -> Vec<RenderedNode> {
    graph
        .nodes
        .iter()
        .enumerate()
        .map(|(idx, node)| {
            let (x, y) = effective_node_xy(node, preview);
            let (lobes, asym) = node_morph_profile(node.kind);
            let in_count = node.ports.iter().filter(|p| p.dir == PortDir::In).count() as i32;
            let out_count = node.ports.iter().filter(|p| p.dir == PortDir::Out).count() as i32;
            let mut in_row = 0_i32;
            let mut out_row = 0_i32;
            let mut inputs = Vec::new();
            let mut outputs = Vec::new();
            for port in &node.ports {
                let (row, count) = match port.dir {
                    PortDir::In => {
                        let r = in_row;
                        in_row += 1;
                        (r, in_count)
                    }
                    PortDir::Out => {
                        let r = out_row;
                        out_row += 1;
                        (r, out_count)
                    }
                };
                let orbit_offset_y = if count <= 1 {
                    0
                } else {
                    -15 + row * 30 / (count - 1).max(1)
                };
                let pending = port.dir == PortDir::Out
                    && pending_port
                        .as_ref()
                        .is_some_and(|(n, p)| n == &node.id && p == &port.id);
                let compatible = match (port.dir, pending_port) {
                    (PortDir::In, Some((src_node, src_port))) => Some(
                        graph
                            .validate_connection(src_node, src_port, &node.id, &port.id)
                            .is_ok(),
                    ),
                    _ => None,
                };
                let item = RenderedPort {
                    node_id: node.id.clone(),
                    node_label: node.label.clone(),
                    port_id: port.id.clone(),
                    label: port.label.clone(),
                    dir: port.dir,
                    port_type_str: port.port_type.as_str(),
                    port_type_label: port.port_type.label(),
                    shape: port_shape(port.port_type),
                    orbit_offset_y,
                    pending,
                    compatible,
                };
                match port.dir {
                    PortDir::In => inputs.push(item),
                    PortDir::Out => outputs.push(item),
                }
            }
            let has_compatible_port = inputs.iter().any(|p| p.compatible == Some(true));
            RenderedNode {
                id: node.id.clone(),
                index_label: format!("{:02}", idx + 1),
                kind: node.kind,
                kind_str: node.kind.as_str(),
                kind_title: node.kind.title(),
                shape: node_shape(node.kind),
                shape_path: signature_path(node.kind),
                card_height: node_card_height(node),
                lobes,
                asym,
                label: node.label.clone(),
                x,
                y,
                selected: selected_node.as_deref() == Some(node.id.as_str()),
                dragging: dragging_node == Some(node.id.as_str()),
                has_compatible_port,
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
        .map(|edge| {
            let port_type_str = graph
                .node(&edge.from_node)
                .and_then(|node| node.port(&edge.from_port))
                .map(|spec| spec.port_type.as_str())
                .unwrap_or("data-record");
            RenderedEdgeListItem {
                id: edge.id.clone(),
                label: format!(
                    "{}: {}:{} -> {}:{}",
                    edge.id, edge.from_node, edge.from_port, edge.to_node, edge.to_port
                ),
                port_type_str,
                selected: selected_edge.as_deref() == Some(edge.id.as_str()),
            }
        })
        .collect()
}

#[component]
fn WorkflowPortButton(
    port: RenderedPort,
    #[props(default = false)] orbit: bool,
    on_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let morph = use_morph(MorphCategory::Icons);
    let dir = port.dir;
    let is_out = dir == PortDir::Out;
    let dir_str = dir.as_str();
    let compat_attr = port.compatible.map(|ok| if ok { "true" } else { "false" });
    let state = if is_out && port.pending {
        "pending"
    } else if port.compatible == Some(true) {
        "compatible"
    } else if port.compatible == Some(false) {
        "incompatible"
    } else {
        "rest"
    };
    let mut class = String::from(if is_out {
        "v-node__port v-workflow__port is-out"
    } else {
        "v-node__port v-workflow__port is-in"
    });
    if orbit {
        class.push_str(" is-orbit");
    }
    if is_out && port.pending {
        class.push_str(" is-pending");
    } else if port.compatible == Some(true) {
        class.push_str(" is-compatible");
    } else if port.compatible == Some(false) {
        class.push_str(" is-incompatible");
    }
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
    let port_style = orbit.then(|| {
        let side = if is_out {
            "calc(50% + 48px)"
        } else {
            "calc(50% - 48px)"
        };
        format!("left:{side};top:{}px;", 54 + port.orbit_offset_y)
    });
    let node_id = port.node_id.clone();
    let port_id = port.port_id.clone();

    rsx! {
        button {
            r#type: "button",
            class: "{class}",
            style: port_style,
            "data-slot": "workflow-editor-port",
            "data-testid": "wf-ed-port-{port.node_id}-{port.port_id}",
            "data-node-id": "{port.node_id}",
            "data-port-id": "{port.port_id}",
            "data-port-dir": "{dir_str}",
            "data-port-type": "{port.port_type_str}",
            "data-compatible": compat_attr,
            "data-pending": (is_out && port.pending).then_some("true"),
            "data-state": "{state}",
            "data-morph": if orbit { "none" } else { "stroke" },
            "data-tier": (!orbit).then_some("tile"),
            "data-sw": (!orbit && (is_out && port.pending || port.compatible == Some(true))).then_some("2"),
            aria_pressed: if is_out {
                Some(if port.pending { "true" } else { "false" })
            } else {
                None
            },
            title: "{title}",
            aria_label: "{aria_label}",
            onmounted: morph,
            onpointerdown: move |ev: PointerEvent| ev.stop_propagation(),
            onclick: move |ev: MouseEvent| {
                ev.stop_propagation();
                on_activate.call((node_id.clone(), port_id.clone(), dir));
            },
            if orbit {
                span { class: "v-node__port-socket is-orbit", aria_hidden: "true" }
            } else {
                if !is_out {
                    span { class: "v-node__port-socket", aria_hidden: "true",
                        Shape { name: port.shape, class: "v-node__port-shape" }
                    }
                }
                span { class: "v-node__port-text", "{port.label}" }
                if is_out {
                    span { class: "v-node__port-socket", aria_hidden: "true",
                        Shape { name: port.shape, class: "v-node__port-shape" }
                    }
                }
            }
        }
    }
}

#[component]
fn WorkflowCaptionChip(
    port: RenderedPort,
    on_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let dir = port.dir;
    let is_out = dir == PortDir::Out;
    let compat_attr = port.compatible.map(|ok| if ok { "true" } else { "false" });
    let mut class = String::from("v-node__caption-chip");
    if is_out && port.pending {
        class.push_str(" is-pending");
    } else if port.compatible == Some(true) {
        class.push_str(" is-compatible");
    } else if port.compatible == Some(false) {
        class.push_str(" is-incompatible");
    }
    let node_id = port.node_id.clone();
    let port_id = port.port_id.clone();
    rsx! {
        button {
            r#type: "button",
            class: "{class}",
            "data-port-type": "{port.port_type_str}",
            "data-compatible": compat_attr,
            "data-pending": (is_out && port.pending).then_some("true"),
            onpointerdown: move |ev: PointerEvent| ev.stop_propagation(),
            onclick: move |ev: MouseEvent| {
                ev.stop_propagation();
                on_activate.call((node_id.clone(), port_id.clone(), dir));
            },
            if !is_out {
                span { aria_hidden: "true", "→" }
            }
            span { "{port.label}" }
            if is_out {
                span { aria_hidden: "true", "→" }
            }
        }
    }
}

#[component]
fn WorkflowNodeCard(
    uid: String,
    node: RenderedNode,
    effective_surface: Option<SurfaceStyle>,
    node_style: NodeStyle,
    show_shape_token: bool,
    background_shape: NodeBackgroundShape,
    on_pointer_down: EventHandler<(String, PointerEvent)>,
    on_select: EventHandler<String>,
    on_port_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let morph = use_morph(MorphCategory::Cards);
    let press = use_flow_press();
    let is_token_mode = node_style == NodeStyle::ShapeToken && show_shape_token;
    let is_merged_mode = node_style == NodeStyle::MergedCorner;
    let is_atelier_mode = node_style == NodeStyle::Atelier;
    let is_medallion_mode = node_style == NodeStyle::Medallion;
    let is_capsule_fallback = node_style == NodeStyle::ShapeToken && !show_shape_token;
    let has_cut_face = effective_surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let disables_morph = effective_surface.is_some_and(SurfaceStyle::disables_morph);
    let uses_custom_svg_shell = is_merged_mode || is_atelier_mode || is_token_mode;
    let allow_morph = !uses_custom_svg_shell && !has_cut_face && !disables_morph;
    let corners_attr = surface_corners_attr(effective_surface);
    let card_w = f64::from(NODE_WIDTH);
    let card_h = node.card_height;
    let card_h_f = f64::from(card_h);

    let shape_id = format!("{uid}-{}-shape", node.id);
    let piece_id = format!("{uid}-{}-piece", node.id);
    let glaze_id = format!("{uid}-{}-glaze", node.id);
    let outline_id = format!("{uid}-{}-outline", node.id);
    let clip_id = format!("{uid}-{}-clip", node.id);

    let mut class = String::from("v-node v-workflow__node");
    if is_merged_mode {
        class.push_str(" is-merged");
    } else if is_token_mode {
        class.push_str(" is-token-node");
    } else if is_atelier_mode {
        class.push_str(" is-atelier");
    } else {
        class.push_str(" is-medallion");
    }
    if show_shape_token {
        class.push_str(" has-token");
    } else {
        class.push_str(" no-token");
    }
    if node.selected {
        class.push_str(" is-selected");
    }
    if node.dragging {
        class.push_str(" is-dragging");
    }
    if node.has_compatible_port {
        class.push_str(" is-connect-target");
    }
    let surface_inline_style = effective_surface.map_or_else(
        || RESET_SURFACE_STYLE.to_string(),
        SurfaceStyle::inline_style,
    );
    let node_inline_style = if is_token_mode {
        format!(
            "left:{}px;top:{}px;width:{NODE_WIDTH}px;height:auto;{surface_inline_style}",
            node.x, node.y
        )
    } else {
        format!(
            "left:{}px;top:{}px;width:{NODE_WIDTH}px;height:{card_h}px;{surface_inline_style}",
            node.x, node.y
        )
    };
    let selected_str = if node.selected { "true" } else { "false" };
    let dragging_str = if node.dragging { "true" } else { "false" };
    let node_state = if node.dragging {
        "dragging"
    } else if node.selected {
        "selected"
    } else {
        "rest"
    };
    let show_token_str = if show_shape_token { "true" } else { "false" };
    let drag_id = node.id.clone();
    let select_id = node.id.clone();
    let merged_geo = (is_merged_mode && show_shape_token)
        .then(|| merged_corner_geometry(node.kind, effective_surface));
    let merged_body_path = is_merged_mode
        .then(|| card_outline_path(card_w, card_h_f, effective_surface, show_shape_token));
    let atelier_body_path =
        is_atelier_mode.then(|| card_outline_path(card_w, card_h_f, effective_surface, false));
    let caption_style = is_token_mode.then(|| surface_inline_style.clone());

    rsx! {
        div {
            class: "{class}",
            "data-slot": "workflow-editor-node",
            "data-testid": "wf-ed-node-{node.id}",
            "data-node-id": "{node.id}",
            "data-node-index": "{node.index_label}",
            "data-node-kind": "{node.kind_str}",
            "data-node-style": "{node_style.as_str()}",
            "data-show-shape-token": "{show_token_str}",
            "data-bg-shape": "{background_shape.as_str()}",
            "data-surface-role": effective_surface.map(|_| SurfaceRole::Panel.as_str()),
            "data-surface-corners": "{corners_attr}",
            "data-surface-cut": has_cut_face.then_some("true"),
            "data-stable-hit": disables_morph.then_some(""),
            "data-selected": "{selected_str}",
            "data-dragging": "{dragging_str}",
            "data-has-compatible-port": node.has_compatible_port.then_some("true"),
            "data-state": "{node_state}",
            "data-morph": if allow_morph { "both" } else { "none" },
            "data-tier": allow_morph.then_some("card"),
            "data-r": allow_morph.then_some("css"),
            "data-sw": (allow_morph && node.selected).then_some("2.5"),
            "data-lobes": allow_morph.then_some(node.lobes),
            "data-asym": allow_morph.then_some(node.asym),
            "data-x": "{node.x}",
            "data-y": "{node.y}",
            style: "{node_inline_style}",
            onmounted: move |event: MountedEvent| {
                morph.call(event.clone());
                press.call(event);
            },
            onpointerdown: move |ev: PointerEvent| on_pointer_down.call((drag_id.clone(), ev)),

            if is_merged_mode {
                svg {
                    class: "v-node__shell",
                    width: "{NODE_WIDTH}",
                    height: "{card_h}",
                    view_box: "0 0 {NODE_WIDTH} {card_h}",
                    "aria-hidden": "true",
                    "focusable": "false",
                    defs {
                        if show_shape_token {
                            path { id: "{shape_id}", d: "{node.shape_path}" }
                        }
                        g { id: "{piece_id}",
                            if let Some(body_d) = &merged_body_path {
                                path { class: "v-node__union-body", d: "{body_d}" }
                            }
                            if let Some(geo) = &merged_geo {
                                r#use {
                                    href: "#{shape_id}",
                                    transform: "translate({geo.cx:.2} {geo.cy:.2}) scale({geo.outer_scale:.4}) translate(-50 -50)",
                                    stroke: "currentColor",
                                    stroke_width: format!("calc(var(--wf-rim-w) + {:.3}px)", geo.collar_extra_stroke),
                                    stroke_linejoin: "round",
                                }
                                path { class: "v-node__union-join", d: "{geo.top_join}" }
                                path { class: "v-node__union-join", d: "{geo.left_join}" }
                            }
                        }
                        if show_shape_token {
                            linearGradient { id: "{glaze_id}", x1: "0%", y1: "0%", x2: "20%", y2: "100%",
                                stop { offset: "0%", stop_color: "#ffffff", stop_opacity: "0.42" }
                                stop { offset: "48%", stop_color: "#ffffff", stop_opacity: "0" }
                                stop { offset: "100%", stop_color: "var(--wf-pigment-deep)", stop_opacity: "0.44" }
                            }
                        }
                    }
                    g {
                        class: "v-node__union-edge",
                        stroke: "currentColor",
                        stroke_width: "var(--wf-rim-w)",
                        stroke_linejoin: "round",
                        fill: "var(--v-paper)",
                        r#use { href: "#{piece_id}" }
                    }
                    r#use {
                        class: "v-node__union-fill",
                        href: "#{piece_id}",
                        fill: "var(--v-paper)",
                        color: "var(--v-paper)",
                        style: "--wf-rim-w:0px",
                    }
                    if let Some(geo) = &merged_geo {
                        g {
                            class: "v-node__inlay",
                            transform: "translate({geo.cx:.2} {geo.cy:.2}) scale({geo.inlay_scale:.4}) translate(-50 -50)",
                            r#use { href: "#{shape_id}", fill: "var(--wf-pigment)" }
                            r#use { href: "#{shape_id}", fill: "url(#{glaze_id})" }
                        }
                    }
                }
                if let Some(geo) = &merged_geo {
                    span {
                        class: "v-node__token-icon is-merged",
                        style: "left:{geo.cx:.1}px;top:{geo.cy:.1}px;",
                        aria_hidden: "true",
                        {render_node_icon(node.kind, IconSize::Default)}
                    }
                }
            } else if is_atelier_mode {
                svg {
                    class: "v-node__atelier-stock",
                    width: "{NODE_WIDTH}",
                    height: "{card_h}",
                    view_box: "0 0 {NODE_WIDTH} {card_h}",
                    "aria-hidden": "true",
                    "focusable": "false",
                    defs {
                        if let Some(body_d) = &atelier_body_path {
                            path { id: "{outline_id}", d: "{body_d}" }
                        }
                        clipPath { id: "{clip_id}",
                            r#use { href: "#{outline_id}" }
                        }
                        if show_shape_token {
                            path { id: "{shape_id}", d: "{node.shape_path}" }
                        }
                    }
                    r#use { class: "v-node__atelier-echo", href: "#{outline_id}", x: "5", y: "6" }
                    r#use { class: "v-node__atelier-face", href: "#{outline_id}" }
                    if show_shape_token {
                        g { clip_path: "url(#{clip_id})",
                            g { transform: "translate({NODE_WIDTH + 10} 58)",
                                for (j, scale) in [1.9_f64, 1.62, 1.34, 1.06, 0.78].into_iter().enumerate() {
                                    r#use {
                                        class: "v-node__atelier-wash",
                                        href: "#{shape_id}",
                                        transform: "scale({scale:.2}) translate(-50 -50)",
                                        style: if j == 0 { "fill:var(--wf-pigment-soft);" } else { "fill:none;" },
                                    }
                                }
                            }
                        }
                    }
                }
                if show_shape_token {
                    div { class: "v-node__wax-seal", aria_hidden: "true",
                        svg {
                            class: "v-node__seal-svg",
                            view_box: "0 0 100 100",
                            "focusable": "false",
                            path {
                                d: "{node.shape_path}",
                                fill: "var(--wf-pigment-deep)",
                                stroke: "var(--wf-pigment-deep)",
                                stroke_width: "2",
                                transform: "translate(1.5 3.5)",
                            }
                            path {
                                d: "{node.shape_path}",
                                fill: "var(--wf-pigment)",
                                stroke: "color-mix(in oklab, var(--wf-pigment-deep) 74%, var(--v-ink))",
                                stroke_width: "1.5",
                            }
                            path {
                                d: "{node.shape_path}",
                                fill: "none",
                                stroke: "#ffffff",
                                stroke_opacity: "0.52",
                                stroke_width: "1.4",
                                transform: "translate(5 5) scale(0.9)",
                            }
                        }
                        span { class: "v-node__token-icon is-seal",
                            {render_node_icon(node.kind, IconSize::Default)}
                        }
                    }
                }
            } else if is_token_mode {
                div { class: "v-node__token-head",
                    svg {
                        class: "v-node__token-svg",
                        view_box: "0 0 100 100",
                        "aria-hidden": "true",
                        "focusable": "false",
                        defs {
                            path { id: "{shape_id}", d: "{node.shape_path}" }
                            linearGradient { id: "{glaze_id}", x1: "18%", y1: "0%", x2: "68%", y2: "100%",
                                stop { offset: "0%", stop_color: "#ffffff", stop_opacity: "0.38" }
                                stop { offset: "48%", stop_color: "#ffffff", stop_opacity: "0" }
                                stop { offset: "100%", stop_color: "var(--wf-pigment-deep)", stop_opacity: "0.46" }
                            }
                        }
                        r#use { class: "v-node__token-echo", href: "#{shape_id}" }
                        g { class: "v-node__token-sculpture", stroke_linejoin: "round",
                            r#use {
                                href: "#{shape_id}",
                                transform: "translate(2 4)",
                                fill: "var(--wf-pigment-deep)",
                                stroke: "var(--wf-rim-ink)",
                                stroke_width: "1.4",
                            }
                            r#use {
                                href: "#{shape_id}",
                                fill: "var(--wf-pigment)",
                                stroke: "var(--wf-rim-ink)",
                                stroke_width: "1.4",
                            }
                            r#use { href: "#{shape_id}", fill: "url(#{glaze_id})" }
                        }
                    }
                    span { class: "v-node__token-icon is-sculpted", aria_hidden: "true",
                        {render_node_icon(node.kind, IconSize::Lg)}
                    }
                    for port in node.inputs.clone() {
                        WorkflowPortButton {
                            key: "orb-{port.node_id}-{port.port_id}",
                            port,
                            orbit: true,
                            on_activate: on_port_activate,
                        }
                    }
                    for port in node.outputs.clone() {
                        WorkflowPortButton {
                            key: "orb-{port.node_id}-{port.port_id}",
                            port,
                            orbit: true,
                            on_activate: on_port_activate,
                        }
                    }
                }
            } else {
                {render_surface_face(has_cut_face)}
                if is_medallion_mode && show_shape_token {
                    div { class: "v-node__medallion", aria_hidden: "true",
                        svg {
                            class: "v-node__medallion-svg",
                            view_box: "0 0 100 100",
                            "focusable": "false",
                            defs {
                                linearGradient { id: "{glaze_id}", x1: "0%", y1: "0%", x2: "25%", y2: "100%",
                                    stop { offset: "0%", stop_color: "#ffffff", stop_opacity: "0.42" }
                                    stop { offset: "50%", stop_color: "#ffffff", stop_opacity: "0" }
                                    stop { offset: "100%", stop_color: "var(--wf-pigment-deep)", stop_opacity: "0.44" }
                                }
                            }
                            path {
                                d: "{node.shape_path}",
                                fill: "var(--wf-pigment-deep)",
                                transform: "translate(1.5 3.5)",
                            }
                            path { d: "{node.shape_path}", fill: "var(--wf-pigment)" }
                            path { d: "{node.shape_path}", fill: "url(#{glaze_id})" }
                        }
                        span { class: "v-node__token-icon is-medallion",
                            {render_node_icon(node.kind, IconSize::Default)}
                        }
                    }
                }
            }

            if is_token_mode {
                div {
                    class: "v-node__caption",
                    "data-surface-role": effective_surface.map(|_| SurfaceRole::Panel.as_str()),
                    "data-surface-corners": "{corners_attr}",
                    "data-surface-cut": has_cut_face.then_some("true"),
                    style: caption_style,
                    {render_surface_face(has_cut_face)}
                    div { class: "v-node__header", "data-part": "header",
                        button {
                            r#type: "button",
                            class: "v-node__select",
                            "data-part": "select",
                            aria_pressed: "{selected_str}",
                            onclick: move |_| on_select.call(select_id.clone()),
                            span { class: "v-node__heading",
                                span { class: "v-node__kind",
                                    span { class: "v-node__index", "{node.index_label}" }
                                    span { class: "v-node__dash", aria_hidden: "true" }
                                    "{node.kind_title}"
                                }
                                span { class: "v-node__label", "{node.label}" }
                            }
                        }
                    }
                    div { class: "v-node__caption-ports",
                        for port in node.inputs {
                            WorkflowCaptionChip {
                                key: "chip-{port.node_id}-{port.port_id}",
                                port,
                                on_activate: on_port_activate,
                            }
                        }
                        for port in node.outputs {
                            WorkflowCaptionChip {
                                key: "chip-{port.node_id}-{port.port_id}",
                                port,
                                on_activate: on_port_activate,
                            }
                        }
                    }
                }
            } else {
                div { class: "v-node__header", "data-part": "header",
                    button {
                        r#type: "button",
                        class: "v-node__select",
                        "data-part": "select",
                        aria_pressed: "{selected_str}",
                        onclick: move |_| on_select.call(select_id.clone()),
                        if !show_shape_token || is_capsule_fallback {
                            span { class: "v-node__inline-badge", aria_hidden: "true",
                                {render_node_icon(node.kind, IconSize::Sm)}
                            }
                        }
                        span { class: "v-node__heading",
                            span { class: "v-node__kind",
                                span { class: "v-node__index", "{node.index_label}" }
                                span { class: "v-node__dash", aria_hidden: "true" }
                                "{node.kind_title}"
                            }
                            span { class: "v-node__label", "{node.label}" }
                        }
                    }
                }
                div { class: "v-node__ports",
                    div { class: "v-node__port-col is-in",
                        for port in node.inputs {
                            WorkflowPortButton {
                                key: "{port.node_id}-{port.port_id}",
                                port,
                                on_activate: on_port_activate,
                            }
                        }
                    }
                    div { class: "v-node__port-col is-out",
                        for port in node.outputs {
                            WorkflowPortButton {
                                key: "{port.node_id}-{port.port_id}",
                                port,
                                on_activate: on_port_activate,
                            }
                        }
                    }
                }
                p { class: "v-node__meta", "{node.id} · ({node.x}, {node.y})" }
            }
        }
    }
}

#[component]
fn EdgeListItemButton(item: RenderedEdgeListItem, on_select: EventHandler<String>) -> Element {
    let selected_str = if item.selected { "true" } else { "false" };
    let eid = item.id.clone();

    rsx! {
        li { class: "v-workflow__edge-item",
            Button {
                r#type: ButtonType::Button,
                size: ButtonSize::Sm,
                variant: if item.selected { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                full_width: true,
                class: "v-workflow__edge-btn",
                "data-testid": "wf-ed-edge-btn-{item.id}",
                "data-port-type": "{item.port_type_str}",
                "data-selected": "{selected_str}",
                aria_pressed: "{selected_str}",
                onclick: move |_| on_select.call(eid.clone()),
                span { class: "v-workflow__edge-dot", "data-port-type": "{item.port_type_str}", aria_hidden: "true" }
                AnimatedIcon { icon: icons::LINK_2, size: IconSize::Sm }
                span { class: "v-workflow__edge-label", "{item.label}" }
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

/// Interactive Ariadyne Living Graph workflow editor with shaped morphing nodes, magnetic typed
/// ports, layered organic pigment splines, DAG cycle detection, bounded undo/redo, and strict
/// versioned JSON snapshots.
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
    /// Override the enclosing scope's surface geometry for nodes.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Initial node visual architecture (`MergedCorner` by default; switchable live in the toolbar).
    #[props(default)]
    initial_node_style: NodeStyle,
    /// Whether nodes initially display their signature shape token (`true` by default).
    #[props(default = true)]
    initial_show_shape_token: bool,
    /// Initial card/background corner geometry (`Theme` inherits the enclosing `ThemeScope`).
    #[props(default)]
    initial_background_shape: NodeBackgroundShape,
    /// Initial canvas backdrop pattern (`Dots` by default).
    #[props(default = PatternBackgroundVariant::Dots)]
    initial_canvas_pattern: PatternBackgroundVariant,
    /// Accessible label for the interactive graph canvas region.
    #[props(into, default)]
    aria_label: Option<String>,
    /// Additional CSS classes appended to the root `.v-workflow` container.
    #[props(into, default)]
    class: String,
    /// Additional HTML attributes and event handlers forwarded to the root container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let uid = use_instance_id("wf-ed");
    let resolved_surface = use_resolved_surface(surface, None, SurfaceRole::Panel);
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
    let mut canvas_pattern = use_signal(|| initial_canvas_pattern);
    let mut node_style = use_signal(|| initial_node_style);
    let mut show_shape_token = use_signal(|| initial_show_shape_token);
    let mut background_shape = use_signal(|| initial_background_shape);
    let mut inspector_open = use_signal(|| true);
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
        "Ready. Drag shaped nodes, click an output port to magnetize compatible inputs, or use keys 1–5."
            .to_string()
    });
    let mut drag_session = use_signal(|| None::<DragSession>);
    let drag_preview = use_signal(|| None::<(String, i32, i32)>);
    let dragging_node = use_memo(move || drag_session.read().as_ref().map(|s| s.node_id.clone()));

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
                        "Output port {node_id}:{port_id} armed. Highlighted input ports are compatible."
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
                            "Output port {node_id}:{} armed. Highlighted input ports are compatible.",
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
    let current_pattern = canvas_pattern();
    let current_node_style = node_style();
    let current_show_token = show_shape_token();
    let current_bg_shape = background_shape();
    let effective_surface = resolve_background_surface(current_bg_shape, resolved_surface);
    let current_inspector_open = inspector_open();
    let current_snapshot_text = snapshot_draft();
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

    let header_title = title.unwrap_or_else(|| "Living Graph Studio".to_string());
    let header_subtitle = subtitle.unwrap_or_else(|| {
        "Shape-driven automation graphs with organic morph physics, magnetic typed ports, layered pigment splines, bounded undo/redo, and strict versioned JSON snapshots.".to_string()
    });
    let canvas_aria_label = aria_label.unwrap_or_else(|| {
        "Workflow graph canvas. Use [ and ] to select nodes, arrow keys to nudge, C to connect, E to edit label, Delete to remove.".to_string()
    });
    let root_class = if class.trim().is_empty() {
        "v-workflow".to_string()
    } else {
        format!("v-workflow {}", class.trim())
    };
    let workspace_class = if current_inspector_open {
        "v-workflow__workspace"
    } else {
        "v-workflow__workspace is-inspector-closed"
    };
    let base = attributes!(div {
        class: root_class,
        "data-slot": "workflow-editor",
        onkeydown: handle_keydown,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            if show_header {
                header { class: "v-workflow__header",
                    Stack { gap: Space::Sm,
                        Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                                "Living Graph"
                            }
                            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm,
                                "Data-only · Snapshot v{WORKFLOW_SNAPSHOT_VERSION}"
                            }
                        }
                        h1 { class: "v-workflow__title", "{header_title}" }
                        p { class: "v-workflow__subtitle", "{header_subtitle}" }
                    }
                    div {
                        class: "v-workflow__metrics",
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

            // Studio palette & action toolbar
            Toolbar {
                class: "v-workflow__toolbar",
                aria_label: "Workflow palette and studio actions",
                ToolbarGroup { class: "v-workflow__palette", aria_label: "Add shaped node",
                    for kind in NodeKind::ALL {
                        Button {
                            key: "{kind.as_str()}",
                            class: "v-workflow__palette-btn",
                            "data-testid": "{palette_testid(kind)}",
                            "data-node-kind": "{kind.as_str()}",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| add_node_action.call(kind),
                            span { class: "v-workflow__palette-emblem", "data-node-kind": "{kind.as_str()}", aria_hidden: "true",
                                Shape { name: node_shape(kind), class: "v-workflow__palette-shape" }
                            }
                            span { "{kind.title()}" }
                            Kbd { "{palette_shortcut(kind)}" }
                        }
                    }
                }
                ToolbarGroup { aria_label: "Edit history",
                    Button {
                        "data-testid": "wf-ed-undo",
                        r#type: ButtonType::Button,
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: !can_undo,
                        onclick: move |_| undo_action.call(()),
                        AnimatedIcon { icon: icons::UNDO_2, size: IconSize::Sm }
                        "Undo"
                    }
                    Button {
                        "data-testid": "wf-ed-redo",
                        r#type: ButtonType::Button,
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        disabled: !can_redo,
                        onclick: move |_| redo_action.call(()),
                        AnimatedIcon { icon: icons::REDO_2, size: IconSize::Sm }
                        "Redo"
                    }
                    Button {
                        "data-testid": "wf-ed-delete",
                        r#type: ButtonType::Button,
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Danger,
                        disabled: !has_selection,
                        onclick: move |_| delete_selected.call(()),
                        AnimatedIcon { icon: icons::TRASH_2, size: IconSize::Sm }
                        "Delete selected"
                    }
                    Button {
                        "data-testid": "wf-ed-reset",
                        r#type: ButtonType::Button,
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| reset_action.call(()),
                        AnimatedIcon { icon: icons::ROTATE_CCW, size: IconSize::Sm }
                        "Reset"
                    }
                }
                ToolbarGroup { aria_label: "Node style, tokens, and canvas background",
                    ButtonGroup {
                        class: "v-workflow__style-group",
                        "data-testid": "wf-ed-node-style",
                        aria_label: "Node style",
                        value: Some(current_node_style.as_str().to_string()),
                        on_value_change: move |next: Option<String>| {
                            if let Some(parsed) = next.as_deref().and_then(NodeStyle::parse) {
                                node_style.set(parsed);
                            }
                        },
                        for style_opt in NodeStyle::ALL {
                            ButtonGroupItem {
                                key: "{style_opt.as_str()}",
                                "data-testid": "wf-ed-style-{style_opt.as_str()}",
                                value: style_opt.as_str(),
                                "{style_opt.label()}"
                            }
                        }
                    }
                    ToolbarToggle {
                        class: "v-workflow__token-toggle",
                        "data-testid": "wf-ed-toggle-shape-token",
                        pressed: show_shape_token,
                        on_pressed_change: move |next: bool| show_shape_token.set(next),
                        AnimatedIcon { icon: icons::SHAPES, size: IconSize::Sm }
                        "Shape token"
                    }
                    ButtonGroup {
                        class: "v-workflow__bg-shape-group",
                        "data-testid": "wf-ed-bg-shape",
                        aria_label: "Background shape",
                        value: Some(current_bg_shape.as_str().to_string()),
                        on_value_change: move |next: Option<String>| {
                            if let Some(parsed) =
                                next.as_deref().and_then(NodeBackgroundShape::parse)
                            {
                                background_shape.set(parsed);
                            }
                        },
                        for bg in NodeBackgroundShape::ALL {
                            ButtonGroupItem {
                                key: "{bg.as_str()}",
                                "data-testid": "wf-ed-bg-{bg.as_str()}",
                                value: bg.as_str(),
                                "{bg.label()}"
                            }
                        }
                    }
                    ButtonGroup {
                        class: "v-workflow__pattern-group",
                        "data-testid": "wf-ed-canvas-pattern",
                        aria_label: "Canvas pattern",
                        value: Some(pattern_key(current_pattern).to_string()),
                        on_value_change: move |next: Option<String>| {
                            if let Some(val) = next {
                                canvas_pattern.set(parse_pattern(&val));
                            }
                        },
                        for (variant, label) in CANVAS_PATTERNS {
                            ButtonGroupItem {
                                key: "{label}",
                                value: pattern_key(*variant),
                                "{label}"
                            }
                        }
                    }
                    ToolbarToggle {
                        class: "v-workflow__inspector-toggle",
                        "data-testid": "wf-ed-inspector-toggle",
                        pressed: inspector_open,
                        on_pressed_change: move |next: bool| inspector_open.set(next),
                        AnimatedIcon {
                            icon: if current_inspector_open {
                                icons::PANEL_RIGHT_CLOSE
                            } else {
                                icons::PANEL_RIGHT_OPEN
                            },
                            size: IconSize::Sm,
                        }
                        "Inspector"
                    }
                }
                if show_snapshot_panel {
                    ToolbarGroup { aria_label: "JSON snapshot",
                        Button {
                            "data-testid": "wf-ed-snapshot-export",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| export_snapshot.call(()),
                            AnimatedIcon { icon: icons::DOWNLOAD, size: IconSize::Sm }
                            "Export JSON"
                        }
                        Button {
                            "data-testid": "wf-ed-snapshot-load",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Accent,
                            onclick: move |_| load_snapshot.call(()),
                            AnimatedIcon { icon: icons::UPLOAD, size: IconSize::Sm }
                            "Load JSON"
                        }
                        Button {
                            "data-testid": "wf-ed-snapshot-invalid",
                            r#type: ButtonType::Button,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| load_invalid_sample.call(()),
                            AnimatedIcon { icon: icons::ALERT_TRIANGLE, size: IconSize::Sm }
                            "Test Invalid"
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
                class: "v-workflow__status",
                "data-testid": "wf-ed-live-status",
                role: "status",
                aria_live: "polite",
                AnimatedIcon { icon: icons::SPARKLES, size: IconSize::Sm }
                span { "{live_status}" }
            }

            // Workspace: recessed canvas + collapsible inspector
            div { class: "{workspace_class}",
                WorkflowCanvas {
                    uid: uid.clone(),
                    graph,
                    drag_preview,
                    dragging_node,
                    selected_node,
                    selected_edge,
                    pending_port,
                    canvas_pattern: current_pattern,
                    effective_surface,
                    node_style: current_node_style,
                    show_shape_token: current_show_token,
                    background_shape: current_bg_shape,
                    canvas_aria_label,
                    on_pointer_down: on_node_pointer_down,
                    on_select: on_node_select,
                    on_port_activate,
                }

                if current_inspector_open {
                    aside { class: "v-inspector v-workflow__inspector", aria_label: "Node inspector and connections",
                        // Inspector card
                        Card { variant: CardVariant::Default, size: CardSize::Sm, class: "v-workflow__panel",
                            CardHeader { class: "v-workflow__panel-head",
                                Stack { gap: Space::Xs, style: "width:100%",
                                    Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Sm,
                                        CardTitle { "Inspector" }
                                        if let Some(node) = inspector_node {
                                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "{node.kind.title()}" }
                                        }
                                    }
                                    CardDescription {
                                        if let Some(node) = inspector_node {
                                            "Editing {node.id} · ({node.x}, {node.y})"
                                        } else {
                                            "Select a shaped node to edit its label and description."
                                        }
                                    }
                                }
                            }
                            CardContent {
                                Stack { gap: Space::Sm,
                                    Stack { gap: Space::Xs,
                                        label { r#for: "{label_input_id}", class: "v-workflow__field-label", "Label" }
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
                                        label { r#for: "{desc_input_id}", class: "v-workflow__field-label", "Description" }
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
                        Card { variant: CardVariant::Default, size: CardSize::Sm, class: "v-workflow__panel",
                            CardHeader { class: "v-workflow__panel-head",
                                Stack { gap: Space::Xs, style: "width:100%",
                                    CardTitle { "Connect ports" }
                                    CardDescription { "Keyboard-accessible typed edge builder." }
                                }
                            }
                            CardContent {
                                Stack { gap: Space::Sm,
                                    Stack { gap: Space::Xs,
                                        label { r#for: "{connect_src_id}", class: "v-workflow__field-label", "Source (out)" }
                                        NativeSelect {
                                            id: "{connect_src_id}",
                                            class: "v-workflow__select",
                                            "data-testid": "wf-ed-connect-source",
                                            value: "{current_src}",
                                            onchange: move |ev: FormEvent| connect_source.set(ev.value()),
                                            for opt in source_options {
                                                NativeSelectOption {
                                                    key: "{opt.value}",
                                                    value: "{opt.value}",
                                                    selected: current_src == opt.value,
                                                    "{opt.text}"
                                                }
                                            }
                                        }
                                    }
                                    Stack { gap: Space::Xs,
                                        label { r#for: "{connect_dst_id}", class: "v-workflow__field-label", "Target (in)" }
                                        NativeSelect {
                                            id: "{connect_dst_id}",
                                            class: "v-workflow__select",
                                            "data-testid": "wf-ed-connect-target",
                                            value: "{current_dst}",
                                            onchange: move |ev: FormEvent| connect_target.set(ev.value()),
                                            for opt in target_options {
                                                NativeSelectOption {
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
                                        AnimatedIcon { icon: icons::LINK_2, size: IconSize::Sm }
                                        "Connect edge"
                                    }
                                }
                            }
                        }

                        // Accessible edge list
                        Card { variant: CardVariant::Default, size: CardSize::Sm, class: "v-workflow__panel",
                            CardHeader { class: "v-workflow__panel-head",
                                Stack { gap: Space::Xs, style: "width:100%",
                                    CardTitle { "Edges ({edge_count})" }
                                    CardDescription { "Select an edge to highlight or delete." }
                                }
                            }
                            CardContent {
                                if current_graph.edges.is_empty() {
                                    p { class: "v-workflow__empty", "No edges yet." }
                                } else {
                                    ul { class: "v-workflow__edge-list",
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
            }

            if show_snapshot_panel {
                Separator { decorative: true }

                // Snapshot JSON panel
                Card { variant: CardVariant::Default, size: CardSize::Sm, class: "v-workflow__panel",
                    CardHeader { class: "v-workflow__panel-head",
                        Stack { gap: Space::Xs, style: "width:100%",
                            Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Sm, wrap: true,
                                CardTitle { "Versioned snapshot JSON" }
                                Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true,
                                    Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "schema v{WORKFLOW_SNAPSHOT_VERSION}" }
                                    CopyButton {
                                        code: current_snapshot_text.clone(),
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        "Copy JSON"
                                    }
                                }
                            }
                            CardDescription { "Malformed JSON, unsupported versions, duplicate IDs, dangling endpoints, type mismatches, and cycles are rejected without altering the current graph." }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Sm,
                            label { r#for: "{snapshot_input_id}", class: "v-workflow__field-label", "Snapshot payload" }
                            Textarea {
                                id: "{snapshot_input_id}",
                                class: "v-workflow__snapshot-textarea",
                                "data-testid": "wf-ed-snapshot-json",
                                rows: "8",
                                "spellcheck": "false",
                                value: snapshot_draft,
                                oninput: move |ev: FormEvent| snapshot_draft.set(ev.value()),
                            }
                            Collapsible { default_open: false, class: "v-workflow__snapshot-preview",
                                CollapsibleTrigger { class: "v-workflow__snapshot-preview-trigger",
                                    AnimatedIcon { icon: icons::CODE, size: IconSize::Sm }
                                    span { "Formatted snapshot preview" }
                                }
                                CollapsibleContent {
                                    CodeBlock {
                                        title: "snapshot.json".to_string(),
                                        language: "json".to_string(),
                                        code: current_snapshot_text,
                                        wrap: true,
                                    }
                                }
                            }
                            p { class: "v-workflow__shortcuts",
                                "Shortcuts (when focus is outside text fields): 1–5 add nodes · [ / ] select · Arrows move (Shift for 48px) · C arm port · E edit label · Delete remove · Ctrl/Cmd+Z undo · Ctrl/Cmd+Shift+Z or Ctrl+Y redo · Esc clear."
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
    uid: String,
    graph: Signal<WorkflowGraph>,
    drag_preview: Signal<Option<(String, i32, i32)>>,
    dragging_node: Memo<Option<String>>,
    selected_node: Signal<Option<String>>,
    selected_edge: Signal<Option<String>>,
    pending_port: Signal<Option<(String, String)>>,
    canvas_pattern: PatternBackgroundVariant,
    effective_surface: Option<SurfaceStyle>,
    node_style: NodeStyle,
    show_shape_token: bool,
    background_shape: NodeBackgroundShape,
    canvas_aria_label: String,
    on_pointer_down: EventHandler<(String, PointerEvent)>,
    on_select: EventHandler<String>,
    on_port_activate: EventHandler<(String, String, PortDir)>,
) -> Element {
    let quiet = use_choreography()().quiet;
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
    let current_dragging = dragging_node();
    let current_selected_node = selected_node();
    let current_selected_edge = selected_edge();
    let current_pending = pending_port();
    let rendered_edges = render_edges(
        &current_graph,
        &current_index,
        &current_preview,
        &current_selected_node,
        &current_selected_edge,
        node_style,
        show_shape_token,
    );
    let rendered_nodes = render_nodes(
        &current_graph,
        &current_preview,
        current_dragging.as_deref(),
        &current_selected_node,
        &current_pending,
    );
    drop(current_index);
    drop(current_graph);

    let show_token_str = if show_shape_token { "true" } else { "false" };

    rsx! {
        div {
            class: "v-workflow__canvas",
            "data-slot": "workflow-editor-canvas",
            "data-testid": "wf-ed-canvas",
            "data-node-style": "{node_style.as_str()}",
            "data-show-shape-token": "{show_token_str}",
            "data-bg-shape": "{background_shape.as_str()}",
            "data-canvas-pattern": "{pattern_key(canvas_pattern)}",
            "data-motion-quiet": if quiet { "true" } else { "false" },
            "data-connecting": if current_pending.is_some() { "true" } else { "false" },
            tabindex: "0",
            role: "region",
            aria_label: "{canvas_aria_label}",
            PatternBackground {
                variant: canvas_pattern,
                spacing: 28.0,
                opacity: 0.16,
                class: "v-workflow__pattern",
            }
            div {
                class: "v-workflow__stage",
                style: "width:{CANVAS_WIDTH}px;height:{CANVAS_HEIGHT}px;",
                svg {
                    class: "v-workflow__edges",
                    width: "{CANVAS_WIDTH}",
                    height: "{CANVAS_HEIGHT}",
                    view_box: "0 0 {CANVAS_WIDTH} {CANVAS_HEIGHT}",
                    "aria-hidden": "true",
                    "focusable": "false",
                    for edge in rendered_edges {
                        g {
                            key: "{edge.id}",
                            class: "v-workflow__edge-group",
                            "data-port-type": "{edge.port_type_str}",
                            "data-selected": if edge.selected { "true" } else { "false" },
                            "data-active": if edge.active { "true" } else { "false" },
                            path { class: "v-workflow__edge-halo", d: "{edge.path}" }
                            path { class: "v-workflow__edge-cord", d: "{edge.path}" }
                            path {
                                class: if edge.selected {
                                    "v-workflow__edge is-selected"
                                } else {
                                    "v-workflow__edge"
                                },
                                "data-slot": "workflow-editor-edge",
                                "data-edge-id": "{edge.id}",
                                "data-from": "{edge.from}",
                                "data-to": "{edge.to}",
                                "data-port-type": "{edge.port_type_str}",
                                d: "{edge.path}",
                            }
                            if !quiet {
                                path {
                                    class: "v-workflow__edge-flow",
                                    d: "{edge.path}",
                                }
                            }
                            path {
                                class: "v-workflow__edge-arrow",
                                d: "M-3 -4.5 2 0 -3 4.5",
                                transform: "{edge.arrow_transform}",
                            }
                            circle {
                                class: "v-workflow__edge-cap",
                                cx: "{edge.from_xy.0}",
                                cy: "{edge.from_xy.1}",
                                r: "3.5",
                            }
                            circle {
                                class: "v-workflow__edge-cap",
                                cx: "{edge.to_xy.0}",
                                cy: "{edge.to_xy.1}",
                                r: "3.5",
                            }
                        }
                    }
                }

                for node in rendered_nodes {
                    WorkflowNodeCard {
                        key: "{node.id}",
                        uid: uid.clone(),
                        node,
                        effective_surface,
                        node_style,
                        show_shape_token,
                        background_shape,
                        on_pointer_down,
                        on_select,
                        on_port_activate,
                    }
                }
            }
        }
    }
}
