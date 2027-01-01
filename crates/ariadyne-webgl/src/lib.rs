//! Internal WebGL tier crate for `ariadyne-ui`: living shaders, interactive
//! sculptures, SVG extrusion, orbit controls, and 3D shape scenes.

#[allow(unused_imports)]
pub(crate) use ariadyne_foundation::{
    AsChild, Controlled, Slot, attributes, controlled, event_helpers, form, id, motion, position,
    surface, theme,
};

pub mod ui;
