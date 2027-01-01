//! Springs and eased tweens as functions of elapsed time, and the lane that retargets them.
//!
//! These follow the Motion library's own solver, which upstream uses, so a value at a given
//! millisecond is the same here and there. Springs of the morph engine are in `geometry`.

use super::geometry::js_round;

/// Control points of a cubic Bézier easing.
#[doc(hidden)]
#[allow(missing_docs)]
pub type Ease = [f64; 4];

/// How a value travels to its target. Times are in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Transition {
    pub curve: Curve,
    pub delay: f64,
    /// See [`Transition::native`].
    native: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub enum Curve {
    Spring {
        stiffness: f64,
        damping: f64,
        mass: f64,
    },
    Tween {
        duration: f64,
        ease: Ease,
    },
}

impl Transition {
    /// Arrive at once.
    pub const INSTANT: Self = Self::tween(0.0, super::choreography::ease::ENTER);

    pub const fn spring(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            curve: Curve::Spring {
                stiffness,
                damping,
                mass,
            },
            delay: 0.0,
            native: false,
        }
    }

    pub const fn tween(duration: f64, ease: Ease) -> Self {
        Self {
            curve: Curve::Tween { duration, ease },
            delay: 0.0,
            native: false,
        }
    }

    /// Motion lets the browser animate opacity and clip paths. It hands over a spring as straight
    /// lines between points about 10ms apart, so those are a little off the true curve. The browser
    /// solves an easing exactly, where Motion stops after a few steps.
    pub const fn native(self) -> Self {
        Self {
            native: true,
            ..self
        }
    }

    pub const fn after(self, delay: f64) -> Self {
        Self { delay, ..self }
    }

    pub fn is_instant(&self) -> bool {
        matches!(self.curve, Curve::Tween { duration: 0.0, .. })
    }
}

/// One journey from a value to a target.
#[derive(Clone, Copy, Debug)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Animation {
    curve: Curve,
    from: f64,
    to: f64,
    /// Units per second at the start.
    velocity: f64,
    /// Milliseconds.
    delay: f64,
    duration: f64,
    native: bool,
    /// The real journey of a native spring, whose own solver runs from 0 to 100.
    ends: Option<(f64, f64)>,
    /// Override rest threshold for `FollowAnimation` (`restDelta: 0.001, restSpeed: 0.01`).
    rest_delta: Option<f64>,
}

/// Motion samples a spring this often to find when it settles, and gives up here.
const PROBE: f64 = 50.0;
const LONGEST: f64 = 20_000.0;

impl Animation {
    pub fn new(from: f64, to: f64, velocity: f64, transition: Transition) -> Self {
        Self::build(from, to, velocity, transition, None)
    }

    /// Creates a spring matching `motion-dom`'s `FollowAnimation` thresholds (`restDelta: 0.001, restSpeed: 0.01`).
    pub fn new_follow(from: f64, to: f64, velocity: f64, transition: Transition) -> Self {
        Self::build(from, to, velocity, transition, Some(0.001))
    }

    fn build(
        from: f64,
        to: f64,
        velocity: f64,
        transition: Transition,
        rest_delta: Option<f64>,
    ) -> Self {
        let sampled = transition.native && matches!(transition.curve, Curve::Spring { .. });
        let ends = sampled.then_some((from, to));
        let (from, to) = if sampled { (0.0, 100.0) } else { (from, to) };
        let mut animation = Self {
            curve: transition.curve,
            from,
            to,
            velocity,
            delay: transition.delay * 1000.0,
            duration: 0.0,
            native: transition.native,
            ends,
            rest_delta,
        };
        animation.duration = match transition.curve {
            Curve::Tween { duration, .. } => duration * 1000.0,
            Curve::Spring { .. } if from == to && velocity == 0.0 => 0.0,
            Curve::Spring { .. } => {
                let mut t = 0.0;
                while t < LONGEST && !animation.settled(t) {
                    t += PROBE;
                }
                t
            }
        };
        animation
    }

    /// Whether the journey is over after `elapsed` milliseconds.
    pub fn done(&self, elapsed: f64) -> bool {
        elapsed - self.delay >= self.duration
    }

    pub fn sample(&self, elapsed: f64) -> f64 {
        let t = elapsed - self.delay;
        let (from, to) = self.ends.unwrap_or((self.from, self.to));
        if t < 0.0 {
            from
        } else if t >= self.duration {
            to
        } else if self.ends.is_some() {
            let gaps = js_round(self.duration / 10.0).max(2.0) - 1.0;
            let point = |i: f64| js_round(self.settling(self.duration * i / gaps) * 100.0) / 1e4;
            let at = t / self.duration * gaps;
            let (a, b) = (point(at.floor()), point(at.floor() + 1.0));
            from + (to - from) * (a + (b - a) * at.fract())
        } else {
            match self.curve {
                Curve::Tween { ease, .. } => {
                    let steps = if self.native { EXACT } else { MOTION };
                    self.from + (self.to - self.from) * solve(ease, t / self.duration, steps)
                }
                Curve::Spring { .. } => self.settling(t),
            }
        }
    }

    /// A spring's position, which snaps to the target once it is as good as there.
    fn settling(&self, t: f64) -> f64 {
        if self.settled(t) {
            self.to
        } else {
            self.spring(t).0
        }
    }

    pub fn analytical_velocity(&self, elapsed: f64) -> f64 {
        let t = elapsed - self.delay;
        if t <= 0.0 {
            self.velocity
        } else if matches!(self.curve, Curve::Spring { .. }) {
            self.spring(t).1 * 1000.0
        } else {
            0.0
        }
    }

    fn settled(&self, t: f64) -> bool {
        let (value, speed) = self.spring(t);
        let (rest_speed, rest_delta) = if let Some(rd) = self.rest_delta {
            (0.01, rd)
        } else if (self.to - self.from).abs() < 5.0 {
            (0.01, 0.005)
        } else {
            (2.0, 0.5)
        };
        speed.abs() * 1000.0 <= rest_speed && (self.to - value).abs() <= rest_delta
    }

    /// Position, and velocity per millisecond.
    fn spring(&self, t: f64) -> (f64, f64) {
        let Curve::Spring {
            stiffness,
            damping,
            mass,
        } = self.curve
        else {
            return (self.to, 0.0);
        };
        let ratio = damping / (2.0 * (stiffness * mass).sqrt());
        let undamped = (stiffness / mass).sqrt() / 1000.0;
        let decay = ratio * undamped;
        let delta = self.to - self.from;
        let velocity = -self.velocity / 1000.0;
        if ratio < 1.0 {
            let angular = undamped * (1.0 - ratio * ratio).sqrt();
            let a = (velocity + decay * delta) / angular;
            let envelope = (-decay * t).exp();
            let (sin, cos) = (angular * t).sin_cos();
            (
                self.to - envelope * (a * sin + delta * cos),
                envelope
                    * ((decay * a + delta * angular) * sin + (decay * delta - a * angular) * cos),
            )
        } else if ratio == 1.0 {
            let c = velocity + undamped * delta;
            let envelope = (-undamped * t).exp();
            (
                self.to - envelope * (delta + c * t),
                envelope * (undamped * c * t - velocity),
            )
        } else {
            let damped = undamped * (ratio * ratio - 1.0).sqrt();
            let (slow, fast) = (decay - damped, decay + damped);
            let p = (velocity + decay * delta) / damped;
            let (s, f) = (
                (delta + p) / 2.0 * (-slow * t).exp(),
                (delta - p) / 2.0 * (-fast * t).exp(),
            );
            (self.to - s - f, slow * s + fast * f)
        }
    }
}

/// Bisection steps: what Motion allows itself, and what leaves no error worth printing.
const MOTION: usize = 12;
const EXACT: usize = 40;

/// CSS `cubic-bezier`, as Motion solves it.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn bezier(ease: Ease, x: f64) -> f64 {
    solve(ease, x, MOTION)
}

fn solve([x1, y1, x2, y2]: Ease, x: f64, steps: usize) -> f64 {
    if x <= 0.0 || x >= 1.0 || (x1 == y1 && x2 == y2) {
        return x.clamp(0.0, 1.0);
    }
    let axis = |t: f64, a: f64, b: f64| {
        (((1.0 - 3.0 * b + 3.0 * a) * t + (3.0 * b - 6.0 * a)) * t + 3.0 * a) * t
    };
    let (mut low, mut high, mut t) = (0.0, 1.0, 0.0);
    for _ in 0..steps {
        t = low + (high - low) / 2.0;
        let error = axis(t, x1, x2) - x;
        if error.abs() <= 1e-7 {
            break;
        }
        if error > 0.0 { high = t } else { low = t }
    }
    axis(t, y1, y2)
}

/// A value that can be sent to a new target at any moment and keeps its speed when it is.
#[derive(Clone, Debug)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Lane {
    value: f64,
    updated: f64,
    /// The value one update earlier and when, for the speed of a retarget.
    previous: Option<(f64, f64)>,
    running: Option<(Animation, f64)>,
    next_target: Option<(f64, Transition)>,
}

/// Motion treats a value untouched for this long as standing still.
const STALE: f64 = 30.0;

impl Lane {
    pub fn new(value: f64) -> Self {
        Self {
            value,
            updated: 0.0,
            previous: None,
            running: None,
            next_target: None,
        }
    }

    pub fn get(&self) -> f64 {
        self.value
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    pub fn jump(&mut self, value: f64) {
        self.running = None;
        self.next_target = None;
        self.previous = None;
        self.value = value;
    }

    /// Sets `value` at `now` milliseconds while keeping the step's velocity for a following `to`.
    pub fn set(&mut self, value: f64, now: f64) {
        self.running = None;
        self.next_target = None;
        if self.updated != now {
            self.previous = Some((self.value, self.updated));
        }
        self.updated = now;
        self.value = value;
    }

    pub fn stop(&mut self) {
        self.running = None;
        self.next_target = None;
    }

    /// Heads for `target` from wherever the value is at `now` milliseconds.
    pub fn to(&mut self, target: f64, transition: Transition, now: f64) {
        self.next_target = None;
        self.tick(now);
        if transition.is_instant() && transition.delay == 0.0 {
            return self.jump(target);
        }
        let velocity = match self.previous {
            Some((value, at)) if now - self.updated <= STALE && self.updated > at => {
                (self.value - value) * 1000.0 / (self.updated - at).min(STALE)
            }
            _ => 0.0,
        };
        self.running = Some((
            Animation::new(self.value, target, velocity, transition),
            now,
        ));
    }

    /// Follows `target` with `FollowAnimation` semantics: starts immediately when idle, and
    /// steers on the next tick using analytical spring velocity when already running.
    pub fn follow(&mut self, target: f64, transition: Transition, now: f64) {
        if transition.is_instant() && transition.delay == 0.0 {
            return self.jump(target);
        }
        if self.running.is_some() {
            self.next_target = Some((target, transition));
            return;
        }
        if self.value == target {
            return;
        }
        let velocity = match self.previous {
            Some((value, at)) if now - self.updated <= STALE && self.updated > at => {
                (self.value - value) * 1000.0 / (self.updated - at).min(STALE)
            }
            _ => 0.0,
        };
        self.running = Some((
            Animation::new_follow(self.value, target, velocity, transition),
            now,
        ));
    }

    /// Moves to `now`. True when that finished the journey.
    pub fn tick(&mut self, now: f64) -> bool {
        let Some((animation, start)) = self.running else {
            return false;
        };
        let elapsed = js_round(now - start);
        let value = animation.sample(elapsed);
        let done = animation.done(elapsed);
        if self.updated != now {
            self.previous = Some((self.value, self.updated));
        }
        self.updated = now;
        self.value = value;
        if let Some((next_target, next_transition)) = self.next_target.take() {
            let velocity = animation.analytical_velocity(elapsed);
            self.running = Some((
                Animation::new_follow(value, next_target, velocity, next_transition),
                now,
            ));
            false
        } else if done {
            self.running = None;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETARGET: Transition = Transition::spring(260.0, 28.0, 1.0);

    /// Upstream's `choreography.test.ts`: retarget from the rendered value, then settle.
    #[test]
    fn retargeting_starts_from_the_rendered_value() {
        let mut lane = Lane::new(0.0);
        lane.to(100.0, RETARGET, 0.0);
        lane.tick(120.0);
        let interrupted = lane.get();
        assert!(interrupted > 0.0 && interrupted < 100.0, "{interrupted}");
        lane.to(-40.0, RETARGET, 120.0);
        assert_eq!(lane.get(), interrupted);
        assert!(lane.tick(3000.0));
        assert!((lane.get() + 40.0).abs() < 0.01);
        lane.to(20.0, Transition::tween(0.2, [0.4, 0.0, 1.0, 1.0]), 3000.0);
        lane.jump(7.0);
        assert!(!lane.tick(4000.0));
        assert_eq!(lane.get(), 7.0);
    }

    #[test]
    fn quiet_jumps_never_queue_motion() {
        let mut lane = Lane::new(0.0);
        lane.to(3.0, Transition::INSTANT, 0.0);
        assert_eq!((lane.get(), lane.is_running()), (3.0, false));
    }

    /// Values sampled from Motion 13.2.0's `spring` and `cubicBezier`.
    #[test]
    fn curves_match_the_motion_library() {
        for (stiffness, damping, mass, velocity, duration, expected) in SPRINGS {
            let animation = Animation::new(
                0.0,
                100.0,
                velocity,
                Transition::spring(stiffness, damping, mass),
            );
            assert_eq!(animation.duration, duration, "{stiffness} {damping}");
            for (t, value) in [16.0, 100.0, 250.0].into_iter().zip(expected) {
                assert!(
                    (animation.sample(t) - value).abs() < 1e-9,
                    "{stiffness} {damping} at {t}: {} {value}",
                    animation.sample(t)
                );
            }
        }
        for (ease, expected) in EASES {
            for (x, value) in [0.1, 0.5, 0.9].into_iter().zip(expected) {
                assert!((bezier(ease, x) - value).abs() < 1e-12);
            }
        }
    }

    /// 0.879634 is what Chromium computes for upstream's `MotionSurface` 160ms after it mounts.
    #[test]
    fn native_channels_follow_the_browser() {
        let spring = crate::motion::choreography::Choreography::new(&Default::default(), false);
        let value = |t| Animation::new(0.0, 1.0, 0.0, spring.transition.native()).sample(t);
        assert!((value(160.0) - 0.879634).abs() < 1e-5, "{}", value(160.0));
        assert!((value(48.0) - 0.270487).abs() < 1e-5, "{}", value(48.0));
        assert_eq!((value(0.0), value(5000.0)), (0.0, 1.0));
        // And 18.2466% for its clip path, 64ms into leaving.
        let exit = Transition::tween(0.18, [0.4, 0.0, 1.0, 1.0]).native();
        let value = Animation::new(0.0, 100.0, 0.0, exit).sample(64.0);
        assert!((value - 18.2466).abs() < 1e-4, "{value}");
    }

    #[test]
    fn follow_matches_motion_follow_animation() {
        let responsive = Transition::spring(360.0, 32.0, 0.85);
        let imp1 = (40.0_f64 / 896.0 * 0.85).tanh();
        let imp2 = (120.0_f64 / 64.0 * 0.85).tanh();
        let mut lane = Lane::new(0.0);
        lane.follow(imp1, responsive, 0.0);
        lane.follow(imp2, responsive, 64.0);
        // Queued target steers on the next tick (80ms) using analytical velocity.
        assert!(!lane.tick(80.0));
        assert!(!lane.tick(128.0));
        assert!(
            (lane.get() * 5.0 - 1.34089).abs() < 1e-4,
            "@64ms: {}",
            lane.get() * 5.0
        );
        // Timer sets target 0 at 184ms -> steers on next tick (192ms).
        lane.follow(0.0, responsive, 184.0);
        assert!(!lane.tick(192.0));
        assert!(!lane.tick(224.0));
        assert!(
            (lane.get() * 5.0 - 3.20150).abs() < 1e-4,
            "@160ms: {}",
            lane.get() * 5.0
        );
    }

    include!("testdata/curves.rs");
}
