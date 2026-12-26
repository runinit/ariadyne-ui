//! Pure mark geometry, elapsed duration formatting, and travel planning helpers shared by
//! `activity-feed` and `milestone-path`, ported from `upstream/registry/cojeev/lib/milestone-travel.tsx`.

use std::f64::consts::PI;
use std::fmt::Write;
use std::sync::LazyLock;

use crate::motion::geometry::{path as outline, push_fixed};

const R: f64 = 17.0;
const SAMPLES: usize = 64;

/// Travel character controlling the working body, done mark, and material decoration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum MilestoneTravel {
    /// Pebble working body and four-pointed star done mark.
    #[default]
    Seed,
    /// Hanging drop working body and settled teardrop done mark.
    Droplet,
    /// Pinched dividing cell working body and rounded cell done mark.
    Division,
}

/// Named mark outlines sampled at 64 even polar angles from the top (`-π/2`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub(crate) enum MarkShape {
    Pebble,
    Done,
    Star,
    Needs,
    Drop,
    Hang,
    Split,
}

/// Logical state of a milestone item for timing and travel planning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum MilestoneStateKind {
    Complete,
    Current,
    Upcoming,
    Needs,
}

impl MilestoneStateKind {
    fn is_active(self) -> bool {
        matches!(self, Self::Current | Self::Needs)
    }
}

/// Inner material line drawn inside a milestone mark (`membrane` or `depth`).
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct MarkDeco {
    pub kind: &'static str,
    pub d: String,
}

/// Duration record carried by a milestone item.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum MarkTiming {
    Running {
        started_at: f64,
        elapsed_ms: Option<f64>,
    },
    Frozen {
        elapsed_ms: f64,
    },
}

/// State-change transition plan emitted by [`plan_travel`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum TravelPlan {
    None,
    Anchor,
    Handoff { from: usize, to: usize },
    Finish { at: usize },
    Recoil { at: usize },
    Retry { at: usize },
}

/// Working and completed mark shapes for a travel character.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct MarkLook {
    pub work: MarkShape,
    pub done: MarkShape,
}

#[allow(dead_code)]
pub(crate) const CHECK_PATH: &str = "M-6.4 .2L-2 4.6L6.6-4.6";
#[allow(dead_code)]
pub(crate) const BANG_PATH: &str = "M0-6.6V1";

struct MarkShapes {
    pebble: [(f64, f64); SAMPLES],
    done: [(f64, f64); SAMPLES],
    star: [(f64, f64); SAMPLES],
    needs: [(f64, f64); SAMPLES],
    drop: [(f64, f64); SAMPLES],
    hang: [(f64, f64); SAMPLES],
    split: [(f64, f64); SAMPLES],
}

struct MarkPaths {
    pebble: String,
    done: String,
    star: String,
    needs: String,
    drop: String,
    hang: String,
    split: String,
}

fn polar(radius_fn: impl Fn(f64) -> f64) -> [(f64, f64); SAMPLES] {
    std::array::from_fn(|i| {
        let t = -PI / 2.0 + (i as f64 / SAMPLES as f64) * PI * 2.0;
        let r = radius_fn(t);
        (r * t.cos(), r * t.sin())
    })
}

fn cast(ring: &[(f64, f64)]) -> [(f64, f64); SAMPLES] {
    polar(|t| {
        let ux = t.cos();
        let uy = t.sin();
        let mut r = 0.0_f64;
        for i in 0..ring.len() {
            let (ax, ay) = ring[i];
            let (bx, by) = ring[(i + 1) % ring.len()];
            let ex = bx - ax;
            let ey = by - ay;
            let det = ex * uy - ux * ey;
            if det.abs() < 1e-9 {
                continue;
            }
            let d = (ex * ay - ax * ey) / det;
            let s = (ux * ay - uy * ax) / det;
            if d > 0.0 && (-1e-9..=1.0 + 1e-9).contains(&s) {
                r = r.max(d);
            }
        }
        r
    })
}

fn merge(balls: &[(f64, f64, f64)]) -> [(f64, f64); SAMPLES] {
    polar(|t| {
        let ux = t.cos();
        let uy = t.sin();
        let mut r = 30.0_f64;
        while r > 0.0 {
            let mut f = 0.0;
            for &(x, y, s) in balls {
                let dx = r * ux - x;
                let dy = r * uy - y;
                f += (s * s) / (dx * dx + dy * dy);
            }
            if f >= 1.0 {
                return r;
            }
            r -= 0.02;
        }
        R
    })
}

static SHAPES: LazyLock<MarkShapes> = LazyLock::new(|| {
    let drop_ring: Vec<(f64, f64)> = (0..480)
        .map(|i| {
            let s = (i as f64 / 480.0) * PI * 2.0;
            (19.5 * s.sin() * (s / 2.0).sin(), -17.6 * s.cos())
        })
        .collect();
    MarkShapes {
        pebble: polar(|t| R + (3.0 * t + 0.6).cos() + 0.6 * (5.0 * t).sin()),
        done: polar(|t| R + 0.6 + 0.7 * (2.0 * t + 1.1).cos() + 0.45 * (3.0 * t + 0.3).sin()),
        star: polar(|t| ((21.0 + 23.0 * (2.0 * t).cos().abs().powf(1.9)) * R) / 41.0),
        needs: polar(|t| R - 0.6 + 3.2 * (3.0 * t + 1.5 * PI).cos()),
        drop: cast(&drop_ring),
        hang: merge(&[(0.0, 4.5, 11.8), (0.0, -9.0, 4.2), (0.0, -15.5, 1.8)]),
        split: merge(&[(0.0, -8.5, 9.2), (0.0, 8.5, 9.2)]),
    }
});

static PATHS: LazyLock<MarkPaths> = LazyLock::new(|| MarkPaths {
    pebble: outline(&SHAPES.pebble, true),
    done: outline(&SHAPES.done, true),
    star: outline(&SHAPES.star, true),
    needs: outline(&SHAPES.needs, true),
    drop: outline(&SHAPES.drop, true),
    hang: outline(&SHAPES.hang, true),
    split: outline(&SHAPES.split, true),
});

/// Returns the 64-sample polar contour points (in viewBox `-18..18`) for `shape`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn mark_points(shape: MarkShape) -> &'static [(f64, f64); SAMPLES] {
    match shape {
        MarkShape::Pebble => &SHAPES.pebble,
        MarkShape::Done => &SHAPES.done,
        MarkShape::Star => &SHAPES.star,
        MarkShape::Needs => &SHAPES.needs,
        MarkShape::Drop => &SHAPES.drop,
        MarkShape::Hang => &SHAPES.hang,
        MarkShape::Split => &SHAPES.split,
    }
}

/// Returns the static SVG path string matching upstream `MARK_PATHS[shape]`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn mark_path(shape: MarkShape) -> &'static str {
    match shape {
        MarkShape::Pebble => &PATHS.pebble,
        MarkShape::Done => &PATHS.done,
        MarkShape::Star => &PATHS.star,
        MarkShape::Needs => &PATHS.needs,
        MarkShape::Drop => &PATHS.drop,
        MarkShape::Hang => &PATHS.hang,
        MarkShape::Split => &PATHS.split,
    }
}

/// Returns each travel character's working body and completed mark.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn mark_looks(travel: MilestoneTravel) -> MarkLook {
    match travel {
        MilestoneTravel::Seed => MarkLook {
            work: MarkShape::Pebble,
            done: MarkShape::Star,
        },
        MilestoneTravel::Droplet => MarkLook {
            work: MarkShape::Hang,
            done: MarkShape::Drop,
        },
        MilestoneTravel::Division => MarkLook {
            work: MarkShape::Split,
            done: MarkShape::Done,
        },
    }
}

/// Vertical offset of the check or nucleus glyph inside `shape`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn mark_glyph_y(shape: MarkShape) -> f64 {
    match shape {
        MarkShape::Drop => 4.0,
        MarkShape::Hang => 5.0,
        MarkShape::Pebble
        | MarkShape::Done
        | MarkShape::Star
        | MarkShape::Needs
        | MarkShape::Split => 0.0,
    }
}

/// Computes the inner material line for a character outline (`None` for `Seed`).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn mark_deco(travel: MilestoneTravel, pts: &[(f64, f64)], cy: f64) -> Option<MarkDeco> {
    match travel {
        MilestoneTravel::Division => {
            let scaled: Vec<(f64, f64)> = pts.iter().map(|&(x, y)| (x * 0.74, y * 0.74)).collect();
            Some(MarkDeco {
                kind: "membrane",
                d: outline(&scaled, true),
            })
        }
        MilestoneTravel::Droplet => {
            let mut d = String::from("M");
            for (i, &(x, y)) in pts.get(18..29)?.iter().enumerate() {
                if i > 0 {
                    d.push('L');
                }
                push_fixed(&mut d, x * 0.78, 2);
                d.push(' ');
                push_fixed(&mut d, cy + (y - cy) * 0.78, 2);
            }
            Some(MarkDeco { kind: "depth", d })
        }
        MilestoneTravel::Seed => None,
    }
}

fn valid_ms(n: f64) -> bool {
    n.is_finite() && n >= 0.0
}

/// Milliseconds to display:
/// - `Ok(None)` when the timing does not fit `state` or is invalid (never guesses).
/// - `Err(())` before a running clock's first client sample (`now` is `None`).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn elapsed_of(
    timing: MarkTiming,
    state: MilestoneStateKind,
    now: Option<f64>,
) -> Result<Option<f64>, ()> {
    if state == MilestoneStateKind::Upcoming {
        return Ok(None);
    }
    match (state, timing) {
        (
            MilestoneStateKind::Current,
            MarkTiming::Running {
                started_at,
                elapsed_ms,
            },
        ) => {
            if !valid_ms(started_at) || elapsed_ms.is_some_and(|ms| !valid_ms(ms)) {
                return Ok(None);
            }
            let Some(now) = now else {
                return Err(());
            };
            Ok(Some(
                elapsed_ms.unwrap_or(0.0) + (now - started_at).max(0.0),
            ))
        }
        (
            MilestoneStateKind::Complete | MilestoneStateKind::Needs,
            MarkTiming::Frozen { elapsed_ms },
        ) => Ok(valid_ms(elapsed_ms).then_some(elapsed_ms)),
        _ => Ok(None),
    }
}

/// Splits whole seconds into `m:ss` (2 parts) or `h:mm:ss` (3 parts).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn elapsed_parts(ms: f64) -> Vec<String> {
    let s = (ms / 1000.0).floor() as u64;
    let h = s / 3600;
    let m = (s % 3600) / 60;
    let sec = s % 60;
    let mut m_pad = String::with_capacity(2);
    let mut s_pad = String::with_capacity(2);
    let _ = write!(&mut m_pad, "{m:02}");
    let _ = write!(&mut s_pad, "{sec:02}");
    if h > 0 {
        vec![h.to_string(), m_pad, s_pad]
    } else {
        vec![m.to_string(), s_pad]
    }
}

/// Decides whether a milestone list update represents a handoff, finish, recoil, retry, or re-anchor.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn plan_travel(
    prev_ids: &[&str],
    ids: &[&str],
    states: &[MilestoneStateKind],
    at: isize,
    needs: bool,
) -> TravelPlan {
    if prev_ids.len() != ids.len() || ids.iter().zip(prev_ids).any(|(a, b)| a != b) {
        return TravelPlan::Anchor;
    }
    let next = states.iter().position(|s| s.is_active());
    if at < 0 || at as usize >= states.len() {
        return if next.is_none() {
            TravelPlan::None
        } else {
            TravelPlan::Anchor
        };
    }
    let at_idx = at as usize;
    match states[at_idx] {
        MilestoneStateKind::Complete => {
            let Some(next_idx) = next else {
                return if states.iter().all(|&s| s == MilestoneStateKind::Complete) {
                    TravelPlan::Finish { at: at_idx }
                } else {
                    TravelPlan::Anchor
                };
            };
            if next_idx > at_idx
                && states[at_idx..next_idx]
                    .iter()
                    .all(|&s| s == MilestoneStateKind::Complete)
            {
                TravelPlan::Handoff {
                    from: at_idx,
                    to: next_idx,
                }
            } else {
                TravelPlan::Anchor
            }
        }
        MilestoneStateKind::Needs if next == Some(at_idx) => {
            if needs {
                TravelPlan::None
            } else {
                TravelPlan::Recoil { at: at_idx }
            }
        }
        MilestoneStateKind::Current if next == Some(at_idx) => {
            if needs {
                TravelPlan::Retry { at: at_idx }
            } else {
                TravelPlan::None
            }
        }
        _ => TravelPlan::Anchor,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn durations_count_active_time_freeze_when_done_or_waiting_and_never_guess() {
        let running = MarkTiming::Running {
            started_at: 1_000.0,
            elapsed_ms: Some(5_000.0),
        };
        assert_eq!(
            elapsed_of(running, MilestoneStateKind::Current, Some(61_000.0)),
            Ok(Some(65_000.0))
        );
        assert_eq!(
            elapsed_of(running, MilestoneStateKind::Current, None),
            Err(())
        );
        assert_eq!(
            elapsed_of(running, MilestoneStateKind::Current, Some(0.0)),
            Ok(Some(5_000.0))
        );
        assert_eq!(
            elapsed_of(
                MarkTiming::Frozen {
                    elapsed_ms: 42_000.0
                },
                MilestoneStateKind::Needs,
                Some(99_000.0)
            ),
            Ok(Some(42_000.0))
        );
        assert_eq!(
            elapsed_of(
                MarkTiming::Frozen {
                    elapsed_ms: 42_000.0
                },
                MilestoneStateKind::Complete,
                None
            ),
            Ok(Some(42_000.0))
        );
        assert_eq!(
            elapsed_of(running, MilestoneStateKind::Complete, Some(9.0)),
            Ok(None)
        );
        assert_eq!(
            elapsed_of(
                MarkTiming::Frozen { elapsed_ms: 1.0 },
                MilestoneStateKind::Current,
                Some(9.0)
            ),
            Ok(None)
        );
        assert_eq!(
            elapsed_of(
                MarkTiming::Frozen { elapsed_ms: 1.0 },
                MilestoneStateKind::Upcoming,
                Some(9.0)
            ),
            Ok(None)
        );
        assert_eq!(
            elapsed_of(
                MarkTiming::Frozen { elapsed_ms: -1.0 },
                MilestoneStateKind::Complete,
                Some(9.0)
            ),
            Ok(None)
        );
        assert_eq!(
            elapsed_of(
                MarkTiming::Running {
                    started_at: f64::NAN,
                    elapsed_ms: None
                },
                MilestoneStateKind::Current,
                Some(9.0)
            ),
            Ok(None)
        );
        assert_eq!(elapsed_parts(65_400.0), vec!["1", "05"]);
        assert_eq!(elapsed_parts(3_725_000.0), vec!["1", "02", "05"]);
        assert_eq!(elapsed_parts(0.0), vec!["0", "00"]);
    }

    #[test]
    fn only_stable_id_handoff_travels_and_everything_else_reanchors() {
        let ids = ["a", "b", "c"];
        use MilestoneStateKind::*;
        assert_eq!(
            plan_travel(&ids, &ids, &[Complete, Current, Upcoming], 0, false),
            TravelPlan::Handoff { from: 0, to: 1 }
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Complete, Complete, Current], 0, false),
            TravelPlan::Handoff { from: 0, to: 2 }
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Complete, Complete, Complete], 2, false),
            TravelPlan::Finish { at: 2 }
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Complete, Needs, Upcoming], 1, false),
            TravelPlan::Recoil { at: 1 }
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Complete, Current, Upcoming], 1, true),
            TravelPlan::Retry { at: 1 }
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Complete, Current, Upcoming], 1, false),
            TravelPlan::None
        );
        assert_eq!(
            plan_travel(
                &ids,
                &["b", "a", "c"],
                &[Complete, Current, Upcoming],
                0,
                false
            ),
            TravelPlan::Anchor
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Current, Upcoming, Upcoming], 1, false),
            TravelPlan::Anchor
        );
        assert_eq!(
            plan_travel(&ids, &ids, &[Upcoming, Upcoming, Upcoming], -1, false),
            TravelPlan::None
        );
    }

    #[test]
    fn travel_characters_have_distinct_work_and_done_shapes() {
        let travels = [
            MilestoneTravel::Seed,
            MilestoneTravel::Droplet,
            MilestoneTravel::Division,
        ];
        let works: HashSet<&str> = travels
            .iter()
            .map(|&t| mark_path(mark_looks(t).work))
            .collect();
        let dones: HashSet<&str> = travels
            .iter()
            .map(|&t| mark_path(mark_looks(t).done))
            .collect();
        assert_eq!(works.len(), 3);
        assert_eq!(dones.len(), 3);
        assert!(mark_deco(MilestoneTravel::Seed, mark_points(MarkShape::Star), 0.0).is_none());
        assert_eq!(
            mark_deco(
                MilestoneTravel::Droplet,
                mark_points(MarkShape::Drop),
                mark_glyph_y(MarkShape::Drop)
            )
            .map(|d| d.kind),
            Some("depth")
        );
        assert_eq!(
            mark_deco(
                MilestoneTravel::Division,
                mark_points(MarkShape::Done),
                mark_glyph_y(MarkShape::Done)
            )
            .map(|d| d.kind),
            Some("membrane")
        );
    }
}
