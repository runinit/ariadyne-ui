//! The organism's dimensions and position along the document.

pub(super) fn size_px(size: f64) -> f64 {
    if size.is_finite() {
        size.clamp(24.0, 300.0)
    } else {
        104.0
    }
}

/// Horizontal pixels, viewport height percentage, degrees and area-preserving scales.
pub(super) fn pose(progress: f64, travel: f64) -> [f64; 5] {
    let p = progress.clamp(0.0, 1.0);
    let quarter = p * 4.0;
    let i = (quarter as usize).min(3);
    let interpolate =
        |values: [f64; 5]| values[i] + (values[i + 1] - values[i]) * (quarter - i as f64);
    let x = interpolate([0.0, -24.0, 10.0, -36.0, 0.0]);
    let scale = interpolate([1.0, 1.12, 0.88, 1.08, 1.0]);
    [
        x,
        -travel / 2.0 + travel * p,
        -18.0 + 238.0 * p,
        scale,
        1.0 / scale,
    ]
}
