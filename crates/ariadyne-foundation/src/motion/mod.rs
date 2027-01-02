//! Motion: springs, outlines, timing and the user's settings.
//!
//! The pure parts carry the tests. Browser code is in `browser` and is only reached through the
//! hooks, which do nothing outside wasm; there components render their resting state.

#[doc(hidden)]
#[allow(missing_docs)]
pub mod animation;
mod body;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod browser;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod choreography;
mod clock;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod geometry;
mod hooks;
#[cfg(feature = "morph-metrics")]
pub mod metrics;
mod preferences;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod settings;
#[doc(hidden)]
#[allow(missing_docs)]
pub mod shapes;
pub mod theme_transition;

pub use browser::priority::{
    DecorativeResumeGuard, ForegroundYieldGuard, acquire_foreground_yield, decorative_yielded,
    on_decorative_resume,
};
#[doc(hidden)]
pub use hooks::{
    BROWSER, Channels, PreferencesGuard, Surface, on_page_preferences, use_behaviour,
    use_choreography, use_disclosure_height, use_live_behaviour, use_loop, use_motion_visibility,
};
pub use hooks::{
    Depth, FlowAppearanceKind, FlowKind, FlowOptions, Mount, OverlayAnchor, OverlayLayerConfig,
    capture_active_element, focus_first_or_self, focus_selector_or_first, focusable_descendants,
    restore_focus, trap_tab, use_body_pointer_events_none, use_depth, use_flow_appearance,
    use_flow_group, use_flow_press, use_morph, use_overlay_layer, use_overlay_position,
    use_overlay_position_anchor, use_scroll_lock, use_top_layer,
};
#[doc(hidden)]
pub use hooks::{
    PointerGestureResetGuard, arm_pointer_gesture_reset, arm_pointer_gesture_reset_for_pointer,
    focus_no_scroll, use_closing_wrapper_passthrough, use_modal_pointer_shield,
    use_overlay_position_with_anchor_attrs, use_position_options,
};
#[doc(hidden)]
pub use hooks::{Stage, use_ambient_motion, use_guidance_motion};
pub use preferences::*;
pub use settings::{
    FlowSettings, FlowVariant, MorphCategory, MorphConfig, MorphProfile, MotionMode,
    MotionSettings, PRODUCT_CATEGORIES, ProfileError, Settings, Tier, TierName,
};

/// Parses the explicit alpha component of a CSS Color 4 or legacy `rgba`/`hsla` function.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn parse_css_alpha(paint: &str) -> Option<f64> {
    let trimmed = paint.trim();
    let (func, rest) = trimmed.split_once('(')?;
    let (inner, _) = rest.rsplit_once(')')?;
    let raw = if let Some((_, slash)) = inner.rsplit_once('/') {
        slash.trim()
    } else if func.eq_ignore_ascii_case("rgba") || func.eq_ignore_ascii_case("hsla") {
        let mut parts = inner.split(',');
        let _ = (parts.next()?, parts.next()?, parts.next()?);
        let alpha = parts.next()?;
        if parts.next().is_some() {
            return None;
        }
        alpha.trim()
    } else {
        return None;
    };
    let alpha = if let Some(percent) = raw.strip_suffix('%') {
        percent.trim().parse::<f64>().ok()? / 100.0
    } else {
        raw.parse::<f64>().ok()?
    };
    alpha.is_finite().then_some(alpha)
}

#[cfg(test)]
mod tests {
    use super::parse_css_alpha;

    #[test]
    fn parse_css_alpha_handles_modern_and_legacy_color_functions() {
        assert_eq!(parse_css_alpha("oklab(0 0 0 / 0)"), Some(0.0));
        assert_eq!(parse_css_alpha("oklch(0 0 0 / 0%)"), Some(0.0));
        assert_eq!(parse_css_alpha("oklch(0.5 0.1 120 / 50%)"), Some(0.5));
        assert_eq!(parse_css_alpha("color(srgb 0 0 0 / 0)"), Some(0.0));
        assert_eq!(parse_css_alpha("color(srgb 1 0 0 / 0.0)"), Some(0.0));
        assert_eq!(parse_css_alpha("rgba(0, 0, 0, 0)"), Some(0.0));
        assert_eq!(parse_css_alpha("rgba(0, 0, 0, 0.2)"), Some(0.2));
        assert_eq!(parse_css_alpha("hsla(0, 0%, 0%, 0%)"), Some(0.0));
        assert_eq!(parse_css_alpha("rgb(240, 164, 204)"), None);
        assert_eq!(parse_css_alpha("oklab(0.360425 -0.00021 -0.00764)"), None);
        assert_eq!(parse_css_alpha("oklab(0 0 0 / NaN)"), None);
    }
}
