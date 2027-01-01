//! Internal primitives tier crate for `ariadyne-ui`: core UI controls, typography,
//! icons, shapes, and reusable workflow [`blocks`].

pub(crate) use ariadyne_foundation::{
    Controlled, attributes, controlled, event_helpers, form, hooks, id, motion, surface, theme,
};

pub mod blocks;
pub mod ui;

/// Internal cross-tier bridge for downstream `ariadyne-*` workspace crates.
#[doc(hidden)]
#[allow(missing_docs)]
pub mod __internal {
    pub use crate::ui::selector::{
        SelectorGlyph, SelectorGlyphProps, SelectorIndicator, SelectorKind, SelectorShape,
        SelectorSize, SelectorState, SelectorTone, selector_styles,
    };

    pub fn field_appearance_name(appearance: crate::ui::FieldAppearance) -> &'static str {
        appearance.name()
    }

    pub fn selector_shape_name(shape: SelectorShape) -> &'static str {
        shape.name()
    }

    pub fn use_local_quiet() -> (crate::motion::Mount, dioxus::prelude::ReadSignal<bool>) {
        crate::ui::living_link::use_local_quiet()
    }
}
