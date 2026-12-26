//! Re-exports the compact [`ActionDock`] composition from [`super::organism_composition`].
//!
//! Matches upstream's `registry/cojeev/ui/action-dock.tsx` wrapper with no separate CSS sidecar.
//! Both [`ActionDock`] and [`ActionDockProps`] are also re-exported at the `ariadyne_ui::ui` root
//! via `pub use organism_composition::*;`.

pub use super::organism_composition::{ActionDock, ActionDockProps};
