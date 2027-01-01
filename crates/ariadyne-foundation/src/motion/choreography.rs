//! The shared rhythm: how fast things enter, leave and settle, given the user's settings.

use super::{
    animation::Transition,
    settings::{FlowVariant, MotionMode, Settings},
};

/// Easing curves.
#[doc(hidden)]
#[allow(missing_docs)]
pub mod ease {
    use crate::motion::animation::Ease;

    pub const ENTER: Ease = [0.2, 0.8, 0.2, 1.0];
    pub const EXIT: Ease = [0.4, 0.0, 1.0, 1.0];
    pub const SETTLE: Ease = [0.2, 0.65, 0.25, 1.0];
    /// What the Motion library's `keyframes` uses when upstream names no easing.
    pub const IN_OUT: Ease = [0.42, 0.0, 0.58, 1.0];
    /// What Motion's `animateMotionValue` uses when upstream names no easing.
    pub const OUT: Ease = [0.0, 0.0, 0.58, 1.0];
}

/// Seconds.
#[doc(hidden)]
#[allow(missing_docs)]
pub mod duration {
    pub const QUICK: f64 = 0.16;
    pub const ENTER: f64 = 0.32;
    pub const EXIT: f64 = 0.18;
}

/// Stiffness, damping and mass.
#[doc(hidden)]
#[allow(missing_docs)]
pub mod spring {
    pub const RESPONSIVE: (f64, f64, f64) = (360.0, 32.0, 0.85);
    pub const EXPRESSIVE: (f64, f64, f64) = (260.0, 22.0, 1.0);
    pub const GENTLE: (f64, f64, f64) = (180.0, 28.0, 1.0);
}

/// A spring made `speed` times faster without changing its character.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn paced((stiffness, damping, mass): (f64, f64, f64), speed: f64) -> Transition {
    Transition::spring(stiffness * speed * speed, damping * speed, mass)
}

/// What a component needs to animate itself.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Choreography {
    /// Skip motion and show the final state.
    pub quiet: bool,
    pub transition: Transition,
}

impl Choreography {
    pub fn new(settings: &Settings, reduced: bool) -> Self {
        if reduced || settings.is_quiet() {
            return Self {
                quiet: true,
                transition: Transition::INSTANT,
            };
        }
        use FlowVariant::*;
        let spring = match settings.flow.variant {
            Jelly | Rubber | Drop | Pebble => spring::EXPRESSIVE,
            _ => spring::RESPONSIVE,
        };
        Self {
            quiet: false,
            transition: paced(spring, settings.flow.speed),
        }
    }
}

impl Settings {
    /// Motion is switched off, by either control.
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn is_quiet(&self) -> bool {
        self.motion.mode == MotionMode::Off || self.flow.variant == FlowVariant::Off
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::animation::Curve;

    /// Upstream's `choreography.test.ts`.
    #[test]
    fn off_and_reduced_motion_settle_while_speed_stays_responsive() {
        let settings = Settings::default();
        assert!(Choreography::new(&settings, true).transition.is_instant());
        let mut off = settings.clone();
        off.motion.mode = MotionMode::Off;
        assert!(Choreography::new(&off, false).quiet);
        let mut still = settings.clone();
        still.flow.variant = FlowVariant::Off;
        assert!(Choreography::new(&still, false).quiet);
        assert!(!Choreography::new(&settings, false).quiet);

        let stiffness =
            |settings: &Settings| match Choreography::new(settings, false).transition.curve {
                Curve::Spring { stiffness, .. } => stiffness,
                other => panic!("expected a spring, got {other:?}"),
            };
        let mut faster = settings.clone();
        faster.flow.speed = 2.0;
        assert!(stiffness(&faster) > stiffness(&settings));
    }
}
