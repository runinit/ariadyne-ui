//! Cojeev UI for Dioxus.
//!
//! Render [`CojeevStyles`] once near the root, then use any component from [`ui`].

mod attributes;
pub mod motion;
pub mod position;
mod styles;
pub mod ui;

pub use attributes::{AsChild, Slot};
pub use styles::CojeevStyles;

/// Common crate-level types and stylesheet component for quick imports.
pub mod prelude {
    pub use crate::attributes::{AsChild, Slot};
    pub use crate::position::{Align, Padding, Side, Sticky};
    pub use crate::styles::CojeevStyles;
}
