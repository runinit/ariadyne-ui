//! Named silhouettes, as outlines for morphing hosts and as SVG paths.

use super::geometry::{Rim, Sample, js_round, push_fixed};
use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};

/// How a silhouette is defined, in a 100 by 100 box.
#[derive(Clone, Copy)]
#[doc(hidden)]
#[allow(missing_docs)]
pub enum Shape {
    /// 96 cubic segments through this curve, so any two can be interpolated.
    Signature(fn(f64) -> (f64, f64)),
    /// A point for each angle.
    Curve(fn(f64) -> (f64, f64)),
    /// SVG path data.
    Path(&'static str),
    /// A star with this many points, outer and inner radius.
    Star(usize, f64, f64),
}

fn round(r: f64, t: f64) -> (f64, f64) {
    (50.0 + r * t.cos(), 50.0 + r * t.sin())
}
fn oval(r: f64, t: f64, sx: f64, sy: f64) -> (f64, f64) {
    (50.0 + r * t.cos() * sx, 50.0 + r * t.sin() * sy)
}
fn sign(v: f64) -> f64 {
    if v == 0.0 { 0.0 } else { v.signum() }
}

/// Names and definitions, signature shapes first.
#[doc(hidden)]
#[allow(missing_docs)]
pub const SHAPES: &[(&str, Shape)] = &[
    (
        "daisy-12",
        Shape::Signature(|t| round(35.0 + 10.0 * (12.0 * t).cos(), t)),
    ),
    (
        "petal-7",
        Shape::Signature(|t| round(32.0 + 14.0 * (7.0 * t).cos(), t)),
    ),
    (
        "aster-9",
        Shape::Signature(|t| round(29.0 + 16.0 * ((1.0 + (9.0 * t).cos()) / 2.0).powf(1.6), t)),
    ),
    (
        "sunburst-24",
        Shape::Signature(|t| round(39.0 + 7.0 * (24.0 * t).cos(), t)),
    ),
    (
        "clover-soft",
        Shape::Signature(|t| round(35.0 + 10.0 * (4.0 * t).cos(), t)),
    ),
    (
        "cloud-3",
        Shape::Signature(|t| oval(37.0 + 7.0 * (3.0 * t - 0.8).cos(), t, 1.0, 0.82)),
    ),
    (
        "pebble-soft",
        Shape::Signature(|t| {
            round(
                38.0 + 5.0 * (3.0 * t + 0.6).cos() + 2.0 * (5.0 * t).sin(),
                t,
            )
        }),
    ),
    (
        "pebble-tall",
        Shape::Signature(|t| {
            oval(
                38.0 + 5.0 * (3.0 * t + 0.2).cos() + 2.0 * (2.0 * t).sin(),
                t,
                0.68,
                1.0,
            )
        }),
    ),
    (
        "ribbon-soft",
        Shape::Signature(|t| {
            oval(
                29.0 + 15.0 * (2.0 * t).cos() + 2.0 * (5.0 * t).sin(),
                t,
                1.0,
                0.82,
            )
        }),
    ),
    (
        "scalloped-square",
        Shape::Signature(|t| {
            round(
                36.0 / (t.cos().abs().powi(6) + t.sin().abs().powi(6)).powf(1.0 / 6.0)
                    + 2.2 * (16.0 * t).cos(),
                t,
            )
        }),
    ),
    (
        "cushion",
        Shape::Signature(|t| round(37.0 - 5.0 * (4.0 * t).cos() + 1.5 * (8.0 * t).cos(), t)),
    ),
    (
        "seed-wing",
        Shape::Signature(|t| round(34.0 + 8.0 * (3.0 * t).cos() + 4.0 * (2.0 * t).sin(), t)),
    ),
    (
        "heart",
        Shape::Path(
            "M50 90C22 68 6 52 6 33A20 20 0 0 1 50 21A20 20 0 0 1 94 33C94 52 78 68 50 90Z",
        ),
    ),
    (
        "crescent",
        Shape::Path("M60 5A45 45 0 1 0 60 95A50 50 0 0 1 60 5Z"),
    ),
    ("star-8", Shape::Star(8, 48.0, 30.0)),
    ("star-5", Shape::Star(5, 48.0, 22.0)),
    ("star-6", Shape::Star(6, 48.0, 28.0)),
    (
        "star-4",
        Shape::Path("M50 2Q58 42 98 50Q58 58 50 98Q42 58 2 50Q42 42 50 2Z"),
    ),
    (
        "blob-4",
        Shape::Path(
            "M50 4C62 4 70 14 70 24C70 30 66 34 66 34C66 34 70 30 76 30C86 30 96 38 96 50C96 62 86 70 76 70C70 70 66 66 66 66C66 66 70 70 70 76C70 86 62 96 50 96C38 96 30 86 30 76C30 70 34 66 34 66C34 66 30 70 24 70C14 70 4 62 4 50C4 38 14 30 24 30C30 30 34 34 34 34C34 34 30 30 30 24C30 14 38 4 50 4Z",
        ),
    ),
    (
        "cross",
        Shape::Path(
            "M36 4H64Q68 4 68 8V32H92Q96 32 96 36V64Q96 68 92 68H68V92Q68 96 64 96H36Q32 96 32 92V68H8Q4 68 4 64V36Q4 32 8 32H32V8Q32 4 36 4Z",
        ),
    ),
    (
        "droplet",
        Shape::Path("M50 4C50 4 12 46 12 64A38 38 0 0 0 88 64C88 46 50 4 50 4Z"),
    ),
    ("circle", Shape::Path("M50 4A46 46 0 1 1 49.99 4Z")),
    (
        "triangle",
        Shape::Path("M46 10Q50 4 54 10L94 84Q97 90 90 90H10Q3 90 6 84Z"),
    ),
    (
        "hex",
        Shape::Path("M25 6.7L75 6.7L100 50L75 93.3L25 93.3L0 50Z"),
    ),
    (
        "flower-5",
        Shape::Curve(|t| round(36.0 + 10.0 * (5.0 * t).cos(), t)),
    ),
    (
        "flower-6",
        Shape::Curve(|t| round(36.0 + 10.0 * (6.0 * t).cos(), t)),
    ),
    (
        "flower-8",
        Shape::Curve(|t| round(38.0 + 8.0 * (8.0 * t).cos(), t)),
    ),
    (
        "splat-4",
        Shape::Curve(|t| round(33.0 + 13.0 * (4.0 * t).cos() + 2.0 * (8.0 * t).cos(), t)),
    ),
    (
        "splat-5",
        Shape::Curve(|t| round(34.0 + 12.0 * (5.0 * t).cos(), t)),
    ),
    (
        "scallop",
        Shape::Curve(|t| round(44.5 + 3.0 * (16.0 * t).cos(), t)),
    ),
    (
        "pebble",
        Shape::Curve(|t| {
            round(
                42.0 + 3.0 * (3.0 * t + 0.6).cos() + 2.0 * (5.0 * t).sin(),
                t,
            )
        }),
    ),
    (
        "squircle",
        Shape::Curve(|t| {
            (
                50.0 + 46.0 * sign(t.cos()) * t.cos().abs().powf(0.5),
                50.0 + 46.0 * sign(t.sin()) * t.sin().abs().powf(0.5),
            )
        }),
    ),
    (
        "egg",
        Shape::Curve(|t| {
            (
                50.0 + 38.0 * t.cos() * (1.0 - 0.16 * t.sin()),
                50.0 + 44.0 * t.sin(),
            )
        }),
    ),
    (
        "bean",
        Shape::Curve(|t| {
            (
                50.0 + 42.0 * t.cos(),
                50.0 - (26.0 * t.sin() + 14.0 * (2.0 * t).cos() * (1.0 + t.sin()) / 2.0),
            )
        }),
    ),
    (
        "leaf",
        Shape::Curve(|t| {
            let (x, y) = (46.0 * t.cos(), 28.0 * t.sin() * t.sin().abs().powf(0.45));
            (
                50.0 + (x - y) * FRAC_1_SQRT_2,
                50.0 + (x + y) * FRAC_1_SQRT_2,
            )
        }),
    ),
];

#[doc(hidden)]
#[allow(missing_docs)]
pub fn find(name: &str) -> Option<Shape> {
    SHAPES
        .iter()
        .find(|(shape, _)| *shape == name)
        .map(|(_, shape)| *shape)
}

impl Shape {
    /// SVG path data in a 100 by 100 box.
    pub fn path(self) -> String {
        match self {
            Self::Signature(sample) | Self::Curve(sample) => contour(sample),
            Self::Path(d) => d.to_string(),
            Self::Star(n, outer, inner) => {
                let mut d = String::new();
                for i in 0..n * 2 {
                    let r = if i % 2 == 1 { inner } else { outer };
                    let t = -PI / 2.0 + i as f64 * PI / n as f64;
                    d.push(if i == 0 { 'M' } else { 'L' });
                    push_fixed(&mut d, 50.0 + r * t.cos(), 2);
                    d.push(' ');
                    push_fixed(&mut d, 50.0 + r * t.sin(), 2);
                }
                d + "Z"
            }
        }
    }

    /// The shape as 600 points, or `None` when the browser has to measure its path.
    pub fn points(self) -> Option<Vec<(f64, f64)>> {
        match self {
            Self::Curve(sample) => Some(
                (0..RAW)
                    .map(|i| sample(i as f64 / RAW as f64 * PI * 2.0))
                    .collect(),
            ),
            _ => None,
        }
    }
}

/// Points in a raw outline.
#[doc(hidden)]
#[allow(missing_docs)]
pub const RAW: usize = 600;

/// A smooth closed path of 96 cubic segments.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn contour(sample: fn(f64) -> (f64, f64)) -> String {
    const N: usize = 96;
    let points: Vec<_> = (0..N).map(|i| sample(i as f64 / N as f64 * TAU)).collect();
    let mut d = String::with_capacity(5200);
    let mut push = |letter: char, coordinates: &[(f64, f64)]| {
        for (i, (x, y)) in coordinates.iter().enumerate() {
            d.push(if i == 0 { letter } else { ' ' });
            push_short(&mut d, *x);
            d.push(' ');
            push_short(&mut d, *y);
        }
    };
    push('M', &points[..1]);
    for i in 0..N {
        let (before, a, b, after) = (
            points[(i + N - 1) % N],
            points[i],
            points[(i + 1) % N],
            points[(i + 2) % N],
        );
        push(
            'C',
            &[
                (a.0 + (b.0 - before.0) / 6.0, a.1 + (b.1 - before.1) / 6.0),
                (b.0 - (after.0 - a.0) / 6.0, b.1 - (after.1 - a.1) / 6.0),
                b,
            ],
        );
    }
    d.push('Z');
    d
}

/// Pre-parsed pair of SVG paths sharing structure, for allocation-free per-frame blending.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct BlendedPath {
    literals: Vec<String>,
    pairs: Vec<(f64, f64)>,
    capacity: usize,
}

impl BlendedPath {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn new(from: &str, to: &str) -> Self {
        let is_number = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
        let mut targets = to
            .split(|c| !is_number(c))
            .filter_map(|n| n.parse::<f64>().ok());
        let mut literals = Vec::new();
        let mut pairs = Vec::new();
        let mut rest = from;
        while !rest.is_empty() {
            let start = rest.find(is_number).unwrap_or(rest.len());
            literals.push(rest[..start].to_owned());
            rest = &rest[start..];
            let end = rest.find(|c| !is_number(c)).unwrap_or(rest.len());
            if let (Ok(a), Some(b)) = (rest[..end].parse::<f64>(), targets.next()) {
                pairs.push((a, b));
            }
            rest = &rest[end..];
        }
        Self {
            literals,
            pairs,
            capacity: from.len() * 2,
        }
    }

    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn write_into(&self, share: f64, out: &mut String) {
        use std::fmt::Write;
        out.clear();
        if out.capacity() < self.capacity {
            out.reserve(self.capacity - out.capacity());
        }
        for (i, literal) in self.literals.iter().enumerate() {
            out.push_str(literal);
            if let Some(&(a, b)) = self.pairs.get(i) {
                let _ = write!(out, "{}", js_round((a + (b - a) * share) * 1e5) / 1e5);
            }
        }
    }
}

/// A path between two that differ only in their numbers.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn blend(from: &str, to: &str, share: f64) -> String {
    let parsed = BlendedPath::new(from, to);
    let mut out = String::with_capacity(parsed.capacity);
    parsed.write_into(share, &mut out);
    out
}

/// Up to three decimals, without trailing zeros.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn push_short(out: &mut String, v: f64) {
    push_fixed(out, v, 3);
    let end = out.trim_end_matches('0').trim_end_matches('.').len();
    out.truncate(end);
}

/// Fits raw points into a `w` by `h` box, centred, and resamples them at even distances.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn fit(raw: &[(f64, f64)], w: f64, h: f64, step: f64) -> Rim {
    fit_scaled(raw, w, h, step, false)
}

/// Fits raw points stretched across the full `w` by `h` box and resamples them at even distances.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn fit_box(raw: &[(f64, f64)], w: f64, h: f64, step: f64) -> Rim {
    fit_scaled(raw, w, h, step, true)
}

fn fit_scaled(raw: &[(f64, f64)], w: f64, h: f64, step: f64, stretch: bool) -> Rim {
    let bound = |pick: fn(&(f64, f64)) -> f64, better: fn(f64, f64) -> f64| {
        raw.iter().map(pick).reduce(better).unwrap_or_default()
    };
    let (min_x, max_x) = (bound(|p| p.0, f64::min), bound(|p| p.0, f64::max));
    let (min_y, max_y) = (bound(|p| p.1, f64::min), bound(|p| p.1, f64::max));
    let dx = max_x - min_x;
    let dy = max_y - min_y;
    let (sx, sy, ox, oy) = if stretch {
        let sx = if dx > 0.0 { w / dx } else { 1.0 };
        let sy = if dy > 0.0 { h / dy } else { 1.0 };
        (sx, sy, -min_x * sx, -min_y * sy)
    } else {
        let scale = (w / dx).min(h / dy);
        (
            scale,
            scale,
            (w - dx * scale) / 2.0 - min_x * scale,
            (h - dy * scale) / 2.0 - min_y * scale,
        )
    };
    let points: Vec<_> = raw
        .iter()
        .map(|(x, y)| (x * sx + ox, y * sy + oy))
        .collect();
    let count = points.len();
    let mut along = vec![0.0];
    for i in 1..=count {
        let (a, b) = (points[i - 1], points[i % count]);
        along.push(along[i - 1] + (b.0 - a.0).hypot(b.1 - a.1));
    }
    let perimeter = along[count];
    let n = js_round(perimeter / step).clamp(48.0, 420.0) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut j = 0;
    for i in 0..n {
        let d = perimeter * i as f64 / n as f64;
        while j < count - 1 && along[j + 1] < d {
            j += 1;
        }
        let (a, b) = (points[j], points[(j + 1) % count]);
        let gap = along[j + 1] - along[j];
        let t = (d - along[j]) / if gap == 0.0 { 1.0 } else { gap };
        samples.push(Sample {
            x: a.0 + (b.0 - a.0) * t,
            y: a.1 + (b.1 - a.1) * t,
            nx: 0.0,
            ny: 0.0,
            arc: d,
        });
    }
    // Normals from the neighbours, turned outward from the centre.
    let cx = samples.iter().map(|s| s.x).sum::<f64>() / n as f64;
    let cy = samples.iter().map(|s| s.y).sum::<f64>() / n as f64;
    let mut outward = 0.0;
    for i in 0..n {
        let (a, b) = (samples[(i + n - 1) % n], samples[(i + 1) % n]);
        let (tx, ty) = (b.x - a.x, b.y - a.y);
        let length = tx.hypot(ty);
        let length = if length == 0.0 { 1.0 } else { length };
        let sample = &mut samples[i];
        (sample.nx, sample.ny) = (ty / length, -tx / length);
        outward += sample.nx * (sample.x - cx) + sample.ny * (sample.y - cy);
    }
    if outward < 0.0 {
        for sample in &mut samples {
            (sample.nx, sample.ny) = (-sample.nx, -sample.ny);
        }
    }
    Rim {
        samples,
        perimeter,
        poly: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::geometry::path;

    fn numbers(d: &str) -> Vec<f64> {
        d.split(|c: char| c.is_ascii_alphabetic() || c == ' ')
            .filter(|n| !n.is_empty())
            .map(|n| n.parse().unwrap())
            .collect()
    }

    /// Upstream's `signature-shapes.test.ts`.
    #[test]
    fn signature_shapes_and_their_blends_stay_in_the_box() {
        let paths: Vec<_> = SHAPES
            .iter()
            .filter(|(_, s)| matches!(s, Shape::Signature(_)))
            .map(|(_, s)| s.path())
            .collect();
        assert_eq!(paths.len(), 12);
        for from in &paths {
            assert_eq!(from.matches('C').count(), 96);
            assert!(from.starts_with('M') && from.ends_with('Z'));
            let a = numbers(from);
            assert_eq!(a.len(), 578);
            for to in &paths {
                for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    assert!(
                        a.iter()
                            .zip(numbers(to))
                            .all(|(a, b)| (0.0..=100.0).contains(&(a + (b - a) * progress)))
                    );
                }
            }
        }
    }

    #[test]
    fn blends_numbers_and_keeps_the_rest() {
        assert_eq!(
            blend("M0 10C-4 1Z", "M10 20C4 1.5Z", 0.25),
            "M2.5 12.5C-2 1.125Z"
        );
    }

    #[test]
    fn blended_path_reuses_scratch_buffer_and_matches_blend() {
        let from = find("daisy-12").unwrap().path();
        let to = find("clover-soft").unwrap().path();
        let blended = BlendedPath::new(&from, &to);
        let mut scratch = String::with_capacity(from.len() * 2);
        let ptr = scratch.as_ptr();
        let cap = scratch.capacity();
        for share in [0.0, 0.25, 0.5, 0.75, 1.0] {
            blended.write_into(share, &mut scratch);
            assert_eq!(scratch, blend(&from, &to, share), "share={share}");
            assert_eq!(scratch.as_ptr(), ptr, "scratch buffer reallocated");
            assert_eq!(scratch.capacity(), cap, "scratch capacity changed");
        }
    }

    #[test]
    fn paths_match_upstream() {
        let expected = include_str!("testdata/shapes.txt");
        assert_eq!(expected.lines().count(), SHAPES.len());
        for ((name, shape), line) in SHAPES.iter().zip(expected.lines()) {
            let (theirs, d) = line.split_once('\t').unwrap();
            assert_eq!((*name, shape.path().as_str()), (theirs, d));
        }
    }

    #[test]
    fn fitted_outline_matches_upstream() {
        let raw = find("pebble").and_then(Shape::points).unwrap();
        let rim = fit(&raw, 80.0, 60.0, 2.5);
        let points: Vec<_> = rim
            .samples
            .iter()
            .map(|s| (s.x + s.nx, s.y + s.ny))
            .collect();
        assert_eq!(
            path(&points, true),
            include_str!("testdata/pebble-80x60.txt").trim_end()
        );
    }

    #[test]
    fn fit_box_fills_rectangular_bounds() {
        let octagon = [
            (10.0, 0.0),
            (90.0, 0.0),
            (100.0, 20.0),
            (100.0, 80.0),
            (90.0, 100.0),
            (10.0, 100.0),
            (0.0, 80.0),
            (0.0, 20.0),
        ];
        let rim = fit_box(&octagon, 220.0, 114.0, 2.5);
        assert!(rim.poly);
        let min_x = rim.samples.iter().map(|s| s.x).reduce(f64::min).unwrap();
        let max_x = rim.samples.iter().map(|s| s.x).reduce(f64::max).unwrap();
        let min_y = rim.samples.iter().map(|s| s.y).reduce(f64::min).unwrap();
        let max_y = rim.samples.iter().map(|s| s.y).reduce(f64::max).unwrap();
        assert!(min_x < 1.0 && (max_x - 220.0).abs() < 2.0);
        assert!(min_y < 1.0 && (max_y - 114.0).abs() < 2.0);
    }
}
