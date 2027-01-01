//! Independent presentation axes (density and motion policy) and composable presets.
//!
//! Colour themes, density, motion policy, and surface geometry change independently so
//! overriding one axis never resets the others.

use super::ThemePreferences;
use crate::surface::SurfaceStyle;

/// Layout density tightening spacing and control rhythm without changing colour or motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Density {
    /// Authored default spacing and control sizes.
    #[default]
    Standard,
    /// Tightened spacing and control sizes for denser views.
    Compact,
}

impl Density {
    /// Every density value, in declaration order.
    pub const ALL: &[Self] = &[Self::Standard, Self::Compact];

    /// The attribute value written to `data-density`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Compact => "compact",
        }
    }

    /// Parses a `data-density` attribute or preference string.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "standard" => Some(Self::Standard),
            "compact" => Some(Self::Compact),
            _ => None,
        }
    }
}

/// Independent motion policy applied to a subtree without affecting colour or density.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MotionPolicy {
    /// Inherit the enclosing motion policy (or the platform default).
    #[default]
    Inherit,
    /// Use full authored motion.
    Full,
    /// Keep motion subtle and gliding.
    Subtle,
    /// Disable non-essential motion while preserving readable focus and state.
    Reduced,
}

impl MotionPolicy {
    /// Every motion policy value, in declaration order.
    pub const ALL: &[Self] = &[Self::Inherit, Self::Full, Self::Subtle, Self::Reduced];

    /// The attribute value written to `data-motion-policy`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Inherit => "inherit",
            Self::Full => "full",
            Self::Subtle => "subtle",
            Self::Reduced => "reduced",
        }
    }

    /// Parses a `data-motion-policy` attribute or preference string.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "inherit" => Some(Self::Inherit),
            "full" => Some(Self::Full),
            "subtle" => Some(Self::Subtle),
            "reduced" => Some(Self::Reduced),
            _ => None,
        }
    }

    /// The optional `data-flow` attribute pin for this policy.
    #[must_use]
    pub const fn data_flow_attr(self) -> Option<&'static str> {
        match self {
            Self::Reduced => Some("off"),
            Self::Subtle => Some("glide"),
            Self::Full | Self::Inherit => None,
        }
    }

    /// The optional `data-motion` attribute pin for this policy.
    #[must_use]
    pub const fn data_motion_attr(self) -> Option<&'static str> {
        match self {
            Self::Reduced => Some("off"),
            Self::Full | Self::Subtle | Self::Inherit => None,
        }
    }
}

/// Fully resolved presentation axes after inheriting unspecified values.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResolvedPresentation {
    /// Effective layout density.
    pub density: Density,
    /// Effective motion policy.
    pub motion: MotionPolicy,
    /// Optional control surface geometry override.
    pub surface: Option<SurfaceStyle>,
}

impl ResolvedPresentation {
    /// Resolves each axis from explicit props, preset, local preferences, parent, then defaults.
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn resolve_presentation_axes(
        explicit_density: Option<Density>,
        explicit_motion: Option<MotionPolicy>,
        explicit_surface: Option<SurfaceStyle>,
        preset: Option<PresentationPreset>,
        local_prefs: Option<&ThemePreferences>,
        parent: Option<Self>,
    ) -> Self {
        let mut inherited = parent.unwrap_or_default();
        if let Some(prefs) = local_prefs {
            inherited.density = prefs.density;
            inherited.motion = prefs.motion;
        }
        let explicit = PresentationPreset {
            density: explicit_density,
            motion: explicit_motion,
            surface: explicit_surface,
        };
        explicit.resolve(preset.unwrap_or_default().resolve(inherited))
    }
}

/// A partial presentation preset whose unset axes inherit from the enclosing presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PresentationPreset {
    /// Optional density override.
    pub density: Option<Density>,
    /// Optional motion policy override.
    pub motion: Option<MotionPolicy>,
    /// Optional control surface geometry override.
    pub surface: Option<SurfaceStyle>,
}

impl PresentationPreset {
    /// Sets only the density axis.
    #[must_use]
    pub const fn with_density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    /// Sets only the motion policy axis.
    #[must_use]
    pub const fn with_motion(mut self, motion: MotionPolicy) -> Self {
        self.motion = Some(motion);
        self
    }

    /// Sets only the surface geometry axis.
    #[must_use]
    pub const fn with_surface(mut self, surface: SurfaceStyle) -> Self {
        self.surface = Some(surface);
        self
    }

    /// Resolves every set axis while inheriting unset axes from `inherited`.
    #[must_use]
    pub fn resolve(self, inherited: ResolvedPresentation) -> ResolvedPresentation {
        ResolvedPresentation {
            density: self.density.unwrap_or(inherited.density),
            motion: self.motion.unwrap_or(inherited.motion),
            surface: self.surface.or(inherited.surface),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surface::CornerSpec;

    #[test]
    fn absent_preferences_inherit_but_local_defaults_reset_density_and_motion() {
        let parent = ResolvedPresentation {
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
            surface: Some(SurfaceStyle::square()),
        };
        let resolve = |local, parent| {
            ResolvedPresentation::resolve_presentation_axes(None, None, None, None, local, parent)
        };
        assert_eq!(resolve(None, None), ResolvedPresentation::default());
        assert_eq!(resolve(None, Some(parent)), parent);
        assert_eq!(
            resolve(Some(&ThemePreferences::default()), Some(parent)),
            ResolvedPresentation {
                density: Density::Standard,
                motion: MotionPolicy::Inherit,
                surface: parent.surface,
            }
        );
    }

    #[test]
    fn explicit_and_preset_axes_override_only_their_own_preferences_or_surface() {
        let local = ThemePreferences {
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
            ..ThemePreferences::default()
        };
        let parent = ResolvedPresentation {
            motion: MotionPolicy::Full,
            surface: Some(SurfaceStyle::square()),
            ..ResolvedPresentation::default()
        };
        let resolve = |density, motion, surface, preset| {
            ResolvedPresentation::resolve_presentation_axes(
                density,
                motion,
                surface,
                Some(preset),
                Some(&local),
                Some(parent),
            )
        };
        let preset = PresentationPreset::default().with_surface(SurfaceStyle::soft());
        let preferred = ResolvedPresentation {
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
            surface: preset.surface,
        };
        assert_eq!(resolve(None, None, None, preset), preferred);
        let preset = preset.with_motion(MotionPolicy::Subtle);
        let subtle = ResolvedPresentation {
            motion: MotionPolicy::Subtle,
            ..preferred
        };
        assert_eq!(resolve(None, None, None, preset), subtle);
        let preset = preset.with_density(Density::Standard);
        let standard = ResolvedPresentation {
            density: Density::Standard,
            ..subtle
        };
        assert_eq!(resolve(None, None, None, preset), standard);
        assert_eq!(resolve(Some(Density::Compact), None, None, preset), subtle);
        assert_eq!(
            resolve(None, Some(MotionPolicy::Inherit), None, preset),
            ResolvedPresentation {
                motion: MotionPolicy::Inherit,
                ..standard
            }
        );
        let cut = Some(SurfaceStyle::cut_diagonal(8.0));
        assert_eq!(
            resolve(None, None, cut, preset),
            ResolvedPresentation {
                surface: cut,
                ..standard
            }
        );
    }

    #[test]
    fn density_and_motion_names_round_trip() {
        for density in Density::ALL {
            assert_eq!(Density::parse(density.as_str()), Some(*density));
        }
        assert_eq!(Density::parse("narrow"), None);

        for motion in MotionPolicy::ALL {
            assert_eq!(MotionPolicy::parse(motion.as_str()), Some(*motion));
        }
        assert_eq!(MotionPolicy::parse("wild"), None);
    }

    #[test]
    fn motion_policy_data_attributes_match_contract() {
        assert_eq!(MotionPolicy::Inherit.data_flow_attr(), None);
        assert_eq!(MotionPolicy::Inherit.data_motion_attr(), None);
        assert_eq!(MotionPolicy::Full.data_flow_attr(), None);
        assert_eq!(MotionPolicy::Full.data_motion_attr(), None);
        assert_eq!(MotionPolicy::Subtle.data_flow_attr(), Some("glide"));
        assert_eq!(MotionPolicy::Subtle.data_motion_attr(), None);
        assert_eq!(MotionPolicy::Reduced.data_flow_attr(), Some("off"));
        assert_eq!(MotionPolicy::Reduced.data_motion_attr(), Some("off"));
    }

    #[test]
    fn preset_overrides_one_axis_and_preserves_every_other_axis() {
        let surface = SurfaceStyle::new(CornerSpec::cut_diagonal(8.0));
        let inherited = ResolvedPresentation {
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
            surface: Some(surface),
        };

        assert_eq!(
            PresentationPreset::default()
                .with_density(Density::Standard)
                .resolve(inherited),
            ResolvedPresentation {
                density: Density::Standard,
                ..inherited
            }
        );
        assert_eq!(
            PresentationPreset::default()
                .with_motion(MotionPolicy::Subtle)
                .resolve(inherited),
            ResolvedPresentation {
                motion: MotionPolicy::Subtle,
                ..inherited
            }
        );
        let other_surface = SurfaceStyle::soft().rigid();
        assert_eq!(
            PresentationPreset::default()
                .with_surface(other_surface)
                .resolve(inherited),
            ResolvedPresentation {
                surface: Some(other_surface),
                ..inherited
            }
        );
        assert_eq!(PresentationPreset::default().resolve(inherited), inherited);
    }
}
