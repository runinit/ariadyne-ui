//! Pure geometry and simulation helpers shared by Phase 6 effect components.
//!
//! Ported from `upstream/registry/cojeev/lib/reference-effect-geometry.ts`.

use std::f64::consts::TAU;

use crate::motion::geometry::js_round;

/// Two-dimensional point in local CSS pixels.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}

/// One particle in a damped spring swarm.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct SwarmPoint {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
}

/// Expanding radial wave anchored at `(x, y)` and spawn timestamp `time` (seconds).
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Ripple {
    pub x: f64,
    pub y: f64,
    pub time: f64,
}

/// Clamps a finite numeric count into `1..=max`, substituting `fallback` when non-finite.
pub(crate) fn bounded_count(n: f64, fallback: usize, max: usize) -> usize {
    let base = if n.is_finite() { n } else { fallback as f64 };
    let rounded = js_round(base);
    if rounded <= 1.0 {
        1
    } else if rounded >= max as f64 {
        max
    } else {
        rounded as usize
    }
}

/// Clamps a finite number into `[min, max]`, substituting `fallback` when non-finite.
pub(crate) fn bounded_number(n: f64, fallback: f64, min: f64, max: f64) -> f64 {
    let base = if n.is_finite() { n } else { fallback };
    base.max(min).min(max)
}

/// Initializes a phyllotaxis ring of `count` swarm particles (bounded to `1..=64`).
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
pub(crate) fn make_swarm(count: usize) -> Vec<SwarmPoint> {
    let len = bounded_count(count as f64, 18, 64);
    (0..len)
        .map(|i| {
            let angle = i as f64 * 2.4;
            SwarmPoint {
                x: angle.cos() * 25.0,
                y: angle.sin() * 25.0,
                vx: 0.0,
                vy: 0.0,
            }
        })
        .collect()
}

/// Advances bounded semi-implicit springs; long background-tab deltas clamp to 33ms.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
pub(crate) fn step_swarm(
    points: &mut [SwarmPoint],
    target: Point,
    milliseconds: f64,
    time: f64,
    spread: f64,
) {
    let dt = bounded_number(milliseconds / 1000.0, 0.016, 0.0, 0.033);
    let safe_spread = bounded_number(spread, 28.0, 0.0, 160.0);
    let damp = (-7.0 * dt).exp();
    for (i, p) in points.iter_mut().enumerate() {
        let angle = i as f64 * 2.39996 + time * (0.55 + (i % 3) as f64 * 0.09);
        let radius = safe_spread * (0.3 + (i % 7) as f64 / 9.0);
        let x = target.x + angle.cos() * radius;
        let y = target.y + angle.sin() * radius;
        p.vx = (p.vx + (x - p.x) * 48.0 * dt) * damp;
        p.vy = (p.vy + (y - p.y) * 48.0 * dt) * damp;
        p.x += p.vx * dt;
        p.y += p.vy * dt;
    }
}

/// Places an orbiting item on a closed ellipse inside `(width, height)`.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
pub(crate) fn orbit_point(progress: f64, width: f64, height: f64) -> Point {
    let angle = ((progress % 1.0) + 1.0) % 1.0 * TAU;
    Point {
        x: width / 2.0 + angle.cos() * (width / 2.0 - 48.0).max(0.0),
        y: height / 2.0 + angle.sin() * (height / 2.0 - 42.0).max(0.0),
    }
}

/// Computes cumulative radial ripple displacement at `(x, y)` for active waves at `time`.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
pub(crate) fn ripple_offset(x: f64, y: f64, waves: &[Ripple], time: f64) -> Point {
    let mut dx = 0.0;
    let mut dy = 0.0;
    for wave in waves {
        let age = time - wave.time;
        if !(0.0..=1.6).contains(&age) {
            continue;
        }
        let distance = (x - wave.x).hypot(y - wave.y);
        let envelope = (-((distance - age * 230.0) / 65.0).powi(2)).exp();
        let amount = (distance * 0.085 - age * 16.0).sin() * envelope * (1.0 - age / 1.6) * 12.0;
        let denom = distance.max(1.0);
        dx += (x - wave.x) / denom * amount;
        dy += (y - wave.y) / denom * amount;
    }
    Point { x: dx, y: dy }
}

/// Percent-encodes UTF-8 bytes matching JavaScript `encodeURIComponent`.
pub(crate) fn encode_uri_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric()
            || matches!(
                b,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unreserved {
            out.push(b as char);
        } else {
            out.push('%');
            out.push(HEX[(b >> 4) as usize] as char);
            out.push(HEX[(b & 0x0f) as usize] as char);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swarm_stays_finite_and_approaches_a_moved_pointer_after_a_suspended_tab() {
        let mut particles = make_swarm(18);
        let target = Point { x: 280.0, y: 160.0 };
        for i in 0..180 {
            let delta = if i == 1 { 5000.0 } else { 16.67 };
            step_swarm(&mut particles, target, delta, i as f64 * 0.016, 24.0);
        }
        assert!(particles.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
        assert!(
            particles
                .iter()
                .all(|p| (p.x - target.x).hypot(p.y - target.y) < 80.0)
        );
    }

    #[test]
    fn counts_stay_within_the_paint_budget_for_invalid_and_extreme_props() {
        assert_eq!(bounded_count(f64::INFINITY, 18, 64), 18);
        assert_eq!(bounded_count(9000.0, 18, 64), 64);
        assert_eq!(bounded_count(-10.0, 18, 64), 1);
    }

    #[test]
    fn an_orbit_closes_and_keeps_its_image_center_inside_its_bounds() {
        let start = orbit_point(0.0, 400.0, 240.0);
        let end = orbit_point(1.0, 400.0, 240.0);
        assert!((start.x - end.x).abs() < 1e-12);
        assert!((start.y - end.y).abs() < 1e-12);
        for i in 0..100 {
            let p = orbit_point(i as f64 / 100.0, 400.0, 240.0);
            assert!((40.0..=360.0).contains(&p.x));
            assert!((35.0..=205.0).contains(&p.y));
        }
    }

    #[test]
    fn a_ripple_displaces_nearby_pixels_and_settles_without_a_wave() {
        assert_eq!(
            ripple_offset(50.0, 50.0, &[], 1.0),
            Point { x: 0.0, y: 0.0 }
        );
        let offset = ripple_offset(
            75.0,
            50.0,
            &[Ripple {
                x: 50.0,
                y: 50.0,
                time: 0.0,
            }],
            0.15,
        );
        assert!(offset.x.abs() > 0.01);
        assert_eq!(offset.y, 0.0);
        assert_eq!(
            ripple_offset(
                75.0,
                50.0,
                &[Ripple {
                    x: 50.0,
                    y: 50.0,
                    time: 0.0,
                }],
                5.0,
            ),
            Point { x: 0.0, y: 0.0 }
        );
    }

    #[test]
    fn encode_uri_component_matches_js_rules() {
        assert_eq!(
            encode_uri_component("a-b_c.d!e~f*g'h(i) <x>&/"),
            "a-b_c.d!e~f*g'h(i)%20%3Cx%3E%26%2F"
        );
    }
}
