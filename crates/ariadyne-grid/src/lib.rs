//! Internal editable data grid crate for `ariadyne-ui`.
//!
//! Provides pure dual-axis virtualization, sticky column pinning, sorting, range selection,
//! TSV serialization, and fill-down helpers in [`model`], plus the non-generic
//! [`ui::EditableDataGrid`] component.

pub mod model;
pub mod ui;
