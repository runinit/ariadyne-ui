//! Pure layout and finite transition math shared by the reference gallery family.

use dioxus::prelude::*;

use crate::motion::geometry::js_round;
use std::f64::consts::PI;

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, frame};

/// Which scene-transition opacity curve [`transition_layers`] computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransitionKind {
    /// Soft crossfade tucked beneath a grain cover.
    Grain,
    /// Tighter swap tucked beneath an ordered Bayer dither cover.
    Dither,
}

/// Opacity of the first scene, second scene, and transition cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitionLayers {
    /// Opacity of the outgoing first scene.
    pub first: f64,
    /// Opacity of the incoming second scene.
    pub second: f64,
    /// Opacity of the grain or dither cover layer.
    pub cover: f64,
}

/// Position and depth scale of one item along a vertical spiral.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpiralPlacement {
    /// Horizontal offset in pixels.
    pub x: f64,
    /// Vertical offset in pixels.
    pub y: f64,
    /// Uniform visual scale factor.
    pub scale: f64,
    /// Normalized front-to-back depth in `[-1, 1]`.
    pub depth: f64,
    /// Visual opacity factor in `[0.18, 1]`.
    pub opacity: f64,
}

/// Integer coordinate inside the 16x16 ordered dither field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DitherCell {
    /// Column index in `0..16`.
    pub x: usize,
    /// Row index in `0..16`.
    pub y: usize,
}

fn js_sign(n: f64) -> f64 {
    if n > 0.0 {
        1.0
    } else if n < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Clamps `n` to `[low, high]`, substituting `low` when `n` is non-finite.
pub fn gallery_clamp(n: f64, low: f64, high: f64) -> f64 {
    let value = if n.is_finite() { n } else { low };
    value.max(low).min(high)
}

/// Wraps an arbitrary index into `0..count`, returning `-1` when `count == 0`.
pub fn gallery_index(index: f64, count: usize) -> isize {
    if count == 0 {
        return -1;
    }
    let count_f = count as f64;
    let rounded = js_round(if index.is_finite() { index } else { 0.0 });
    (((rounded % count_f) + count_f) % count_f) as isize
}

/// Shortest signed modular offset from `position` to `index` in a ring of length `count`.
pub fn gallery_offset(index: f64, position: f64, count: usize) -> f64 {
    if count == 0 {
        return 0.0;
    }
    let c = count as f64;
    let half = c / 2.0;
    ((index - position + half) % c + c) % c - half
}

/// Places an item along a vertically cycling spiral of `count` items inside `width` pixels.
pub fn spiral_placement(offset: f64, count: usize, width: f64) -> SpiralPlacement {
    let d = gallery_offset(offset, 0.0, count);
    let angle = d * PI * 0.52;
    let depth = angle.cos();
    SpiralPlacement {
        x: angle.sin() * (width * 0.28).min(125.0),
        y: d * 58.0,
        scale: 0.72 + (depth + 1.0) * 0.19,
        depth,
        opacity: (1.0 - d.abs() / (count as f64 / 2.0).max(1.0) * 0.68).max(0.18),
    }
}

/// Advances a finite transition position toward `target` without overshooting.
pub fn step_gallery_transition(current: f64, target: f64, delta: f64, duration: f64) -> f64 {
    if !duration.is_finite() || duration <= 0.0 {
        return target;
    }
    let distance = (target - current).abs().min(delta.max(0.0) / duration);
    gallery_clamp(current + js_sign(target - current) * distance, 0.0, 1.0)
}

fn ramp(p: f64, start: f64, end: f64) -> f64 {
    gallery_clamp((p - start) / (end - start), 0.0, 1.0)
}

/// Computes scene and cover layer opacities for a grain or dither transition at `progress`.
pub fn transition_layers(progress: f64, kind: TransitionKind) -> TransitionLayers {
    let p = gallery_clamp(progress, 0.0, 1.0);
    let cover = ramp(p, 0.0, 0.3).min(1.0 - ramp(p, 0.68, 1.0));
    match kind {
        TransitionKind::Grain => TransitionLayers {
            first: 1.0 - ramp(p, 0.08, 0.35),
            second: ramp(p, 0.7, 0.95),
            cover,
        },
        TransitionKind::Dither => TransitionLayers {
            first: 1.0 - ramp(p, 0.22, 0.34),
            second: ramp(p, 0.64, 0.76),
            cover,
        },
    }
}

/// Normalized vertical wave boundary for a wipe transition at `progress` and horizontal `x`.
pub fn wave_boundary(progress: f64, x: f64) -> f64 {
    let p = gallery_clamp(progress, 0.0, 1.0);
    1.15 - p * 1.3 + (x * PI * 2.0 + p * PI).sin() * 0.07 * (p * PI).sin()
}

/// Repeats a 4x4 Bayer threshold matrix across a bounded 16x16 field.
pub fn dither_cells(coverage: f64) -> Vec<DitherCell> {
    const MATRIX: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let limit = gallery_clamp(coverage, 0.0, 1.0);
    let mut cells = Vec::new();
    for y in 0..16 {
        for x in 0..16 {
            if (f64::from(MATRIX[(y % 4) * 4 + (x % 4)]) + 0.5) / 16.0 <= limit {
                cells.push(DitherCell { x, y });
            }
        }
    }
    cells
}

/// Shared controlled/uncontrolled selection state matching upstream `useGallerySelection`.
#[allow(dead_code)]
pub(crate) fn use_gallery_selection(
    count: usize,
    initial: usize,
    value: Option<usize>,
    on_change: Option<Callback<usize>>,
) -> (isize, Callback<usize>) {
    let mut local = use_signal(|| initial);
    let mut latest = use_hook(|| CopyValue::new((count, value, on_change)));
    latest.set((count, value, on_change));
    let selected = gallery_index(value.unwrap_or_else(&*local) as f64, count);
    let select = use_callback(move |index: usize| {
        let (cnt, controlled, cb) = *latest.peek();
        let current = gallery_index(controlled.unwrap_or_else(|| *local.peek()) as f64, cnt);
        let next = gallery_index(index as f64, cnt);
        if next < 0 || next == current {
            return;
        }
        if controlled.is_none() {
            local.set(next as usize);
        }
        if let Some(cb) = cb {
            cb.call(next as usize);
        }
    });
    (selected, select)
}

/// Finite gallery transition hook matching upstream `useGalleryTransition`.
///
/// Synchronously settles to `target` (`1.0` when `active`, else `0.0`) whenever motion is quiet,
/// offscreen, paused, or `duration <= 0.0`, and during SSR.
#[allow(dead_code)]
pub(crate) fn use_gallery_transition(
    active: bool,
    duration: f64,
    paused: bool,
) -> (crate::motion::Mount, f64, bool) {
    let (mount, stage) = crate::motion::use_motion_visibility();
    let target: f64 = if active { 1.0 } else { 0.0 };
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut progress = use_signal(|| target);
    #[cfg_attr(not(target_arch = "wasm32"), allow(unused_mut))]
    let mut position = use_hook(|| CopyValue::new(target));
    let bounded_duration = if duration.is_finite() {
        gallery_clamp(duration, 0.0, 3000.0)
    } else {
        0.0
    };
    let can_move = stage().enabled && stage().in_view && !paused;

    #[cfg(target_arch = "wasm32")]
    {
        let mut ticker = use_hook(|| CopyValue::new(None::<frame::Ticker>));
        use_effect(use_reactive(
            (&target, &can_move, &bounded_duration),
            move |(tgt, movable, dur)| {
                ticker.set(None);
                if !movable || dur <= 0.0 {
                    position.set(tgt);
                    progress.set(tgt);
                    return;
                }
                if (*position.peek() - tgt).abs() <= f64::EPSILON {
                    progress.set(tgt);
                    return;
                }
                let last_now = std::cell::Cell::new(dom::now());
                let handle = frame::repeat(move |_| {
                    let now = dom::now();
                    let delta = (now - last_now.get()).clamp(0.0, 64.0);
                    last_now.set(now);
                    let mut pos_h = position;
                    let mut prog_h = progress;
                    let mut tk_h = ticker;
                    let cur = pos_h.try_read().map_or(tgt, |p| *p);
                    let next = step_gallery_transition(cur, tgt, delta, dur);
                    if let Ok(mut pos) = pos_h.try_write() {
                        *pos = next;
                    }
                    if let Ok(mut prog) = prog_h.try_write() {
                        *prog = next;
                    }
                    if (next - tgt).abs() <= f64::EPSILON
                        && let Ok(mut tk) = tk_h.try_write()
                    {
                        *tk = None;
                    }
                });
                ticker.set(Some(handle));
            },
        ));
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (position, bounded_duration);
    }

    (mount, if can_move { progress() } else { target }, can_move)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_wraps_in_either_direction_and_remains_valid_after_item_removal() {
        assert_eq!(gallery_index(-1.0, 4), 3);
        assert_eq!(gallery_index(12.0, 5), 2);
        assert_eq!(gallery_index(f64::NAN, 3), 0);
        assert_eq!(gallery_index(3.0, 0), -1);
        assert_eq!(gallery_offset(0.0, 5.0, 6), 1.0);
    }

    #[test]
    fn spiral_cycles_vertically_through_depth_instead_of_tracing_a_flat_orbit() {
        let a = spiral_placement(0.0, 6, 320.0);
        let b = spiral_placement(1.0, 6, 320.0);
        assert_ne!(a.y, b.y);
        assert_ne!(a.scale, b.scale);
        assert_eq!(spiral_placement(6.0, 6, 320.0), a);
        for i in -20..20 {
            let p = spiral_placement(f64::from(i) / 3.0, 6, 320.0);
            assert!(p.x.abs() < 160.0);
            assert!(p.scale.is_finite());
        }
    }

    #[test]
    fn interrupted_transition_reverses_from_its_current_position_without_jumping() {
        let first = step_gallery_transition(0.35, 1.0, 100.0, 1000.0);
        assert!(first > 0.35 && first < 1.0);
        let reverse = step_gallery_transition(first, 0.0, 10.0, 1000.0);
        assert!(reverse < first && reverse > first - 0.1);
        assert_eq!(step_gallery_transition(0.3, 1.0, 100.0, 0.0), 1.0);
        assert_eq!(step_gallery_transition(0.3, 0.0, 100.0, f64::NAN), 0.0);
    }

    #[test]
    fn grain_and_dither_cover_a_scene_exchange_but_expose_exact_endpoints() {
        for kind in [TransitionKind::Grain, TransitionKind::Dither] {
            assert_eq!(
                transition_layers(0.0, kind),
                TransitionLayers {
                    first: 1.0,
                    second: 0.0,
                    cover: 0.0,
                }
            );
            assert_eq!(
                transition_layers(1.0, kind),
                TransitionLayers {
                    first: 0.0,
                    second: 1.0,
                    cover: 0.0,
                }
            );
            let middle = transition_layers(0.5, kind);
            assert_eq!(middle.cover, 1.0);
            assert_eq!(middle.first, 0.0);
            assert_eq!(middle.second, 0.0);
        }
    }

    #[test]
    fn wave_starts_below_content_ends_above_it_and_has_a_curved_middle() {
        assert!(wave_boundary(0.0, 0.0) > 1.0);
        assert!(wave_boundary(1.0, 0.0) < 0.0);
        assert_ne!(wave_boundary(0.5, 0.0), wave_boundary(0.5, 0.25));
    }

    #[test]
    fn ordered_dither_is_deterministic_bounded_and_fills_at_cover_peak() {
        assert_eq!(dither_cells(0.4), dither_cells(0.4));
        assert_eq!(dither_cells(0.0).len(), 0);
        assert_eq!(dither_cells(1.0).len(), 256);
        let partial = dither_cells(0.4).len();
        assert!(partial > 0 && partial < 256);
    }
}
