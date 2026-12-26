//! Motion: springs, outlines, timing and the user's settings.
//!
//! The pure parts carry the tests. Browser code is in `browser` and is only reached through the
//! hooks, which do nothing outside wasm; there components render their resting state.

pub(crate) mod animation;
mod body;
pub(crate) mod browser;
pub(crate) mod choreography;
mod clock;
pub(crate) mod geometry;
mod hooks;
mod preferences;
pub(crate) mod settings;
pub(crate) mod shapes;
pub mod theme_transition;

pub(crate) use hooks::{
    BROWSER, Channels, Stage, Surface, use_ambient_motion, use_behaviour, use_choreography,
    use_disclosure_height, use_live_behaviour, use_loop, use_motion_visibility,
    use_overlay_position_with_anchor_attrs,
};
pub use hooks::{
    Depth, FlowAppearanceKind, FlowKind, FlowOptions, Mount, OverlayAnchor, OverlayLayerConfig,
    capture_active_element, focus_first_or_self, focus_selector_or_first, focusable_descendants,
    restore_focus, trap_tab, use_depth, use_flow_appearance, use_flow_group, use_flow_press,
    use_morph, use_overlay_layer, use_overlay_position, use_overlay_position_anchor,
    use_scroll_lock, use_top_layer,
};
#[allow(unused_imports)]
pub(crate) use hooks::{GuidanceMotion, use_guidance_motion};
pub use preferences::*;
pub use settings::{
    FlowSettings, FlowVariant, MorphCategory, MorphConfig, MorphProfile, MotionMode,
    MotionSettings, PRODUCT_CATEGORIES, ProfileError, Settings, Tier, TierName,
};
