//! Internal charts tier crate for `ariadyne-ui`: cartesian and circular charts,
//! chart geometry helpers, mark motion, and controlled tooltips.

#[allow(unused_imports)]
pub(crate) use ariadyne_foundation::{
    AsChild, Controlled, Slot, attributes, controlled, event_helpers, form, id, motion, position,
    surface, theme,
};

pub mod ui;
