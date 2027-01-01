//! Internal organisms tier crate for `ariadyne-ui`: composite workspace shells,
//! data tables, bento grids, carousels, agent chat, and interactive assemblies.

#[allow(unused_imports)]
pub(crate) use ariadyne_foundation::{
    AsChild, Controlled, Slot, attributes, controlled, event_helpers, form, id, motion, position,
    surface, theme,
};

pub mod ui;
