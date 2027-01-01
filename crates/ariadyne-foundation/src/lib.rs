//! Internal foundation crate for `ariadyne-ui`.
//!
//! Owns the theme engine, surface geometry, overlay positioning, motion runtime, and shared
//! control primitives re-exported through `ariadyne-ui`.

#[doc(hidden)]
#[allow(missing_docs)]
pub mod attributes;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod controlled;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod event_helpers;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod form;
pub mod form_state;
pub mod hooks;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod id;
pub mod motion;
pub mod position;
pub mod surface;
pub mod theme;

pub use attributes::{AsChild, Slot};
pub use controlled::Controlled;
