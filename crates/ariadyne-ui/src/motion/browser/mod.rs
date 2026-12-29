//! The part of the motion engine that touches the page.
//!
//! Everything started here is owned by a guard that undoes it when dropped.

pub(crate) mod category;
pub(crate) mod clipboard;
pub(crate) mod depth;
pub(crate) mod disclosure;
pub(crate) mod dom;
#[cfg(feature = "effects")]
pub(crate) mod float_layer;
pub(crate) mod flow;
pub(crate) mod flow_group;
pub(crate) mod flow_presence;
pub(crate) mod frame;
pub(crate) mod lane;
pub(crate) mod morph;
mod morph_paint;
pub(crate) mod overlay;
pub(crate) mod position;
pub(crate) mod press;
pub(crate) mod priority;
pub(crate) mod store;
pub(crate) mod surface;
pub(crate) mod timer;
