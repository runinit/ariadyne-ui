//! Pure graph model, typed port validation, cycle detection, and layout geometry for the local
//! visual workflow editor. Zero Dioxus or `web-sys` dependencies so all invariants test natively.

use std::{collections::BTreeSet, error::Error, fmt};

/// Logical width of the scrollable editor canvas in CSS pixels.
pub const CANVAS_WIDTH: i32 = 1400;
/// Logical height of the scrollable editor canvas in CSS pixels.
pub const CANVAS_HEIGHT: i32 = 760;
/// Fixed visual width of a workflow node card in CSS pixels.
pub const NODE_WIDTH: i32 = 244;
/// Approximate visual height of a workflow node card used for clamping inside canvas bounds.
pub const NODE_HEIGHT: i32 = 158;
/// Maximum permitted node `x` coordinate.
pub const MAX_NODE_X: i32 = CANVAS_WIDTH - NODE_WIDTH;
/// Maximum permitted node `y` coordinate.
pub const MAX_NODE_Y: i32 = CANVAS_HEIGHT - NODE_HEIGHT;
/// Vertical offset from a node's top edge to the vertical center of its first port row.
///
/// Matches `.v-node__header` (58px) + `.v-node__ports` top padding (`--s-1` = 4px) + half of a
/// port row (`--s-8` / 2 = 16px).
pub const PORT_TOP_OFFSET: i32 = 78;
/// Vertical pitch between consecutive port rows of the same direction (`--s-8` = 32px).
pub const PORT_ROW_HEIGHT: i32 = 32;

/// Visual architecture used to render each workflow node on the canvas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NodeStyle {
    /// Unified single-piece card whose top-left corner merges into the 1:1 shape token (default).
    #[default]
    MergedCorner,
    /// Sculpted 1:1 shape token with orbiting port beads and a detached editorial caption below.
    ShapeToken,
    /// Theme-matched editorial capsule with a protruding upper-left ceramic shape medallion.
    Medallion,
    /// Paper-cut specimen card with offset pastel backing plate, contour wash, and corner seal.
    Atelier,
}

impl NodeStyle {
    /// Ordered list of all node styles for toolbar rendering.
    pub const ALL: [Self; 4] = [
        Self::MergedCorner,
        Self::ShapeToken,
        Self::Medallion,
        Self::Atelier,
    ];

    /// Stable lowercase identifier emitted in `data-node-style`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MergedCorner => "merged-corner",
            Self::ShapeToken => "shape-token",
            Self::Medallion => "medallion",
            Self::Atelier => "atelier",
        }
    }

    /// Parses a lowercase node style token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "merged-corner" => Some(Self::MergedCorner),
            "shape-token" => Some(Self::ShapeToken),
            "medallion" => Some(Self::Medallion),
            "atelier" => Some(Self::Atelier),
            _ => None,
        }
    }

    /// Short display label shown in the toolbar selector.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MergedCorner => "Merged",
            Self::ShapeToken => "Tokens",
            Self::Medallion => "Medallions",
            Self::Atelier => "Atelier",
        }
    }
}

/// Configurable outer corner geometry for workflow node cards/backgrounds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NodeBackgroundShape {
    /// Inherit the enclosing theme scope's resolved surface geometry (default).
    #[default]
    Theme,
    /// Generous rounded corners (`20px`).
    Round,
    /// Subtle soft corners (`8px`).
    Soft,
    /// Crisp square corners (`0px`).
    Square,
    /// Architectural 45-degree chamfered corners (`12px`).
    Cut,
}

impl NodeBackgroundShape {
    /// Ordered list of all background shape options for toolbar rendering.
    pub const ALL: [Self; 5] = [
        Self::Theme,
        Self::Round,
        Self::Soft,
        Self::Square,
        Self::Cut,
    ];

    /// Stable lowercase identifier emitted in `data-bg-shape`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Theme => "theme",
            Self::Round => "round",
            Self::Soft => "soft",
            Self::Square => "square",
            Self::Cut => "cut",
        }
    }

    /// Parses a lowercase background shape token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "theme" => Some(Self::Theme),
            "round" => Some(Self::Round),
            "soft" => Some(Self::Soft),
            "square" => Some(Self::Square),
            "cut" => Some(Self::Cut),
            _ => None,
        }
    }

    /// Short display label shown in the toolbar selector.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Theme => "Theme",
            Self::Round => "Round",
            Self::Soft => "Soft",
            Self::Square => "Square",
            Self::Cut => "Cut",
        }
    }
}

/// Typed category of a workflow node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// Entry event source node.
    Trigger,
    /// Payload transformation node accepting either a trigger event or an existing data record.
    Transform,
    /// Predicate branching node evaluating a data record.
    Condition,
    /// Downstream side-effect specification node.
    Action,
    /// Notification sink node consuming an action result.
    Notify,
}

impl NodeKind {
    /// Ordered list of all supported node kinds for palette rendering.
    pub const ALL: [Self; 5] = [
        Self::Trigger,
        Self::Transform,
        Self::Condition,
        Self::Action,
        Self::Notify,
    ];

    /// Stable lowercase identifier emitted in JSON snapshots and `data-node-kind`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Trigger => "trigger",
            Self::Transform => "transform",
            Self::Condition => "condition",
            Self::Action => "action",
            Self::Notify => "notify",
        }
    }

    /// Parses a lowercase node kind token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "trigger" => Some(Self::Trigger),
            "transform" => Some(Self::Transform),
            "condition" => Some(Self::Condition),
            "action" => Some(Self::Action),
            "notify" => Some(Self::Notify),
            _ => None,
        }
    }

    /// Short display title for palette buttons and node headers.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Trigger => "Trigger",
            Self::Transform => "Transform",
            Self::Condition => "Condition",
            Self::Action => "Action",
            Self::Notify => "Notify",
        }
    }

    /// Default label assigned when a node of this kind is added from the palette.
    #[must_use]
    pub const fn default_label(self) -> &'static str {
        match self {
            Self::Trigger => "Webhook Trigger",
            Self::Transform => "Map Fields",
            Self::Condition => "Filter Rule",
            Self::Action => "Run Task",
            Self::Notify => "Send Alert",
        }
    }

    /// Default description assigned when a node of this kind is added from the palette.
    #[must_use]
    pub const fn default_description(self) -> &'static str {
        match self {
            Self::Trigger => "Starts the graph when an incoming event arrives.",
            Self::Transform => "Reshapes an event or record into a normalized record.",
            Self::Condition => "Routes records matching a predicate down a branch.",
            Self::Action => "Describes a downstream operation for the chosen branch.",
            Self::Notify => "Formats a notification from the resulting action output.",
        }
    }

    /// Default typed port contract for a newly created node of this kind.
    #[must_use]
    pub fn default_ports(self) -> Vec<PortSpec> {
        match self {
            Self::Trigger => vec![PortSpec::new(
                "event",
                "Event",
                PortDir::Out,
                PortType::TriggerEvent,
            )],
            Self::Transform => vec![
                PortSpec::new("event", "Event in", PortDir::In, PortType::TriggerEvent),
                PortSpec::new("record-in", "Record in", PortDir::In, PortType::DataRecord),
                PortSpec::new(
                    "record-out",
                    "Record out",
                    PortDir::Out,
                    PortType::DataRecord,
                ),
            ],
            Self::Condition => vec![
                PortSpec::new("record", "Record", PortDir::In, PortType::DataRecord),
                PortSpec::new("branch", "Branch", PortDir::Out, PortType::DecisionBranch),
            ],
            Self::Action => vec![
                PortSpec::new("branch", "Branch", PortDir::In, PortType::DecisionBranch),
                PortSpec::new("result", "Result", PortDir::Out, PortType::ActionResult),
            ],
            Self::Notify => vec![PortSpec::new(
                "result",
                "Result",
                PortDir::In,
                PortType::ActionResult,
            )],
        }
    }
}

/// Signal flow direction of a port on a workflow node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortDir {
    /// Accepts incoming edges.
    In,
    /// Emits outgoing edges.
    Out,
}

impl PortDir {
    /// Stable lowercase token used in `data-port-dir` and JSON snapshots.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::In => "in",
            Self::Out => "out",
        }
    }

    /// Parses a lowercase direction token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "in" => Some(Self::In),
            "out" => Some(Self::Out),
            _ => None,
        }
    }
}

/// Strict data contract carried across a workflow edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PortType {
    /// Raw event emitted by a trigger node.
    TriggerEvent,
    /// Structured data record emitted by a transform node.
    DataRecord,
    /// Conditional branch decision emitted by a condition node.
    DecisionBranch,
    /// Result summary emitted by an action node.
    ActionResult,
}

impl PortType {
    /// Stable lowercase kebab-case token used in `data-port-type` and JSON snapshots.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TriggerEvent => "trigger-event",
            Self::DataRecord => "data-record",
            Self::DecisionBranch => "decision-branch",
            Self::ActionResult => "action-result",
        }
    }

    /// Parses a lowercase kebab-case port type token.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "trigger-event" => Some(Self::TriggerEvent),
            "data-record" => Some(Self::DataRecord),
            "decision-branch" => Some(Self::DecisionBranch),
            "action-result" => Some(Self::ActionResult),
            _ => None,
        }
    }

    /// Human-readable contract name for accessibility and error messages.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::TriggerEvent => "TriggerEvent",
            Self::DataRecord => "DataRecord",
            Self::DecisionBranch => "DecisionBranch",
            Self::ActionResult => "ActionResult",
        }
    }
}

/// Definition of a single input or output port owned by a [`WorkflowNode`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortSpec {
    /// Identifier unique within the owning node.
    pub id: String,
    /// Human-readable label shown inside the node card.
    pub label: String,
    /// Input or output direction.
    pub dir: PortDir,
    /// Typed payload contract required to match across an edge.
    pub port_type: PortType,
}

impl PortSpec {
    /// Constructs a new [`PortSpec`].
    #[must_use]
    pub fn new(id: &str, label: &str, dir: PortDir, port_type: PortType) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            dir,
            port_type,
        }
    }
}

/// A single node in the local automation graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowNode {
    /// Stable identifier (for example `node-1`).
    pub id: String,
    /// Typed node category.
    pub kind: NodeKind,
    /// Short editable title.
    pub label: String,
    /// Longer editable description.
    pub description: String,
    /// Clamped horizontal position on the canvas in pixels.
    pub x: i32,
    /// Clamped vertical position on the canvas in pixels.
    pub y: i32,
    /// Ordered list of ports owned by this node.
    pub ports: Vec<PortSpec>,
}

impl WorkflowNode {
    /// Finds a port on this node by its local port identifier.
    #[must_use]
    pub fn port(&self, port_id: &str) -> Option<&PortSpec> {
        self.ports.iter().find(|port| port.id == port_id)
    }

    /// Returns the first output port on this node, if any.
    #[must_use]
    pub fn first_output_port(&self) -> Option<&PortSpec> {
        self.ports.iter().find(|port| port.dir == PortDir::Out)
    }
}

/// Directed typed edge connecting an output port to an input port.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowEdge {
    /// Stable identifier (for example `edge-1`).
    pub id: String,
    /// Source node identifier.
    pub from_node: String,
    /// Source output port identifier on `from_node`.
    pub from_port: String,
    /// Target node identifier.
    pub to_node: String,
    /// Target input port identifier on `to_node`.
    pub to_port: String,
}

/// Flattened port choice for keyboard connection `<select>` menus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortOption {
    /// Encoded `"{node_id}:{port_id}"` option value.
    pub value: String,
    /// Human-readable option text.
    pub text: String,
}

/// Validation failure returned when adding or verifying a directed edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConnectionError {
    /// Referenced node ID does not exist in the graph.
    MissingNode(String),
    /// Referenced port ID does not exist on the node.
    MissingPort {
        /// Node ID that was searched.
        node_id: String,
        /// Missing port ID.
        port_id: String,
    },
    /// Source and target refer to the same node.
    SelfLoop {
        /// Node ID referenced by both ends.
        node_id: String,
    },
    /// Edge does not flow from an `out` port to an `in` port.
    DirectionMismatch {
        /// Source endpoint label (`node:port`).
        from: String,
        /// Direction of the source port.
        from_dir: PortDir,
        /// Target endpoint label (`node:port`).
        to: String,
        /// Direction of the target port.
        to_dir: PortDir,
    },
    /// Source and target port payload contracts do not match.
    TypeMismatch {
        /// Source endpoint label (`node:port`).
        from: String,
        /// Type of the source port.
        from_type: PortType,
        /// Target endpoint label (`node:port`).
        to: String,
        /// Type of the target port.
        to_type: PortType,
    },
    /// Identical connection already exists in the graph.
    DuplicateEdge {
        /// Source endpoint label (`node:port`).
        from: String,
        /// Target endpoint label (`node:port`).
        to: String,
    },
    /// Adding the edge would introduce a cycle into the DAG.
    CycleDetected {
        /// Source node ID.
        from_node: String,
        /// Target node ID.
        to_node: String,
    },
}

impl fmt::Display for ConnectionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingNode(id) => write!(f, "Node \"{id}\" does not exist."),
            Self::MissingPort { node_id, port_id } => {
                write!(
                    f,
                    "Port \"{port_id}\" does not exist on node \"{node_id}\"."
                )
            }
            Self::SelfLoop { node_id } => {
                write!(f, "Cannot connect node \"{node_id}\" to itself.")
            }
            Self::DirectionMismatch {
                from,
                from_dir,
                to,
                to_dir,
            } => write!(
                f,
                "Cannot connect {from} ({}) to {to} ({}): edges must go from an out port to an in port.",
                from_dir.as_str(),
                to_dir.as_str()
            ),
            Self::TypeMismatch {
                from,
                from_type,
                to,
                to_type,
            } => write!(
                f,
                "Type mismatch: {from} ({}) cannot connect to {to} ({}).",
                from_type.label(),
                to_type.label()
            ),
            Self::DuplicateEdge { from, to } => {
                write!(f, "Edge from {from} to {to} already exists.")
            }
            Self::CycleDetected { from_node, to_node } => write!(
                f,
                "Cycle detected: connecting {from_node} to {to_node} would form a loop."
            ),
        }
    }
}

impl Error for ConnectionError {}

/// Directed acyclic workflow graph with monotonically advancing stable ID counters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowGraph {
    /// Ordered nodes on the canvas.
    pub nodes: Vec<WorkflowNode>,
    /// Ordered directed edges between node ports.
    pub edges: Vec<WorkflowEdge>,
    /// Next sequence number allocated for `node-{seq}`.
    pub next_node_seq: u64,
    /// Next sequence number allocated for `edge-{seq}`.
    pub next_edge_seq: u64,
}

impl Default for WorkflowGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkflowGraph {
    /// Creates an empty graph starting sequence counters at `1`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
            next_node_seq: 1,
            next_edge_seq: 1,
        }
    }

    /// Creates the seeded four-node starter chain (`Trigger -> Transform -> Condition -> Action`).
    #[must_use]
    pub fn sample() -> Self {
        let mut graph = Self::new();
        graph.nodes = vec![
            WorkflowNode {
                id: "node-1".to_string(),
                kind: NodeKind::Trigger,
                label: "Webhook Trigger".to_string(),
                description: "Starts the graph when an incoming webhook event arrives.".to_string(),
                x: 64,
                y: 92,
                ports: NodeKind::Trigger.default_ports(),
            },
            WorkflowNode {
                id: "node-2".to_string(),
                kind: NodeKind::Transform,
                label: "Normalize Payload".to_string(),
                description: "Maps raw webhook fields into a typed data record.".to_string(),
                x: 376,
                y: 64,
                ports: NodeKind::Transform.default_ports(),
            },
            WorkflowNode {
                id: "node-3".to_string(),
                kind: NodeKind::Condition,
                label: "Check Priority".to_string(),
                description: "Routes high-priority records to the task branch.".to_string(),
                x: 688,
                y: 124,
                ports: NodeKind::Condition.default_ports(),
            },
            WorkflowNode {
                id: "node-4".to_string(),
                kind: NodeKind::Action,
                label: "Dispatch Task".to_string(),
                description: "Declares a downstream task payload (data-only preview).".to_string(),
                x: 1000,
                y: 84,
                ports: NodeKind::Action.default_ports(),
            },
        ];
        graph.edges = vec![
            WorkflowEdge {
                id: "edge-1".to_string(),
                from_node: "node-1".to_string(),
                from_port: "event".to_string(),
                to_node: "node-2".to_string(),
                to_port: "event".to_string(),
            },
            WorkflowEdge {
                id: "edge-2".to_string(),
                from_node: "node-2".to_string(),
                from_port: "record-out".to_string(),
                to_node: "node-3".to_string(),
                to_port: "record".to_string(),
            },
            WorkflowEdge {
                id: "edge-3".to_string(),
                from_node: "node-3".to_string(),
                from_port: "branch".to_string(),
                to_node: "node-4".to_string(),
                to_port: "branch".to_string(),
            },
        ];
        graph.next_node_seq = 5;
        graph.next_edge_seq = 4;
        graph
    }

    /// Returns a node reference by ID.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&WorkflowNode> {
        self.nodes.iter().find(|node| node.id == id)
    }

    /// Returns a mutable node reference by ID.
    pub fn node_mut(&mut self, id: &str) -> Option<&mut WorkflowNode> {
        self.nodes.iter_mut().find(|node| node.id == id)
    }

    /// Returns an edge reference by ID.
    #[must_use]
    pub fn edge(&self, id: &str) -> Option<&WorkflowEdge> {
        self.edges.iter().find(|edge| edge.id == id)
    }

    /// Appends a new node of `kind` at a non-overlapping staggered position and returns its ID.
    pub fn add_node(&mut self, kind: NodeKind) -> String {
        let seq = self.next_node_seq;
        self.next_node_seq = self.next_node_seq.saturating_add(1);
        let id = format!("node-{seq}");
        let (x, y) = self.next_free_position(seq);
        self.nodes.push(WorkflowNode {
            id: id.clone(),
            kind,
            label: kind.default_label().to_string(),
            description: kind.default_description().to_string(),
            x,
            y,
            ports: kind.default_ports(),
        });
        id
    }

    fn next_free_position(&self, seed: u64) -> (i32, i32) {
        let col = ((seed.saturating_sub(1)) % 4) as i32;
        let row = ((seed.saturating_sub(1)) / 4) as i32;
        let mut candidate = clamp_position(64 + col * 312, 92 + row * 212);
        let mut tries = 0_i32;
        while tries < 24
            && self
                .nodes
                .iter()
                .any(|node| (node.x - candidate.0).abs() < 40 && (node.y - candidate.1).abs() < 40)
        {
            tries += 1;
            candidate = clamp_position(candidate.0 + 32, candidate.1 + 32);
            if candidate.0 == MAX_NODE_X || candidate.1 == MAX_NODE_Y {
                candidate = clamp_position(48 + ((tries * 72) % 900), 296 + ((tries * 48) % 280));
            }
        }
        candidate
    }

    /// Moves `node_id` to `(x, y)` clamped within canvas bounds. Returns `true` if coordinates changed.
    pub fn move_node(&mut self, node_id: &str, x: i32, y: i32) -> bool {
        let (clamped_x, clamped_y) = clamp_position(x, y);
        let Some(node) = self.node_mut(node_id) else {
            return false;
        };
        if node.x == clamped_x && node.y == clamped_y {
            return false;
        }
        node.x = clamped_x;
        node.y = clamped_y;
        true
    }

    /// Nudges `node_id` by `(dx, dy)` using saturating arithmetic and clamping to canvas bounds.
    pub fn nudge_node(&mut self, node_id: &str, dx: i32, dy: i32) -> bool {
        let Some(node) = self.node(node_id) else {
            return false;
        };
        let next_x = node.x.saturating_add(dx);
        let next_y = node.y.saturating_add(dy);
        self.move_node(node_id, next_x, next_y)
    }

    /// Updates a node's label and description, rejecting empty labels. Returns `true` if changed.
    pub fn update_node_meta(&mut self, node_id: &str, label: &str, description: &str) -> bool {
        let next_label = label.trim();
        if next_label.is_empty() {
            return false;
        }
        let next_desc = description.trim();
        let Some(node) = self.node_mut(node_id) else {
            return false;
        };
        if node.label == next_label && node.description == next_desc {
            return false;
        }
        node.label = next_label.to_string();
        node.description = next_desc.to_string();
        true
    }

    /// Validates whether adding an edge from `from_node:from_port` to `to_node:to_port` preserves
    /// port existence, direction, strict type compatibility, uniqueness, and DAG acyclicity.
    pub fn validate_connection(
        &self,
        from_node: &str,
        from_port: &str,
        to_node: &str,
        to_port: &str,
    ) -> Result<(), ConnectionError> {
        let src_node = self
            .node(from_node)
            .ok_or_else(|| ConnectionError::MissingNode(from_node.to_string()))?;
        let dst_node = self
            .node(to_node)
            .ok_or_else(|| ConnectionError::MissingNode(to_node.to_string()))?;
        let src_port = src_node
            .port(from_port)
            .ok_or_else(|| ConnectionError::MissingPort {
                node_id: from_node.to_string(),
                port_id: from_port.to_string(),
            })?;
        let dst_port = dst_node
            .port(to_port)
            .ok_or_else(|| ConnectionError::MissingPort {
                node_id: to_node.to_string(),
                port_id: to_port.to_string(),
            })?;

        if from_node == to_node {
            return Err(ConnectionError::SelfLoop {
                node_id: from_node.to_string(),
            });
        }

        let from_ref = format!("{from_node}:{from_port}");
        let to_ref = format!("{to_node}:{to_port}");

        if src_port.dir != PortDir::Out || dst_port.dir != PortDir::In {
            return Err(ConnectionError::DirectionMismatch {
                from: from_ref,
                from_dir: src_port.dir,
                to: to_ref,
                to_dir: dst_port.dir,
            });
        }

        if src_port.port_type != dst_port.port_type {
            return Err(ConnectionError::TypeMismatch {
                from: from_ref,
                from_type: src_port.port_type,
                to: to_ref,
                to_type: dst_port.port_type,
            });
        }

        if self.edges.iter().any(|edge| {
            edge.from_node == from_node
                && edge.from_port == from_port
                && edge.to_node == to_node
                && edge.to_port == to_port
        }) {
            return Err(ConnectionError::DuplicateEdge {
                from: from_ref,
                to: to_ref,
            });
        }

        if self.is_reachable(to_node, from_node) {
            return Err(ConnectionError::CycleDetected {
                from_node: from_node.to_string(),
                to_node: to_node.to_string(),
            });
        }

        Ok(())
    }

    fn is_reachable(&self, start: &str, target: &str) -> bool {
        let mut visited: BTreeSet<&str> = BTreeSet::new();
        let mut stack: Vec<&str> = vec![start];
        while let Some(current) = stack.pop() {
            if current == target {
                return true;
            }
            if !visited.insert(current) {
                continue;
            }
            for edge in &self.edges {
                if edge.from_node == current && !visited.contains(edge.to_node.as_str()) {
                    stack.push(edge.to_node.as_str());
                }
            }
        }
        false
    }

    /// Validates and appends a new edge, returning its stable edge ID.
    pub fn connect(
        &mut self,
        from_node: &str,
        from_port: &str,
        to_node: &str,
        to_port: &str,
    ) -> Result<String, ConnectionError> {
        self.validate_connection(from_node, from_port, to_node, to_port)?;
        let seq = self.next_edge_seq;
        self.next_edge_seq = self.next_edge_seq.saturating_add(1);
        let id = format!("edge-{seq}");
        self.edges.push(WorkflowEdge {
            id: id.clone(),
            from_node: from_node.to_string(),
            from_port: from_port.to_string(),
            to_node: to_node.to_string(),
            to_port: to_port.to_string(),
        });
        Ok(id)
    }

    /// Removes `node_id` and every edge incident to it atomically, returning both for restoration.
    pub fn delete_node_atomic(
        &mut self,
        node_id: &str,
    ) -> Option<(WorkflowNode, Vec<WorkflowEdge>)> {
        let pos = self.nodes.iter().position(|node| node.id == node_id)?;
        let removed_node = self.nodes.remove(pos);
        let mut removed_edges = Vec::new();
        let mut kept_edges = Vec::with_capacity(self.edges.len());
        for edge in self.edges.drain(..) {
            if edge.from_node == node_id || edge.to_node == node_id {
                removed_edges.push(edge);
            } else {
                kept_edges.push(edge);
            }
        }
        self.edges = kept_edges;
        Some((removed_node, removed_edges))
    }

    /// Restores a previously deleted node and its incident edges preserving exact IDs, labels,
    /// coordinates, and advancing sequence counters past any restored numeric suffixes.
    pub fn restore_node_atomic(&mut self, node: WorkflowNode, edges: Vec<WorkflowEdge>) {
        if let Some(seq) = numeric_suffix(&node.id, "node-") {
            self.next_node_seq = self.next_node_seq.max(seq.saturating_add(1));
        }
        if self.node(&node.id).is_none() {
            self.nodes.push(node);
        }
        for edge in edges {
            if let Some(seq) = numeric_suffix(&edge.id, "edge-") {
                self.next_edge_seq = self.next_edge_seq.max(seq.saturating_add(1));
            }
            let edge_exists = self.edge(&edge.id).is_some();
            if !edge_exists
                && self
                    .validate_connection(
                        &edge.from_node,
                        &edge.from_port,
                        &edge.to_node,
                        &edge.to_port,
                    )
                    .is_ok()
            {
                self.edges.push(edge);
            }
        }
    }

    /// Removes an edge by ID, returning the removed edge when found.
    pub fn delete_edge(&mut self, edge_id: &str) -> Option<WorkflowEdge> {
        let pos = self.edges.iter().position(|edge| edge.id == edge_id)?;
        Some(self.edges.remove(pos))
    }

    /// Returns all output ports formatted for the keyboard connect source `<select>`.
    #[must_use]
    pub fn output_port_options(&self) -> Vec<PortOption> {
        self.port_options_for_dir(PortDir::Out)
    }

    /// Returns all input ports formatted for the keyboard connect target `<select>`.
    #[must_use]
    pub fn input_port_options(&self) -> Vec<PortOption> {
        self.port_options_for_dir(PortDir::In)
    }

    fn port_options_for_dir(&self, dir: PortDir) -> Vec<PortOption> {
        let mut out = Vec::new();
        for node in &self.nodes {
            for port in &node.ports {
                if port.dir == dir {
                    out.push(PortOption {
                        value: format!("{}:{}", node.id, port.id),
                        text: format!(
                            "{} ({}) · {} [{}]",
                            node.label,
                            node.id,
                            port.label,
                            port.port_type.label()
                        ),
                    });
                }
            }
        }
        out
    }
}

/// Clamps node coordinates inside `[0, MAX_NODE_X] × [0, MAX_NODE_Y]`.
#[must_use]
pub fn clamp_position(x: i32, y: i32) -> (i32, i32) {
    (x.clamp(0, MAX_NODE_X), y.clamp(0, MAX_NODE_Y))
}

/// Computes the rendered card height for a node based on its port row count.
#[must_use]
pub fn node_card_height(node: &WorkflowNode) -> i32 {
    let inputs = node.ports.iter().filter(|p| p.dir == PortDir::In).count();
    let outputs = node.ports.iter().filter(|p| p.dir == PortDir::Out).count();
    let rows = inputs.max(outputs).max(1) as i32;
    94 + rows * PORT_ROW_HEIGHT
}

/// Computes the canvas anchor `(x, y)` for a port using an explicit node position override
/// (used while dragging so SVG edges follow the live preview before history commit).
#[must_use]
pub fn port_anchor_at(
    node: &WorkflowNode,
    node_xy: (i32, i32),
    port_id: &str,
) -> Option<(i32, i32)> {
    let target = node.port(port_id)?;
    let row = node
        .ports
        .iter()
        .filter(|port| port.dir == target.dir)
        .position(|port| port.id == port_id)?;
    let x = match target.dir {
        PortDir::In => node_xy.0,
        PortDir::Out => node_xy.0 + NODE_WIDTH,
    };
    let y = node_xy.1 + PORT_TOP_OFFSET + (row as i32) * PORT_ROW_HEIGHT;
    Some((x, y))
}

/// Computes the canvas anchor `(x, y)` for a port accounting for the active [`NodeStyle`] and
/// whether the shape token is visible.
#[must_use]
pub fn port_anchor_for_style(
    node: &WorkflowNode,
    node_xy: (i32, i32),
    port_id: &str,
    style: NodeStyle,
    show_shape_token: bool,
) -> Option<(i32, i32)> {
    if style == NodeStyle::ShapeToken && show_shape_token {
        let target = node.port(port_id)?;
        let same_dir: Vec<&PortSpec> = node
            .ports
            .iter()
            .filter(|port| port.dir == target.dir)
            .collect();
        let row = same_dir.iter().position(|port| port.id == port_id)?;
        let count = same_dir.len() as i32;
        let dx = match target.dir {
            PortDir::In => -48,
            PortDir::Out => 48,
        };
        let dy = if count <= 1 {
            0
        } else {
            -15 + (row as i32) * 30 / (count - 1).max(1)
        };
        return Some((node_xy.0 + NODE_WIDTH / 2 + dx, node_xy.1 + 56 + dy));
    }
    port_anchor_at(node, node_xy, port_id)
}

/// Builds a horizontal cubic Bezier SVG path string between two port anchor coordinates.
#[must_use]
pub fn edge_bezier_path(from: (i32, i32), to: (i32, i32)) -> String {
    let dx = (to.0 - from.0).abs();
    let tension = (dx / 2).clamp(48, 180);
    let c1x = from.0 + tension;
    let c2x = to.0 - tension;
    format!(
        "M {} {} C {} {}, {} {}, {} {}",
        from.0, from.1, c1x, from.1, c2x, to.1, to.0, to.1
    )
}

/// Splits an encoded `"{node_id}:{port_id}"` port reference into its node and port segments.
#[must_use]
pub fn parse_port_ref(raw: &str) -> Option<(&str, &str)> {
    let (node_id, port_id) = raw.split_once(':')?;
    if node_id.is_empty() || port_id.is_empty() || port_id.contains(':') {
        return None;
    }
    Some((node_id, port_id))
}

/// Extracts a positive numeric suffix from an identifier beginning with `prefix` (for example
/// `"node-12"` with prefix `"node-"` yields `Some(12)`).
#[must_use]
pub(crate) fn numeric_suffix(id: &str, prefix: &str) -> Option<u64> {
    let digits = id.strip_prefix(prefix)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_graph_has_valid_four_node_chain() {
        let graph = WorkflowGraph::sample();
        assert_eq!(graph.nodes.len(), 4);
        assert_eq!(graph.edges.len(), 3);
        assert_eq!(graph.next_node_seq, 5);
        assert_eq!(graph.next_edge_seq, 4);
        let probe = WorkflowGraph {
            nodes: graph.nodes.clone(),
            edges: Vec::new(),
            next_node_seq: graph.next_node_seq,
            next_edge_seq: graph.next_edge_seq,
        };
        for edge in &graph.edges {
            assert!(
                probe
                    .validate_connection(
                        &edge.from_node,
                        &edge.from_port,
                        &edge.to_node,
                        &edge.to_port
                    )
                    .is_ok()
            );
        }
    }

    #[test]
    fn validate_connection_rejects_missing_node_and_port() {
        let graph = WorkflowGraph::sample();
        assert_eq!(
            graph.validate_connection("node-99", "event", "node-2", "event"),
            Err(ConnectionError::MissingNode("node-99".to_string()))
        );
        assert_eq!(
            graph.validate_connection("node-1", "nope", "node-2", "event"),
            Err(ConnectionError::MissingPort {
                node_id: "node-1".to_string(),
                port_id: "nope".to_string(),
            })
        );
    }

    #[test]
    fn validate_connection_rejects_self_loop_direction_type_and_duplicate() {
        let graph = WorkflowGraph::sample();
        assert_eq!(
            graph.validate_connection("node-2", "record-out", "node-2", "record-in"),
            Err(ConnectionError::SelfLoop {
                node_id: "node-2".to_string()
            })
        );
        assert!(matches!(
            graph.validate_connection("node-2", "event", "node-1", "event"),
            Err(ConnectionError::DirectionMismatch { .. })
        ));
        assert!(matches!(
            graph.validate_connection("node-1", "event", "node-3", "record"),
            Err(ConnectionError::TypeMismatch {
                from_type: PortType::TriggerEvent,
                to_type: PortType::DataRecord,
                ..
            })
        ));
        assert!(matches!(
            graph.validate_connection("node-1", "event", "node-2", "event"),
            Err(ConnectionError::DuplicateEdge { .. })
        ));
    }

    #[test]
    fn validate_connection_detects_dag_cycles_via_dfs() {
        let mut graph = WorkflowGraph::new();
        let a = graph.add_node(NodeKind::Transform);
        let b = graph.add_node(NodeKind::Transform);
        let c = graph.add_node(NodeKind::Transform);
        assert!(graph.connect(&a, "record-out", &b, "record-in").is_ok());
        assert!(graph.connect(&b, "record-out", &c, "record-in").is_ok());
        assert_eq!(
            graph.validate_connection(&c, "record-out", &a, "record-in"),
            Err(ConnectionError::CycleDetected {
                from_node: c,
                to_node: a,
            })
        );
    }

    #[test]
    fn atomic_delete_and_restore_preserve_ids_metadata_and_coords() {
        let mut graph = WorkflowGraph::sample();
        let _ = graph.move_node("node-2", 340, 210);
        let _ = graph.update_node_meta("node-2", "Renamed Transform", "Custom detail");
        let (removed_node, removed_edges) = graph.delete_node_atomic("node-2").unwrap();
        assert_eq!(removed_node.id, "node-2");
        assert_eq!(removed_edges.len(), 2);
        assert_eq!(graph.nodes.len(), 3);
        assert_eq!(graph.edges.len(), 1);

        graph.restore_node_atomic(removed_node, removed_edges);
        let restored = graph.node("node-2").unwrap();
        assert_eq!(restored.label, "Renamed Transform");
        assert_eq!(restored.description, "Custom detail");
        assert_eq!((restored.x, restored.y), (340, 210));
        assert!(graph.edge("edge-1").is_some());
        assert!(graph.edge("edge-2").is_some());
        assert!(graph.edge("edge-3").is_some());
        let added = graph.add_node(NodeKind::Notify);
        assert_eq!(added, "node-5");
    }

    #[test]
    fn clamp_position_and_bezier_helpers_stay_bounded() {
        assert_eq!(clamp_position(-50, -10), (0, 0));
        assert_eq!(clamp_position(9999, 9999), (MAX_NODE_X, MAX_NODE_Y));
        assert_eq!(clamp_position(120, 240), (120, 240));
        let path = edge_bezier_path((252, 160), (312, 160));
        assert!(path.starts_with("M 252 160 C "));
        assert!(path.ends_with("312 160"));
        assert_eq!(parse_port_ref("node-1:event"), Some(("node-1", "event")));
        assert_eq!(parse_port_ref(":event"), None);
        assert_eq!(parse_port_ref("node-1:a:b"), None);
        assert_eq!(numeric_suffix("node-42", "node-"), Some(42));
        assert_eq!(numeric_suffix("node-abc", "node-"), None);
    }

    #[test]
    fn node_style_and_background_shape_round_trip_and_anchor_geometry() {
        assert_eq!(NodeStyle::default(), NodeStyle::MergedCorner);
        assert_eq!(NodeStyle::ALL.len(), 4);
        for style in NodeStyle::ALL {
            assert_eq!(NodeStyle::parse(style.as_str()), Some(style));
            assert!(!style.label().is_empty());
        }
        assert_eq!(NodeStyle::parse("unknown"), None);

        assert_eq!(NodeBackgroundShape::default(), NodeBackgroundShape::Theme);
        assert_eq!(NodeBackgroundShape::ALL.len(), 5);
        for bg in NodeBackgroundShape::ALL {
            assert_eq!(NodeBackgroundShape::parse(bg.as_str()), Some(bg));
            assert!(!bg.label().is_empty());
        }
        assert_eq!(NodeBackgroundShape::parse("unknown"), None);

        let graph = WorkflowGraph::sample();
        let trigger = graph.node("node-1").unwrap();
        let transform = graph.node("node-2").unwrap();
        assert_eq!(node_card_height(trigger), 126);
        assert_eq!(node_card_height(transform), 158);
        assert_eq!(
            port_anchor_for_style(trigger, (100, 100), "event", NodeStyle::MergedCorner, true),
            port_anchor_at(trigger, (100, 100), "event")
        );
        assert_eq!(
            port_anchor_for_style(trigger, (100, 100), "event", NodeStyle::ShapeToken, true),
            Some((100 + NODE_WIDTH / 2 + 48, 156))
        );
        assert_eq!(
            port_anchor_for_style(trigger, (100, 100), "event", NodeStyle::ShapeToken, false),
            port_anchor_at(trigger, (100, 100), "event")
        );
        assert_eq!(
            port_anchor_for_style(transform, (100, 100), "event", NodeStyle::ShapeToken, true),
            Some((100 + NODE_WIDTH / 2 - 48, 141))
        );
        assert_eq!(
            port_anchor_for_style(
                transform,
                (100, 100),
                "record-in",
                NodeStyle::ShapeToken,
                true
            ),
            Some((100 + NODE_WIDTH / 2 - 48, 171))
        );
    }
}
