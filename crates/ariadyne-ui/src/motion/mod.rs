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
#[cfg(feature = "morph-metrics")]
pub mod metrics;
mod preferences;
pub(crate) mod settings;
pub(crate) mod shapes;
pub mod theme_transition;

pub use browser::priority::{
    DecorativeResumeGuard, ForegroundYieldGuard, acquire_foreground_yield, decorative_yielded,
    on_decorative_resume,
};
pub(crate) use hooks::{
    BROWSER, Channels, Surface, use_behaviour, use_choreography, use_disclosure_height,
    use_live_behaviour, use_loop, use_motion_visibility,
};
pub use hooks::{
    Depth, FlowAppearanceKind, FlowKind, FlowOptions, Mount, OverlayAnchor, OverlayLayerConfig,
    capture_active_element, focus_first_or_self, focus_selector_or_first, focusable_descendants,
    restore_focus, trap_tab, use_body_pointer_events_none, use_depth, use_flow_appearance,
    use_flow_group, use_flow_press, use_morph, use_overlay_layer, use_overlay_position,
    use_overlay_position_anchor, use_scroll_lock, use_top_layer,
};
#[cfg(feature = "overlays")]
pub(crate) use hooks::{
    PointerGestureResetGuard, arm_pointer_gesture_reset, arm_pointer_gesture_reset_for_pointer,
    focus_no_scroll, use_closing_wrapper_passthrough, use_modal_pointer_shield,
    use_overlay_position_with_anchor_attrs,
};
#[cfg(feature = "effects")]
pub(crate) use hooks::{Stage, use_ambient_motion, use_guidance_motion};
pub use preferences::*;
pub use settings::{
    FlowSettings, FlowVariant, MorphCategory, MorphConfig, MorphProfile, MotionMode,
    MotionSettings, PRODUCT_CATEGORIES, ProfileError, Settings, Tier, TierName,
};
