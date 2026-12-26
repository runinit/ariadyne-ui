//! Re-export wrapper for [`ConversationPanel`] and [`ConversationPanelProps`].
//!
//! Mirrors upstream `registry/cojeev/ui/conversation-panel.tsx`, exposing the studio
//! conversation composition implemented in [`super::organism_composition`].

pub use super::organism_composition::{ConversationPanel, ConversationPanelProps};
