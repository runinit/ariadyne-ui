//! Versioned manual JSON snapshot codec for [`WorkflowGraph`].
//!
//! Uses explicit [`serde_json::Value`] encoding and validation (no `serde` derive proc-macros),
//! mirroring `ariadyne-foundation/src/theme/portable.rs`.

use super::model::{
    ConnectionError, NodeKind, PortDir, PortSpec, PortType, WorkflowEdge, WorkflowGraph,
    WorkflowNode, clamp_position, numeric_suffix,
};
use serde_json::{Map, Value};
use std::{collections::BTreeSet, error::Error, fmt};

/// Current schema version emitted by [`encode_snapshot`] and required by [`decode_snapshot`].
pub(crate) const WORKFLOW_SNAPSHOT_VERSION: u32 = 1;

/// Deterministic invalid snapshot sample loaded by the "Test Invalid Snapshot" control.
pub(crate) const INVALID_SNAPSHOT_SAMPLE: &str = r#"{
  "version": 99,
  "next_node_seq": 1,
  "next_edge_seq": 1,
  "nodes": [
    {
      "id": "node-1",
      "kind": "unknown-kind",
      "label": "Broken",
      "description": "Invalid version and node kind sample.",
      "x": 0,
      "y": 0,
      "ports": []
    }
  ],
  "edges": []
}"#;

/// Strict validation error returned when decoding a workflow snapshot payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SnapshotError {
    /// Input was not syntactically valid JSON.
    InvalidJson(String),
    /// Root JSON value was not an object.
    NonObjectPayload,
    /// Schema `version` was missing, non-integer, or did not equal [`WORKFLOW_SNAPSHOT_VERSION`].
    UnsupportedVersion(Option<u64>),
    /// Required JSON field was missing or `null`.
    MissingField(&'static str),
    /// JSON field had the wrong type or violated a structural constraint.
    InvalidField {
        /// Dotted JSON field path.
        field: &'static str,
        /// Human-readable reason.
        reason: String,
    },
    /// Node `kind` token was not a known [`NodeKind`].
    UnknownNodeKind(String),
    /// Port `dir` token was not `"in"` or `"out"`.
    UnknownPortDir(String),
    /// Port `port_type` token was not a known [`PortType`].
    UnknownPortType(String),
    /// Two nodes shared the same ID.
    DuplicateNodeId(String),
    /// Two edges shared the same ID.
    DuplicateEdgeId(String),
    /// Sequence counter was zero or collided with existing `node-N` / `edge-N` IDs.
    InvalidSequence {
        /// Counter field name.
        field: &'static str,
        /// Provided value.
        value: u64,
        /// Smallest non-colliding sequence number allowed.
        min_required: u64,
    },
    /// An edge violated graph connection rules (dangling endpoint, type mismatch, or cycle).
    InvalidConnection(ConnectionError),
}

impl From<ConnectionError> for SnapshotError {
    fn from(value: ConnectionError) -> Self {
        Self::InvalidConnection(value)
    }
}

impl fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(err) => write!(f, "Invalid workflow snapshot JSON: {err}"),
            Self::NonObjectPayload => {
                f.write_str("Workflow snapshot payload must be a JSON object.")
            }
            Self::UnsupportedVersion(ver) => {
                write!(
                    f,
                    "Unsupported snapshot version {ver:?} (expected v{WORKFLOW_SNAPSHOT_VERSION})."
                )
            }
            Self::MissingField(field) => write!(f, "Missing required field \"{field}\"."),
            Self::InvalidField { field, reason } => {
                write!(f, "Invalid field \"{field}\": {reason}")
            }
            Self::UnknownNodeKind(kind) => write!(f, "Unknown node kind \"{kind}\"."),
            Self::UnknownPortDir(dir) => write!(f, "Unknown port direction \"{dir}\"."),
            Self::UnknownPortType(port_type) => write!(f, "Unknown port type \"{port_type}\"."),
            Self::DuplicateNodeId(id) => write!(f, "Duplicate node id \"{id}\"."),
            Self::DuplicateEdgeId(id) => write!(f, "Duplicate edge id \"{id}\"."),
            Self::InvalidSequence {
                field,
                value,
                min_required,
            } => write!(
                f,
                "Invalid sequence counter \"{field}\": got {value}, must be at least {min_required}."
            ),
            Self::InvalidConnection(err) => write!(f, "Invalid snapshot edge: {err}"),
        }
    }
}

impl Error for SnapshotError {}

/// Serializes `graph` into a deterministic pretty-printed version 1 JSON snapshot.
#[must_use]
pub(crate) fn encode_snapshot(graph: &WorkflowGraph) -> String {
    let mut root = Map::new();
    root.insert(
        "version".to_string(),
        Value::from(WORKFLOW_SNAPSHOT_VERSION),
    );
    root.insert(
        "next_node_seq".to_string(),
        Value::from(graph.next_node_seq),
    );
    root.insert(
        "next_edge_seq".to_string(),
        Value::from(graph.next_edge_seq),
    );
    root.insert(
        "nodes".to_string(),
        Value::Array(graph.nodes.iter().map(encode_node).collect()),
    );
    root.insert(
        "edges".to_string(),
        Value::Array(graph.edges.iter().map(encode_edge).collect()),
    );
    let value = Value::Object(root);
    serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string())
}

/// Parses and strictly validates a version 1 JSON workflow snapshot.
pub(crate) fn decode_snapshot(json: &str) -> Result<WorkflowGraph, SnapshotError> {
    let value = serde_json::from_str::<Value>(json)
        .map_err(|err| SnapshotError::InvalidJson(err.to_string()))?;
    let root = value.as_object().ok_or(SnapshotError::NonObjectPayload)?;

    let version = match root.get("version") {
        Some(Value::Number(num)) => num.as_u64(),
        _ => None,
    };
    if version != Some(u64::from(WORKFLOW_SNAPSHOT_VERSION)) {
        return Err(SnapshotError::UnsupportedVersion(version));
    }

    let next_node_seq = require_u64(root, "next_node_seq")?;
    let next_edge_seq = require_u64(root, "next_edge_seq")?;
    let raw_nodes = require_array(root, "nodes")?;
    let raw_edges = require_array(root, "edges")?;

    let mut nodes = Vec::with_capacity(raw_nodes.len());
    let mut node_ids: BTreeSet<String> = BTreeSet::new();
    let mut min_node_seq = 1_u64;

    for raw_node in raw_nodes {
        let node = decode_node(raw_node)?;
        if !node_ids.insert(node.id.clone()) {
            return Err(SnapshotError::DuplicateNodeId(node.id));
        }
        if let Some(seq) = numeric_suffix(&node.id, "node-") {
            min_node_seq = min_node_seq.max(seq.saturating_add(1));
        }
        nodes.push(node);
    }

    if next_node_seq < min_node_seq {
        return Err(SnapshotError::InvalidSequence {
            field: "next_node_seq",
            value: next_node_seq,
            min_required: min_node_seq,
        });
    }

    let mut graph = WorkflowGraph {
        nodes,
        edges: Vec::with_capacity(raw_edges.len()),
        next_node_seq,
        next_edge_seq,
    };

    let mut edge_ids: BTreeSet<String> = BTreeSet::new();
    let mut min_edge_seq = 1_u64;

    for raw_edge in raw_edges {
        let edge = decode_edge(raw_edge)?;
        if !edge_ids.insert(edge.id.clone()) {
            return Err(SnapshotError::DuplicateEdgeId(edge.id));
        }
        if let Some(seq) = numeric_suffix(&edge.id, "edge-") {
            min_edge_seq = min_edge_seq.max(seq.saturating_add(1));
        }
        graph.validate_connection(
            &edge.from_node,
            &edge.from_port,
            &edge.to_node,
            &edge.to_port,
        )?;
        graph.edges.push(edge);
    }

    if next_edge_seq < min_edge_seq {
        return Err(SnapshotError::InvalidSequence {
            field: "next_edge_seq",
            value: next_edge_seq,
            min_required: min_edge_seq,
        });
    }

    Ok(graph)
}

fn encode_node(node: &WorkflowNode) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(node.id.clone()));
    map.insert(
        "kind".to_string(),
        Value::String(node.kind.as_str().to_string()),
    );
    map.insert("label".to_string(), Value::String(node.label.clone()));
    map.insert(
        "description".to_string(),
        Value::String(node.description.clone()),
    );
    map.insert("x".to_string(), Value::from(node.x));
    map.insert("y".to_string(), Value::from(node.y));
    map.insert(
        "ports".to_string(),
        Value::Array(node.ports.iter().map(encode_port).collect()),
    );
    Value::Object(map)
}

fn encode_port(port: &PortSpec) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(port.id.clone()));
    map.insert("label".to_string(), Value::String(port.label.clone()));
    map.insert(
        "dir".to_string(),
        Value::String(port.dir.as_str().to_string()),
    );
    map.insert(
        "port_type".to_string(),
        Value::String(port.port_type.as_str().to_string()),
    );
    Value::Object(map)
}

fn encode_edge(edge: &WorkflowEdge) -> Value {
    let mut map = Map::new();
    map.insert("id".to_string(), Value::String(edge.id.clone()));
    map.insert(
        "from_node".to_string(),
        Value::String(edge.from_node.clone()),
    );
    map.insert(
        "from_port".to_string(),
        Value::String(edge.from_port.clone()),
    );
    map.insert("to_node".to_string(), Value::String(edge.to_node.clone()));
    map.insert("to_port".to_string(), Value::String(edge.to_port.clone()));
    Value::Object(map)
}

fn decode_node(value: &Value) -> Result<WorkflowNode, SnapshotError> {
    let map = value
        .as_object()
        .ok_or_else(|| SnapshotError::InvalidField {
            field: "nodes[]",
            reason: "expected object".to_string(),
        })?;
    let id = require_non_empty_string(map, "id", "nodes[].id")?;
    let raw_kind = require_non_empty_string(map, "kind", "nodes[].kind")?;
    let kind = NodeKind::parse(&raw_kind).ok_or(SnapshotError::UnknownNodeKind(raw_kind))?;
    let label = require_non_empty_string(map, "label", "nodes[].label")?;
    let description = require_string(map, "description", "nodes[].description")?;
    let raw_x = require_i32(map, "x", "nodes[].x")?;
    let raw_y = require_i32(map, "y", "nodes[].y")?;
    let (x, y) = clamp_position(raw_x, raw_y);
    let raw_ports = require_array_field(map, "ports", "nodes[].ports")?;
    if raw_ports.is_empty() {
        return Err(SnapshotError::InvalidField {
            field: "nodes[].ports",
            reason: "node must declare at least one port".to_string(),
        });
    }
    let mut ports = Vec::with_capacity(raw_ports.len());
    let mut port_ids: BTreeSet<String> = BTreeSet::new();
    for raw_port in raw_ports {
        let port = decode_port(raw_port)?;
        if !port_ids.insert(port.id.clone()) {
            return Err(SnapshotError::InvalidField {
                field: "nodes[].ports[].id",
                reason: format!("duplicate port id \"{}\" on node \"{id}\"", port.id),
            });
        }
        ports.push(port);
    }
    Ok(WorkflowNode {
        id,
        kind,
        label,
        description,
        x,
        y,
        ports,
    })
}

fn decode_port(value: &Value) -> Result<PortSpec, SnapshotError> {
    let map = value
        .as_object()
        .ok_or_else(|| SnapshotError::InvalidField {
            field: "nodes[].ports[]",
            reason: "expected object".to_string(),
        })?;
    let id = require_non_empty_string(map, "id", "nodes[].ports[].id")?;
    let label = require_non_empty_string(map, "label", "nodes[].ports[].label")?;
    let raw_dir = require_non_empty_string(map, "dir", "nodes[].ports[].dir")?;
    let dir = PortDir::parse(&raw_dir).ok_or(SnapshotError::UnknownPortDir(raw_dir))?;
    let raw_type = require_non_empty_string(map, "port_type", "nodes[].ports[].port_type")?;
    let port_type = PortType::parse(&raw_type).ok_or(SnapshotError::UnknownPortType(raw_type))?;
    Ok(PortSpec {
        id,
        label,
        dir,
        port_type,
    })
}

fn decode_edge(value: &Value) -> Result<WorkflowEdge, SnapshotError> {
    let map = value
        .as_object()
        .ok_or_else(|| SnapshotError::InvalidField {
            field: "edges[]",
            reason: "expected object".to_string(),
        })?;
    Ok(WorkflowEdge {
        id: require_non_empty_string(map, "id", "edges[].id")?,
        from_node: require_non_empty_string(map, "from_node", "edges[].from_node")?,
        from_port: require_non_empty_string(map, "from_port", "edges[].from_port")?,
        to_node: require_non_empty_string(map, "to_node", "edges[].to_node")?,
        to_port: require_non_empty_string(map, "to_port", "edges[].to_port")?,
    })
}

fn require_string(
    map: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<String, SnapshotError> {
    match map.get(key) {
        None | Some(Value::Null) => Err(SnapshotError::MissingField(field)),
        Some(Value::String(text)) => Ok(text.clone()),
        Some(other) => Err(SnapshotError::InvalidField {
            field,
            reason: format!("expected string, got {other}"),
        }),
    }
}

fn require_non_empty_string(
    map: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<String, SnapshotError> {
    let text = require_string(map, key, field)?;
    if text.trim().is_empty() {
        return Err(SnapshotError::InvalidField {
            field,
            reason: "must not be empty".to_string(),
        });
    }
    Ok(text)
}

fn require_u64(map: &Map<String, Value>, field: &'static str) -> Result<u64, SnapshotError> {
    match map.get(field) {
        None | Some(Value::Null) => Err(SnapshotError::MissingField(field)),
        Some(Value::Number(num)) => num.as_u64().ok_or_else(|| SnapshotError::InvalidField {
            field,
            reason: format!("expected unsigned integer, got {num}"),
        }),
        Some(other) => Err(SnapshotError::InvalidField {
            field,
            reason: format!("expected unsigned integer, got {other}"),
        }),
    }
}

fn require_i32(
    map: &Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<i32, SnapshotError> {
    match map.get(key) {
        None | Some(Value::Null) => Err(SnapshotError::MissingField(field)),
        Some(Value::Number(num)) => {
            num.as_i64()
                .and_then(|v| i32::try_from(v).ok())
                .ok_or_else(|| SnapshotError::InvalidField {
                    field,
                    reason: format!("expected 32-bit integer, got {num}"),
                })
        }
        Some(other) => Err(SnapshotError::InvalidField {
            field,
            reason: format!("expected 32-bit integer, got {other}"),
        }),
    }
}

fn require_array<'a>(
    map: &'a Map<String, Value>,
    field: &'static str,
) -> Result<&'a [Value], SnapshotError> {
    require_array_field(map, field, field)
}

fn require_array_field<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    field: &'static str,
) -> Result<&'a [Value], SnapshotError> {
    match map.get(key) {
        None | Some(Value::Null) => Err(SnapshotError::MissingField(field)),
        Some(Value::Array(items)) => Ok(items.as_slice()),
        Some(other) => Err(SnapshotError::InvalidField {
            field,
            reason: format!("expected array, got {other}"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_preserves_graph_ids_metadata_coordinates_and_counters() {
        let mut graph = WorkflowGraph::sample();
        let notify = graph.add_node(NodeKind::Notify);
        let _ = graph.move_node(&notify, 1140, 280);
        let _ = graph.update_node_meta(&notify, "Ops Digest", "Sends formatted summary");
        assert!(graph.connect("node-4", "result", &notify, "result").is_ok());

        let encoded = encode_snapshot(&graph);
        let decoded = decode_snapshot(&encoded).unwrap();
        assert_eq!(decoded, graph);
    }

    #[test]
    fn decode_rejects_malformed_json_and_unsupported_version() {
        assert!(matches!(
            decode_snapshot("{bad json"),
            Err(SnapshotError::InvalidJson(_))
        ));
        assert_eq!(decode_snapshot("[]"), Err(SnapshotError::NonObjectPayload));
        assert!(matches!(
            decode_snapshot(INVALID_SNAPSHOT_SAMPLE),
            Err(SnapshotError::UnsupportedVersion(Some(99)))
        ));
    }

    #[test]
    fn decode_rejects_duplicate_ids_and_colliding_sequence_counters() {
        let base = WorkflowGraph::sample();
        let mut dup_node: Value = serde_json::from_str(&encode_snapshot(&base)).unwrap();
        let first = dup_node["nodes"][0].clone();
        dup_node["nodes"].as_array_mut().unwrap().push(first);
        assert!(matches!(
            decode_snapshot(&dup_node.to_string()),
            Err(SnapshotError::DuplicateNodeId(_))
        ));

        let mut dup_edge: Value = serde_json::from_str(&encode_snapshot(&base)).unwrap();
        let edge0 = dup_edge["edges"][0].clone();
        dup_edge["edges"].as_array_mut().unwrap().push(edge0);
        assert!(matches!(
            decode_snapshot(&dup_edge.to_string()),
            Err(SnapshotError::DuplicateEdgeId(_))
        ));

        let mut bad_seq: Value = serde_json::from_str(&encode_snapshot(&base)).unwrap();
        bad_seq["next_node_seq"] = Value::from(4);
        assert!(matches!(
            decode_snapshot(&bad_seq.to_string()),
            Err(SnapshotError::InvalidSequence {
                field: "next_node_seq",
                value: 4,
                min_required: 5,
            })
        ));
    }

    #[test]
    fn decode_rejects_dangling_endpoint_type_mismatch_and_cycles() {
        let base = WorkflowGraph::sample();
        let mut dangling: Value = serde_json::from_str(&encode_snapshot(&base)).unwrap();
        dangling["edges"][0]["to_node"] = Value::String("node-missing".to_string());
        assert!(matches!(
            decode_snapshot(&dangling.to_string()),
            Err(SnapshotError::InvalidConnection(
                ConnectionError::MissingNode(_)
            ))
        ));

        let mut mismatch: Value = serde_json::from_str(&encode_snapshot(&base)).unwrap();
        mismatch["edges"][0]["to_node"] = Value::String("node-3".to_string());
        mismatch["edges"][0]["to_port"] = Value::String("record".to_string());
        assert!(matches!(
            decode_snapshot(&mismatch.to_string()),
            Err(SnapshotError::InvalidConnection(
                ConnectionError::TypeMismatch { .. }
            ))
        ));

        let mut graph = WorkflowGraph::new();
        let a = graph.add_node(NodeKind::Transform);
        let b = graph.add_node(NodeKind::Transform);
        assert!(graph.connect(&a, "record-out", &b, "record-in").is_ok());
        let mut cyclic: Value = serde_json::from_str(&encode_snapshot(&graph)).unwrap();
        cyclic["edges"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({
                "id": "edge-2",
                "from_node": b,
                "from_port": "record-out",
                "to_node": a,
                "to_port": "record-in"
            }));
        cyclic["next_edge_seq"] = Value::from(3);
        assert!(matches!(
            decode_snapshot(&cyclic.to_string()),
            Err(SnapshotError::InvalidConnection(
                ConnectionError::CycleDetected { .. }
            ))
        ));
    }
}
