//! One morphing outline: how pointer, press, focus and time bend it. Pure; `morph` draws it.

use super::{
    geometry::{Rim, Spring, rim, write_path},
    settings::{MorphConfig, Tier, TierName},
};
use std::f64::consts::PI;

/// The host's box in the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Bounds {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Bounds {
    pub fn right(&self) -> f64 {
        self.left + self.width
    }
    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }
    pub fn near(&self, (x, y): (f64, f64), margin: f64) -> bool {
        x > self.left - margin
            && x < self.right() + margin
            && y > self.top - margin
            && y < self.bottom() + margin
    }
}

/// Where the pointer sits when it is nowhere.
#[doc(hidden)]
#[allow(missing_docs)]
pub const AWAY: (f64, f64) = (-1e4, -1e4);

#[derive(Clone, Debug)]
struct Lobe {
    centre: f64,
    amount: f64,
    width: f64,
}

/// What [`Body::step`] drew.
#[derive(Clone, Debug, Default)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Frame {
    pub d: String,
    pub points: Vec<(f64, f64)>,
    pub press: f64,
    pub active: bool,
}

#[derive(Clone, Debug)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Body {
    pub tier: Tier,
    pub tier_name: TierName,
    pub seed: f64,
    pub w: f64,
    pub h: f64,
    pub base: Rim,
    pub bounds: Bounds,
    pub lobe: Spring,
    arc: Spring,
    hold: Spring,
    pub press: Spring,
    direction: (Spring, Spring),
    pub ripple: f64,
    pub jiggle: f64,
    jiggle_arc: f64,
    merge_time: f64,
    pub inside: bool,
    pub near: bool,
    pub focus: bool,
    lobes: Option<Vec<Lobe>>,
    drawn: Option<(f64, Frame)>,
    /// Retained geometry scratch reused across frames after `rewind` clears `drawn`.
    scratch: Option<Frame>,
}

impl Body {
    pub fn new(tier: Tier, tier_name: TierName, seed: f64) -> Self {
        Self {
            tier,
            tier_name,
            seed,
            w: 0.0,
            h: 0.0,
            base: rim(1.0, 1.0, 0.5, 2.5),
            bounds: Bounds {
                left: 0.0,
                top: 0.0,
                width: 1.0,
                height: 1.0,
            },
            lobe: Spring::new(90.0, 0.9),
            arc: Spring::new(26.0, 1.0),
            hold: Spring::new(55.0, 1.0),
            press: Spring::new(140.0, 0.9),
            direction: (Spring::new(40.0, 1.0), Spring::new(40.0, 1.0)),
            ripple: 0.0,
            jiggle: 0.0,
            jiggle_arc: 0.0,
            merge_time: 0.0,
            inside: false,
            near: false,
            focus: false,
            lobes: None,
            drawn: None,
            scratch: None,
        }
    }

    /// Back to rest at once.
    pub fn rewind(&mut self) {
        for spring in [
            &mut self.lobe,
            &mut self.arc,
            &mut self.hold,
            &mut self.press,
            &mut self.direction.0,
            &mut self.direction.1,
        ] {
            spring.rewind();
        }
        (self.jiggle, self.ripple, self.merge_time) = (0.0, 0.0, 0.0);
        (self.inside, self.near, self.focus) = (false, false, false);
        self.lobes = None;
        if let Some((_, frame)) = self.drawn.take() {
            self.scratch = Some(frame);
        }
    }

    /// Forgets the drawn lobes, after a resize.
    pub fn reshape(&mut self) {
        self.lobes = None;
    }

    /// Advances by `dt` seconds and draws. `time` is in seconds. `throttle` lets a resting body
    /// reuse its last frame for up to 250ms.
    #[cfg(test)]
    pub fn step(
        &mut self,
        pointer: (f64, f64),
        dt: f64,
        time: f64,
        cfg: &MorphConfig,
        still: bool,
        throttle: bool,
    ) -> Frame {
        let reused = self.step_in_place(pointer, dt, time, cfg, still, throttle, false);
        let Some(frame) = self.last_frame() else {
            return Frame::default();
        };
        if reused {
            Frame {
                active: false,
                ..frame.clone()
            }
        } else {
            frame.clone()
        }
    }

    /// Returns the most recently computed or reused frame.
    pub fn last_frame(&self) -> Option<&Frame> {
        self.drawn.as_ref().map(|(_, frame)| frame)
    }

    fn time_invariant(&self, cfg: &MorphConfig, still: bool) -> bool {
        let tier = &self.tier;
        still
            || !(cfg.rest && tier.amp != 0.0
                || tier.depth != 0.0 && tier.lobes != 0.0 && cfg.drift != 0.0)
    }

    /// Scroll cannot rely on frame age or offscreen status. Require exact rest so even
    /// a moving arc or direction has zero weight. The step still tests the new bounds.
    pub(super) fn can_throttle_scroll(&self, cfg: &MorphConfig, still: bool) -> bool {
        self.time_invariant(cfg, still)
            && self.last_frame().is_some_and(|frame| !frame.active)
            && !self.focus
            && self.lobe.x == 0.0
            && self.lobe.v == 0.0
            && self.hold.x == 0.0
            && self.hold.v == 0.0
            && self.press.x == 0.0
            && self.press.v == 0.0
    }

    /// Advances by `dt` seconds and stores the frame in place without cloning. Returns `true`
    /// when the cached frame was reused without recomputing geometry.
    #[expect(
        clippy::too_many_arguments,
        reason = "mirrors Body::step with offscreen reuse context"
    )]
    pub fn step_in_place(
        &mut self,
        pointer: (f64, f64),
        dt: f64,
        time: f64,
        cfg: &MorphConfig,
        still: bool,
        throttle: bool,
        offscreen: bool,
    ) -> bool {
        let (tier, base) = (&self.tier, &self.base);
        let per = base.perimeter;
        let m = self.w.min(self.h);
        let bounds = self.bounds;
        let (sx, sy) = (self.w / bounds.width, self.h / bounds.height);
        let (cx, cy) = (
            (pointer.0 - bounds.left) * sx,
            (pointer.1 - bounds.top) * sy,
        );
        let has =
            pointer.0 > -1e3 && !still && tier.reach > 0.0 && bounds.near(pointer, tier.range);

        // The outline point nearest the pointer.
        let (mut nearest, mut nearest_sq) = (0, 1e9);
        if has {
            for (i, q) in base.samples.iter().enumerate().step_by(2) {
                let sq = (q.x - cx).powi(2) + (q.y - cy).powi(2);
                if sq < nearest_sq {
                    (nearest, nearest_sq) = (i, sq);
                }
            }
        }
        let inside = has && cx > 0.0 && cx < self.w && cy > 0.0 && cy < self.h;
        let distance = nearest_sq.sqrt();
        let near = has && !inside && distance < tier.range;
        if near || inside {
            let q = base.samples[nearest];
            self.arc.to = self.arc.x + shortest(q.arc - self.arc.x, per);
            let (dx, dy) = (cx - q.x, cy - q.y);
            let length = nonzero(dx.hypot(dy));
            self.direction.0.to = dx / length;
            self.direction.1.to = dy / length;
        }
        self.lobe.to = if near && cfg.reach {
            tier.reach * (0.5 * (1.0 - (PI * (1.0 - distance / tier.range)).cos())).powf(cfg.curve)
        } else {
            0.0
        };
        self.arc.k = cfg.arc_k;
        self.hold.k = cfg.hold_k;
        self.press.k = if self.press.to != 0.0 {
            260.0
        } else {
            cfg.press_k
        };
        if self.merge_time > 0.0 {
            self.merge_time -= dt;
            (self.lobe.z, self.lobe.k) = (cfg.merge_z, 105.0);
        } else {
            (self.lobe.z, self.lobe.k) = (cfg.lobe_z, cfg.lobe_k);
        }
        self.hold.to = match (cfg.hold, inside, self.focus) {
            (true, true, _) => tier.inside * (1.0 - distance.min(60.0) / 80.0).max(0.35),
            (true, false, true) => tier.inside * 0.6,
            _ => 0.0,
        };
        if inside && !self.inside && cfg.merge {
            self.merge_time = 0.6;
        }
        if self.near && !near && !inside && !still && cfg.jiggle_on {
            self.jiggle = 1.0;
            self.jiggle_arc = self.arc.x;
        }
        (self.inside, self.near) = (inside, near);
        // Resting breath does not count: a settled page redraws nothing.
        let hold_active = if self.focus {
            self.hold.x != self.hold.to || self.hold.v != 0.0
        } else {
            self.hold.x > 0.02
        };
        let active = near
            || inside
            || self.lobe.x > 0.02
            || hold_active
            || self.press.x > 0.002
            || self.press.to != 0.0
            || self.ripple > 0.0
            || self.jiggle > 0.0
            || self.merge_time > 0.0;
        let drifting =
            tier.depth != 0.0 && tier.lobes != 0.0 && cfg.drift != 0.0 && (near || inside);
        let reuse = throttle
            && !active
            && !drifting
            && self.drawn.as_ref().is_some_and(|(at, frame)| {
                let springs_settled = self.lobe.x.abs() <= 1e-4
                    && self.lobe.v.abs() <= 1e-4
                    && (self.hold.x - self.hold.to).abs() <= 1e-4
                    && self.hold.v.abs() <= 1e-4
                    && self.press.x.abs() <= 1e-4
                    && self.press.v.abs() <= 1e-4;
                (!frame.active && springs_settled && (offscreen || self.time_invariant(cfg, still)))
                    || time * 1000.0 - *at < 250.0
            });
        if reuse {
            return true;
        }
        if self.jiggle > 0.0 {
            self.jiggle = (self.jiggle - dt * cfg.jiggle_decay).max(0.0);
        }
        if self.ripple > 0.0 {
            self.ripple = (self.ripple - dt * 1.25).max(0.0);
        }
        for spring in [
            &mut self.lobe,
            &mut self.arc,
            &mut self.hold,
            &mut self.press,
            &mut self.direction.0,
            &mut self.direction.1,
        ] {
            spring.step(dt);
        }
        let length = nonzero(self.direction.0.x.hypot(self.direction.1.x));
        let direction = (self.direction.0.x / length, self.direction.1.x / length);

        let idle = if still || !cfg.rest {
            0.0
        } else {
            tier.amp * m
        };
        let (lobe, hold, press, ripple, jiggle) = (
            self.lobe.x,
            self.hold.x,
            self.press.x,
            self.ripple,
            self.jiggle,
        );
        let waves = if self.tier_name == TierName::Spinner {
            3.0
        } else {
            2.0
        };
        let sigma2 = 2.0 * tier.sigma * tier.sigma;
        let press_angle = (cy - self.h / 2.0).atan2((cx - self.w / 2.0) * (self.h / self.w));
        if tier.depth != 0.0 && tier.lobes != 0.0 {
            if self.lobes.is_none() {
                self.lobes = Some(scatter(tier, self.seed));
            }
        } else {
            self.lobes = None;
        }
        let drift = if still { 0.0 } else { time * 0.05 * cfg.drift };
        let arm = if tier.lobes != 0.0 {
            tier.spread / tier.lobes * 0.5
        } else {
            0.0
        };

        let mut frame = self
            .drawn
            .take()
            .map(|(_, frame)| frame)
            .or_else(|| self.scratch.take())
            .unwrap_or_default();
        frame.points.clear();
        frame
            .points
            .reserve(base.samples.len().saturating_sub(frame.points.capacity()));

        let need_lobe_or_hold = hold != 0.0 || lobe != 0.0;
        let need_press = press != 0.0 && cfg.press;
        let need_ripple = ripple != 0.0;
        let need_jiggle = jiggle != 0.0;
        let rest_phase1 = time * 0.38 * cfg.rest_speed + self.seed;
        let rest_phase2 = -time * 0.26 * cfg.rest_speed + self.seed * 1.3;
        let press_scale = press * tier.press * m;
        let ripple_phase = (1.0 - ripple) * PI * 4.0;
        let ripple_scale = ripple * ripple * tier.press * m * 0.6;
        let jiggle_t = 1.0 - jiggle;
        let jiggle_scale =
            tier.reach * cfg.jiggle * (-jiggle_t * 3.2).exp() * (jiggle_t * PI * 3.4).cos();
        let lobes_ref = self.lobes.as_deref();

        for q in &base.samples {
            let u = q.arc / per;
            let mut k = if idle != 0.0 {
                idle * ((u * PI * 2.0 * waves + rest_phase1).sin() * 0.6
                    + (u * PI * 2.0 * 3.0 + rest_phase2).sin() * 0.4)
            } else {
                0.0
            };
            if let Some(lobes) = lobes_ref {
                let mut bump = -0.35;
                for l in lobes {
                    let du = shortest(u - l.centre - drift * (1.0 + l.amount * 0.2), 1.0);
                    let s2 = arm * l.width;
                    bump += l.amount * (-(du * du) / (2.0 * s2 * s2)).exp();
                }
                k += tier.depth * m * bump;
            }
            let g = if need_lobe_or_hold {
                let da = shortest(q.arc - self.arc.x, per);
                let g = (-(da * da) / sigma2).exp();
                k += hold * (g * 1.2 - 0.15);
                g
            } else {
                0.0
            };
            if need_press {
                let c = (q.ny.atan2(q.nx) - press_angle).cos();
                k += press_scale * (-0.9 * c * c + 0.5 * (1.0 - c * c));
            }
            if need_ripple {
                k += (u * PI * 2.0 * 2.0 - ripple_phase).sin() * ripple_scale;
            }
            if need_jiggle {
                let dj = shortest(q.arc - self.jiggle_arc, per);
                let gj = (-(dj * dj) / sigma2).exp();
                k += gj * jiggle_scale;
            }
            frame.points.push((
                q.x + q.nx * k + lobe * g * direction.0,
                q.y + q.ny * k + lobe * g * direction.1,
            ));
        }

        #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
        let path_start = active.then(super::browser::dom::now);
        frame.d.clear();
        write_path(&mut frame.d, &frame.points, base.poly);
        frame.press = press;
        frame.active = active;
        #[cfg(all(feature = "morph-metrics", target_arch = "wasm32"))]
        if let Some(start) = path_start {
            super::metrics::record_active_path(super::browser::dom::now() - start);
        }
        self.drawn = Some((time * 1000.0, frame));
        false
    }
}

/// Room around the host for everything the body can do.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn padding(tier: &Tier, cfg: &MorphConfig, w: f64, h: f64) -> f64 {
    let m = w.min(h);
    let echo = if cfg.echo {
        cfg.echo_off + m * (cfg.echo_scale - 1.0).abs() + 2.0
    } else {
        0.0
    };
    let dots = if cfg.dots != 0.0 { 16.0 } else { 0.0 };
    (tier.reach + (tier.press + tier.depth * 1.6) * m + echo + dots).ceil() + 6.0
}

/// The signed distance along a loop of length `per`, the short way round.
fn shortest(d: f64, per: f64) -> f64 {
    d - super::geometry::js_round(d / per) * per
}

fn nonzero(length: f64) -> f64 {
    if length == 0.0 { 1.0 } else { length }
}

/// Uneven lobes from a small seeded generator, so a seed always draws the same blob.
fn scatter(tier: &Tier, seed: f64) -> Vec<Lobe> {
    let mut s = seed;
    let mut random = || {
        s = (s * 9301.0 + 49297.0) % 233280.0;
        s / 233280.0
    };
    (0..tier.lobes as usize)
        .map(|j| Lobe {
            centre: j as f64 / tier.lobes + (random() - 0.5) * tier.asym * 0.5 / tier.lobes,
            amount: 1.0 + (random() - 0.5) * tier.asym * 0.9,
            width: 1.0 + (random() - 0.5) * tier.asym * 0.6,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::settings::MorphProfile;

    /// Approach, enter, press, release and leave, compared with upstream's `stepBody`.
    #[test]
    fn a_pointer_visit_draws_what_upstream_draws() {
        let profile = MorphProfile::default();
        let mut body = Body::new(*profile.tier(TierName::Pill), TierName::Pill, 42.0);
        (body.w, body.h) = (120.0, 40.0);
        body.base = rim(120.0, 40.0, 20.0, profile.cfg.quality);
        body.bounds = Bounds {
            left: 100.0,
            top: 100.0,
            width: 120.0,
            height: 40.0,
        };
        let mut drawn = Vec::new();
        for i in 0..60 {
            let pointer = match i {
                0..10 => (90.0 - i as f64, 118.0),
                10..40 => (130.0, 110.0),
                40..50 => (230.0, 150.0),
                _ => AWAY,
            };
            body.press.to = if (20..30).contains(&i) { 1.0 } else { 0.0 };
            if i == 30 {
                body.ripple = 1.0;
            }
            let frame = body.step(pointer, 0.016, i as f64 * 0.016, &profile.cfg, false, false);
            if [5, 15, 25, 35, 45, 55].contains(&i) {
                drawn.push(frame.d);
            }
        }
        let expected: Vec<_> = include_str!("testdata/body.txt").lines().collect();
        for (i, (ours, theirs)) in drawn.iter().zip(&expected).enumerate() {
            assert_eq!(ours, theirs, "sample {i}");
        }
        assert_eq!(drawn.len(), expected.len());
    }

    #[test]
    fn a_still_body_ignores_the_pointer() {
        let profile = MorphProfile::default();
        let mut body = Body::new(*profile.tier(TierName::Pill), TierName::Pill, 0.0);
        (body.w, body.h) = (120.0, 40.0);
        body.base = rim(120.0, 40.0, 20.0, 2.5);
        body.bounds = Bounds {
            left: 0.0,
            top: 0.0,
            width: 120.0,
            height: 40.0,
        };
        let frame = body.step((60.0, 20.0), 0.016, 0.0, &profile.cfg, true, false);
        assert!(!frame.active);
        assert_eq!(frame.d, include_str!("testdata/rim-120x40.txt").trim_end());
    }

    #[test]
    fn a_focused_body_settles_without_staying_active() {
        let profile = MorphProfile::default();
        let mut body = Body::new(*profile.tier(TierName::Pill), TierName::Pill, 0.0);
        (body.w, body.h) = (120.0, 40.0);
        body.base = rim(120.0, 40.0, 20.0, profile.cfg.quality);
        body.bounds = Bounds {
            left: 0.0,
            top: 0.0,
            width: 120.0,
            height: 40.0,
        };
        let rest_d = body.step(AWAY, 0.016, 0.0, &profile.cfg, false, false).d;

        body.focus = true;
        let first = body.step(AWAY, 0.016, 0.016, &profile.cfg, false, false);
        assert!(first.active);

        let expected_hold = body.tier.inside * 0.6;
        let mut settled = first;
        for i in 2..=150 {
            settled = body.step(AWAY, 0.016, i as f64 * 0.016, &profile.cfg, false, false);
            if !settled.active {
                break;
            }
        }
        assert!(!settled.active, "focused body never settled");
        assert!(expected_hold > 0.02);
        assert!((body.hold.x - expected_hold).abs() < 1e-9);
        assert_ne!(settled.d, rest_d);

        body.focus = false;
        let blurred = body.step(AWAY, 0.016, 3.0, &profile.cfg, false, false);
        assert!(blurred.active);

        let mut returned = blurred;
        for i in 1..=150 {
            returned = body.step(
                AWAY,
                0.016,
                3.0 + i as f64 * 0.016,
                &profile.cfg,
                false,
                false,
            );
            if !returned.active {
                break;
            }
        }
        assert!(!returned.active, "blurred body never settled");
        assert!(body.hold.x <= 0.02);
    }

    fn test_body(profile: &MorphProfile) -> Body {
        let mut body = Body::new(*profile.tier(TierName::Pill), TierName::Pill, 0.0);
        (body.w, body.h) = (120.0, 40.0);
        body.base = rim(120.0, 40.0, 20.0, profile.cfg.quality);
        body.bounds = Bounds {
            left: 100.0,
            top: 100.0,
            width: 120.0,
            height: 40.0,
        };
        body
    }

    #[test]
    fn resting_time_invariant_body_reuses_frame_past_250ms() {
        let profile = MorphProfile::default();
        assert!(!profile.cfg.rest);
        let mut body = test_body(&profile);
        let reused = body.step_in_place(AWAY, 0.016, 0.0, &profile.cfg, false, false, false);
        assert!(!reused);
        assert!(!body.last_frame().is_some_and(|frame| frame.active));

        for t in [0.5, 5.0] {
            let reused = body.step_in_place(AWAY, 0.016, t, &profile.cfg, false, true, false);
            assert!(reused, "expected cached reuse at t={t}");
            assert!(!body.last_frame().is_some_and(|frame| frame.active));
        }

        let reused =
            body.step_in_place((90.0, 120.0), 0.016, 5.1, &profile.cfg, false, true, false);
        assert!(!reused);
        assert!(body.last_frame().is_some_and(|frame| frame.active));

        let mut body = test_body(&profile);
        let _ = body.step_in_place(AWAY, 0.016, 0.0, &profile.cfg, false, false, false);
        body.focus = true;
        let reused = body.step_in_place(AWAY, 0.016, 5.0, &profile.cfg, false, true, false);
        assert!(!reused);
        assert!(body.last_frame().is_some_and(|frame| frame.active));

        let mut body = test_body(&profile);
        let _ = body.step_in_place(AWAY, 0.016, 0.0, &profile.cfg, false, false, false);
        body.press.to = 1.0;
        let reused = body.step_in_place(AWAY, 0.016, 5.0, &profile.cfg, false, true, false);
        assert!(!reused);
        assert!(body.last_frame().is_some_and(|frame| frame.active));
    }

    #[test]
    fn scroll_rechecks_pointer_against_moved_bounds() {
        let profile = MorphProfile::default();
        let cfg = &profile.cfg;
        let mut body = test_body(&profile);
        let pointer = (90.0, 320.0);
        assert!(!body.can_throttle_scroll(cfg, false));
        body.step_in_place(pointer, 0.016, 0.0, cfg, false, false, false);
        assert!(body.can_throttle_scroll(cfg, false));
        assert!(body.step_in_place(pointer, 0.016, 0.01, cfg, false, true, false));

        body.bounds.top = 300.0;
        assert!(!body.step_in_place(pointer, 0.0, 0.02, cfg, false, true, false));
        assert!(body.last_frame().is_some_and(|frame| frame.active));
        assert!(!body.can_throttle_scroll(cfg, false));
    }

    #[test]
    fn scroll_excludes_recent_drift_breath_and_residual_motion() {
        let mut profile = MorphProfile::default();
        let mut body = test_body(&profile);
        body.step_in_place(AWAY, 0.016, 0.0, &profile.cfg, false, false, true);
        body.press.v = 0.00001;
        assert!(!body.can_throttle_scroll(&profile.cfg, false));
        body.press.v = 0.0;
        body.focus = true;
        assert!(!body.can_throttle_scroll(&profile.cfg, false));
        body.focus = false;

        profile.cfg.rest = true;
        body.tier.amp = 0.008;
        assert!(!body.can_throttle_scroll(&profile.cfg, false));
        profile.cfg.rest = false;
        profile.cfg.drift = 1.0;
        body.tier.depth = 0.1;
        body.tier.lobes = 3.0;
        assert!(!body.can_throttle_scroll(&profile.cfg, false));
        assert!(body.can_throttle_scroll(&profile.cfg, true));
    }

    #[test]
    fn breathing_visible_body_still_recomputes_after_250ms() {
        let mut profile = MorphProfile::default();
        profile.cfg.rest = true;
        profile.tier_mut(TierName::Pill).amp = 0.008;
        let mut body = test_body(&profile);

        assert!(!body.step_in_place(AWAY, 0.016, 0.0, &profile.cfg, false, false, false));
        assert!(body.step_in_place(AWAY, 0.016, 0.1, &profile.cfg, false, true, false));
        assert!(!body.step_in_place(AWAY, 0.016, 0.3, &profile.cfg, false, true, false));
    }

    #[test]
    fn breathing_offscreen_body_reuses_past_250ms() {
        let mut profile = MorphProfile::default();
        profile.cfg.rest = true;
        profile.tier_mut(TierName::Pill).amp = 0.008;
        let mut body = test_body(&profile);

        assert!(!body.step_in_place(AWAY, 0.016, 0.0, &profile.cfg, false, false, true));
        assert!(body.step_in_place(AWAY, 0.016, 0.3, &profile.cfg, false, true, true));
    }
}
