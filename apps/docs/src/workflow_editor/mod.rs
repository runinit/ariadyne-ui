//! Local visual workflow editor prototype hosted at `/workflow-editor`.
//!
//! Strictly data-only: builds, edits, validates, and snapshots typed node-and-edge automation
//! graphs without executing tasks or calling external services. Kept separate from the `/workflows`
//! reference-workflow showcase.

mod codec;
mod history;
mod model;
mod page;

pub(crate) use page::WorkflowEditor;
