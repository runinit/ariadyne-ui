//! Rounded outlines, their SVG paths and the fixed-step spring that moves them.

use std::f64::consts::PI;

/// A damped spring stepped at 4ms. The morph engine owns one per degree of freedom.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Spring {
    pub x: f64,
    pub v: f64,
    pub to: f64,
    pub k: f64,
    pub z: f64,
}

/// Below this distance and speed the spring is at rest.
const SETTLE: f64 = 0.0008;

impl Spring {
    pub fn new(k: f64, z: f64) -> Self {
        Self {
            x: 0.0,
            v: 0.0,
            to: 0.0,
            k,
            z,
        }
    }

    pub fn rewind(&mut self) {
        (self.x, self.v, self.to) = (0.0, 0.0, 0.0);
    }

    pub fn step(&mut self, dt: f64) {
        let c = 2.0 * self.k.sqrt() * self.z;
        let mut t = dt.min(0.1);
        while t > 0.0 {
            let h = t.min(0.004);
            self.v += ((self.to - self.x) * self.k - self.v * c) * h;
            self.x += self.v * h;
            t -= h;
        }
        if (self.to - self.x).abs() < SETTLE && self.v.abs() < SETTLE {
            self.x = self.to;
            self.v = 0.0;
        }
    }
}

/// One sample of an outline: position, outward normal and distance along the outline.
#[derive(Clone, Copy, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Sample {
    pub x: f64,
    pub y: f64,
    pub nx: f64,
    pub ny: f64,
    pub arc: f64,
}

/// A closed outline sampled at even distances.
#[derive(Clone, Debug, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Rim {
    pub samples: Vec<Sample>,
    pub perimeter: f64,
    /// Drawn with straight segments, which keeps the tips of a true shape sharp.
    pub poly: bool,
}

/// The outline of a `w` by `h` box with corner radius `r`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn rim(w: f64, h: f64, r: f64, step: f64) -> Rim {
    let sw = (w - 2.0 * r).max(0.0);
    let sh = (h - 2.0 * r).max(0.0);
    let qa = PI * r / 2.0;
    let perimeter = 2.0 * sw + 2.0 * sh + 4.0 * qa;
    let n = js_round(perimeter / step).clamp(64.0, 320.0) as usize;
    let corner = |cx: f64, cy: f64, a: f64| (cx + r * a.cos(), cy + r * a.sin(), a.cos(), a.sin());
    let samples = (0..n)
        .map(|i| {
            let arc = (i as f64 / n as f64) * perimeter;
            // Clockwise from the top left: edge, corner, edge, corner...
            let mut d = arc;
            let (x, y, nx, ny) = 'side: {
                if d < sw {
                    break 'side (r + d, 0.0, 0.0, -1.0);
                }
                d -= sw;
                if d < qa {
                    break 'side corner(w - r, r, -PI / 2.0 + d / r);
                }
                d -= qa;
                if d < sh {
                    break 'side (w, r + d, 1.0, 0.0);
                }
                d -= sh;
                if d < qa {
                    break 'side corner(w - r, h - r, d / r);
                }
                d -= qa;
                if d < sw {
                    break 'side (w - r - d, h, 0.0, 1.0);
                }
                d -= sw;
                if d < qa {
                    break 'side corner(r, h - r, PI / 2.0 + d / r);
                }
                d -= qa;
                if d < sh {
                    break 'side (0.0, h - r - d, -1.0, 0.0);
                }
                d -= sh;
                corner(r, r, PI + d / r)
            };
            Sample { x, y, nx, ny, arc }
        })
        .collect();
    Rim {
        samples,
        perimeter,
        poly: false,
    }
}

/// Appends an SVG path through every point into `out`: smooth, or straight when `poly`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn write_path(out: &mut String, points: &[(f64, f64)], poly: bool) {
    let n = points.len();
    if n == 0 {
        return;
    }
    let reserve = n * if poly { 14 } else { 42 };
    if out.capacity() - out.len() < reserve {
        out.reserve(reserve - (out.capacity() - out.len()));
    }
    out.push('M');
    push_fixed2(out, points[0].0);
    out.push(' ');
    push_fixed2(out, points[0].1);
    if poly {
        for &(x, y) in &points[1..] {
            out.push('L');
            push_fixed2(out, x);
            out.push(' ');
            push_fixed2(out, y);
        }
    } else {
        // Catmull-Rom, written as the equivalent cubic Béziers.
        const INV6: f64 = 1.0 / 6.0;
        for i in 0..n {
            let p0 = points[if i == 0 { n - 1 } else { i - 1 }];
            let p1 = points[i];
            let p2 = points[if i + 1 < n { i + 1 } else { 0 }];
            let p3 = points[if i + 2 < n { i + 2 } else { i + 2 - n }];
            out.push('C');
            push_fixed2(out, p1.0 + (p2.0 - p0.0) * INV6);
            out.push(' ');
            push_fixed2(out, p1.1 + (p2.1 - p0.1) * INV6);
            out.push(' ');
            push_fixed2(out, p2.0 - (p3.0 - p1.0) * INV6);
            out.push(' ');
            push_fixed2(out, p2.1 - (p3.1 - p1.1) * INV6);
            out.push(' ');
            push_fixed2(out, p2.0);
            out.push(' ');
            push_fixed2(out, p2.1);
        }
    }
    out.push('Z');
}

/// An SVG path through every point: smooth, or straight when `poly`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn path(points: &[(f64, f64)], poly: bool) -> String {
    let mut d = String::with_capacity(points.len() * if poly { 14 } else { 42 });
    write_path(&mut d, points, poly);
    d
}

/// Fast 2-digit fixed formatter matching JavaScript's `toFixed(2)` and [`push_fixed`] bit-for-bit.
///
/// Uses `f64::mul_add` to determine the exact sign of `|v| * 100 - (floor(|v| * 100) + 0.5)` with
/// single rounding, avoiding `core::fmt::float` for ordinary coordinates.
#[inline]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn push_fixed2(out: &mut String, v: f64) {
    let a = v.abs();
    if !a.is_finite() || a >= 10_000_000.0 {
        push_fixed(out, v, 2);
        return;
    }
    let k = (a * 100.0).floor();
    // Since k < 10^9 < 2^52, k + 0.5 is exact in f64, so `mul_add` computes the exact sign of
    // `a * 100 - (k + 0.5)` (handling both exact ties away from zero and ULP-adjacent floats).
    let cents = k as u64 + u64::from(a.mul_add(100.0, -(k + 0.5)) >= 0.0);
    let mut buf = [0u8; 24];
    let mut pos = buf.len();
    let frac = (cents % 100) as u8;
    let mut whole = cents / 100;
    pos -= 1;
    buf[pos] = b'0' + (frac % 10);
    pos -= 1;
    buf[pos] = b'0' + (frac / 10);
    pos -= 1;
    buf[pos] = b'.';
    if whole == 0 {
        pos -= 1;
        buf[pos] = b'0';
    } else {
        while whole > 0 {
            pos -= 1;
            buf[pos] = b'0' + (whole % 10) as u8;
            whole /= 10;
        }
    }
    // Preserve minus sign for strictly negative values (e.g. `-0.001` -> `"-0.00"`),
    // while `-0.0` formats as `"0.00"` matching JS `toFixed(2)`.
    if v < 0.0 {
        pos -= 1;
        buf[pos] = b'-';
    }
    // `buf[pos..]` contains only ASCII bytes (`'-'`, `'.'`, `'0'..='9'`).
    if let Ok(text) = std::str::from_utf8(&buf[pos..]) {
        out.push_str(text);
    }
}

/// JavaScript's `Math.round`: halves go up.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn js_round(v: f64) -> f64 {
    (v + 0.5).floor()
}

/// JavaScript's `toFixed`. Rust rounds exact halves to even; JavaScript rounds them away from zero.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn push_fixed(out: &mut String, v: f64, digits: usize) {
    use std::fmt::Write;
    let p = v.abs() * 2f64.powi(digits as i32 + 1);
    let tie = p.is_finite() && p.fract() == 0.0 && p % 2.0 == 1.0;
    let v = if tie {
        let scale = 10f64.powi(digits as i32);
        let scaled = v.abs() * scale;
        scaled.ceil() / scale * v.signum()
    } else {
        v + 0.0
    };
    // Writing to a String cannot fail.
    let _ = write!(out, "{v:.digits$}");
}

/// [`push_fixed`] into a new string.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn fixed(v: f64, digits: usize) -> String {
    let mut out = String::new();
    push_fixed(&mut out, v, digits);
    out
}

/// Formats a finite coordinate like JS `Number(value.toFixed(3))` (falling back to `"0"`).
#[doc(hidden)]
#[allow(missing_docs)]
pub fn format_coord(value: f64) -> String {
    let v = if value.is_finite() { value } else { 0.0 };
    let raw = fixed(v, 3);
    let trimmed = if raw.contains('.') {
        raw.trim_end_matches('0').trim_end_matches('.')
    } else {
        raw.as_str()
    };
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The trajectory of upstream's `spring.test.ts`; the values come from running it there.
    #[test]
    fn spring_follows_the_authored_integrator() {
        for (k, z, expected) in TRAJECTORIES {
            let mut spring = Spring::new(k, z);
            let mut at = Vec::new();
            for i in 0..900 {
                spring.to = match i {
                    0..90 => 3.0,
                    90..180 => -1.2,
                    180..240 => 1.0,
                    _ => 0.0,
                };
                spring.step([0.0, 0.001, 1.0 / 144.0, 1.0 / 60.0, 0.05, 0.2][i % 6]);
                if [5, 89, 91, 95, 185, 242].contains(&i) {
                    at.push((spring.x, spring.v));
                }
            }
            assert_eq!(at, expected, "k={k} z={z}");
            assert_eq!((spring.x, spring.v), (0.0, 0.0));
        }
    }

    #[test]
    fn fixed_rounds_like_javascript() {
        for (v, expected) in [
            (0.125, "0.13"),
            (-0.125, "-0.13"),
            (10.375, "10.38"),
            (1.005, "1.00"),
            (96.475, "96.47"),
            (164.575, "164.57"),
            (221.325, "221.32"),
            (12.825, "12.82"),
            (27.075, "27.07"),
            (44.175, "44.17"),
            (-0.001, "-0.00"),
            (-0.0, "0.00"),
            (3.0, "3.00"),
        ] {
            assert_eq!(fixed(v, 2), expected, "{v}");
        }
        assert_eq!(fixed(65.5625, 3), "65.563");
    }

    #[test]
    fn path_coords_match_fixed_at_rounding_and_range_boundaries() {
        let check = |v: f64| {
            let expected = format!("M{} {}Z", fixed(v, 2), fixed(-v, 2));
            assert_eq!(path(&[(v, -v)], true), expected, "{v:?}");
        };
        for v in [
            0.0,
            f64::MIN_POSITIVE,
            0.005,
            0.125,
            0.995,
            1.005,
            9.995,
            96.475,
            99.995,
            221.325,
            999.995,
            9_999.995,
            10_000.0,
            f64::MAX,
            f64::INFINITY,
            f64::NAN,
        ] {
            for value in [v.next_down(), v, v.next_up()] {
                check(value);
                check(-value);
            }
        }
    }

    #[test]
    fn displaced_rim_matches_fixed_along_normals() {
        let rim = rim(120.0, 40.0, 20.0, 2.5);
        for offset in [-2.75, -0.001, 0.0, 0.375, 1.625] {
            let mut points = Vec::new();
            let mut expected = String::new();
            for s in &rim.samples {
                let (x, y) = (s.x + offset * s.nx, s.y + offset * s.ny);
                expected.push(if points.is_empty() { 'M' } else { 'L' });
                push_fixed(&mut expected, x, 2);
                expected.push(' ');
                push_fixed(&mut expected, y, 2);
                points.push((x, y));
            }
            expected.push('Z');
            assert_eq!(path(&points, true), expected, "offset={offset}");
        }
    }

    #[test]
    fn push_fixed2_matches_push_fixed_across_sweep() {
        let mut a = String::new();
        let mut b = String::new();
        // Sweep 20,000 fractional coordinates including exact halves and ULP neighbors.
        for i in -10_000..=10_000 {
            let base = f64::from(i) * 0.005;
            for v in [base.next_down(), base, base.next_up()] {
                a.clear();
                b.clear();
                push_fixed(&mut a, v, 2);
                push_fixed2(&mut b, v);
                assert_eq!(b, a, "mismatch for {v:?}");
            }
        }
    }

    #[test]
    fn rounded_paths_match_upstream() {
        let rim = rim(120.0, 40.0, 20.0, 2.5);
        let points: Vec<_> = rim.samples.iter().map(|s| (s.x, s.y)).collect();
        assert_eq!(rim.samples.len(), 114);
        assert_eq!(
            path(&points, false),
            include_str!("testdata/rim-120x40.txt").trim_end()
        );
    }

    include!("testdata/spring.rs");
}
