//! Historical compatibility re-export wrapper for [`CompactDashboard`].
//!
//! Upstream `compact-dashboard.tsx` re-exports `CompactDashboard` and `CompactDashboardProps`
//! (aliased from `OrganismProps`) from `organism-composition`. Use
//! [`WorkSidePanel`](super::organism_composition::WorkSidePanel) for new work.

#[allow(deprecated)]
pub use super::organism_composition::{CompactDashboard, CompactDashboardProps};
