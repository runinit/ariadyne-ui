//! Internal opt-in visual workflow graph editor crate for `ariadyne-ui`.
//!
//! Provides a pure, data-only DAG graph model with typed ports and cycle detection in [`model`],
//! a manual `serde_json::Value` versioned snapshot codec in [`codec`], bounded undo/redo history
//! in [`history`], and the interactive [`ui::WorkflowEditor`] component.

pub mod codec;
pub mod history;
pub mod model;
pub mod ui;
