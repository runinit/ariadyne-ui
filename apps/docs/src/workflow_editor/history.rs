//! Bounded undo/redo snapshot stack for [`WorkflowGraph`].
//!
//! Storing whole graph snapshots guarantees exact restoration of stable node/edge IDs, labels,
//! descriptions, coordinates, and sequence counters across atomic node+edges deletion.

use super::model::WorkflowGraph;
use std::collections::VecDeque;

/// Maximum number of snapshots retained in each undo/redo stack.
pub(crate) const MAX_HISTORY_DEPTH: usize = 100;

/// Bounded undo/redo history for local workflow graph editing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct WorkflowHistory {
    undo_stack: VecDeque<WorkflowGraph>,
    redo_stack: Vec<WorkflowGraph>,
}

impl WorkflowHistory {
    /// Creates an empty history stack.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Records `previous` before a mutation, clears the redo branch, and caps undo depth at
    /// [`MAX_HISTORY_DEPTH`].
    pub(crate) fn push_undo(&mut self, previous: WorkflowGraph) {
        self.redo_stack.clear();
        self.undo_stack.push_back(previous);
        while self.undo_stack.len() > MAX_HISTORY_DEPTH {
            self.undo_stack.pop_front();
        }
    }

    /// Pops the latest undo snapshot while saving `current` onto the redo stack.
    pub(crate) fn undo(&mut self, current: WorkflowGraph) -> Option<WorkflowGraph> {
        let previous = self.undo_stack.pop_back()?;
        self.redo_stack.push(current);
        while self.redo_stack.len() > MAX_HISTORY_DEPTH {
            self.redo_stack.remove(0);
        }
        Some(previous)
    }

    /// Pops the latest redo snapshot while saving `current` onto the undo stack.
    pub(crate) fn redo(&mut self, current: WorkflowGraph) -> Option<WorkflowGraph> {
        let next = self.redo_stack.pop()?;
        self.undo_stack.push_back(current);
        while self.undo_stack.len() > MAX_HISTORY_DEPTH {
            self.undo_stack.pop_front();
        }
        Some(next)
    }

    /// Clears both undo and redo stacks.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// Number of undo steps currently available.
    #[must_use]
    pub(crate) fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    /// Number of redo steps currently available.
    #[must_use]
    pub(crate) fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    /// Whether at least one undo step is available.
    #[must_use]
    pub(crate) fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Whether at least one redo step is available.
    #[must_use]
    pub(crate) fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow_editor::model::NodeKind;

    #[test]
    fn push_undo_redo_and_branch_clear() {
        let mut history = WorkflowHistory::new();
        let mut graph = WorkflowGraph::sample();

        history.push_undo(graph.clone());
        let added = graph.add_node(NodeKind::Notify);
        assert_eq!(history.undo_depth(), 1);
        assert_eq!(history.redo_depth(), 0);
        assert!(history.can_undo());
        assert!(!history.can_redo());

        let undone = history.undo(graph.clone()).unwrap();
        assert!(undone.node(&added).is_none());
        assert_eq!(history.undo_depth(), 0);
        assert_eq!(history.redo_depth(), 1);

        let redone = history.redo(undone.clone()).unwrap();
        assert!(redone.node(&added).is_some());
        assert_eq!(history.undo_depth(), 1);
        assert_eq!(history.redo_depth(), 0);

        let undone_again = history.undo(redone).unwrap();
        assert!(history.can_redo());
        history.push_undo(undone_again);
        assert!(!history.can_redo());
        assert_eq!(history.redo_depth(), 0);
    }

    #[test]
    fn atomic_delete_undo_redo_preserves_exact_ids_and_edges() {
        let mut history = WorkflowHistory::new();
        let mut graph = WorkflowGraph::sample();
        let _ = graph.move_node("node-2", 356, 180);
        let _ = graph.update_node_meta("node-2", "Custom Map", "Edited text");

        let before_delete = graph.clone();
        history.push_undo(before_delete.clone());
        assert!(graph.delete_node_atomic("node-2").is_some());
        assert_eq!(graph.nodes.len(), 3);
        assert_eq!(graph.edges.len(), 1);

        let restored = history.undo(graph).unwrap();
        assert_eq!(restored, before_delete);
        assert!(restored.edge("edge-1").is_some());
        assert!(restored.edge("edge-2").is_some());

        let re_deleted = history.redo(restored).unwrap();
        assert_eq!(re_deleted.nodes.len(), 3);
        assert_eq!(re_deleted.edges.len(), 1);
    }

    #[test]
    fn history_depth_is_capped_at_max_history_depth() {
        let mut history = WorkflowHistory::new();
        let mut graph = WorkflowGraph::new();
        for _ in 0..(MAX_HISTORY_DEPTH + 25) {
            history.push_undo(graph.clone());
            let _ = graph.add_node(NodeKind::Transform);
        }
        assert_eq!(history.undo_depth(), MAX_HISTORY_DEPTH);
        let oldest = {
            let mut cursor = graph;
            let mut last = cursor.clone();
            while let Some(prev) = history.undo(cursor) {
                last = prev.clone();
                cursor = prev;
            }
            last
        };
        assert_eq!(oldest.nodes.len(), 25);
        assert_eq!(history.undo_depth(), 0);
        assert_eq!(history.redo_depth(), MAX_HISTORY_DEPTH);
        history.clear();
        assert!(!history.can_undo());
        assert!(!history.can_redo());
    }
}
