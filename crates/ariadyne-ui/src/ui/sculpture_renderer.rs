//! Column-major transforms shared by the still preview and the material renderer.

use super::SculptureView;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod gpu;
#[cfg(target_arch = "wasm32")]
mod shaders;
#[cfg(target_arch = "wasm32")]
pub(super) use browser::use_stage;

pub(super) fn angles(view: SculptureView, elapsed: f64, tilt: [f64; 2]) -> [f64; 2] {
    [
        -0.16 + view.pitch.to_radians() + (elapsed * 0.37).sin() * 0.05 + tilt[0],
        0.35 + view.turn.to_radians() + (elapsed * 0.43).sin() * 0.16 + tilt[1],
    ]
}

#[cfg(any(test, target_arch = "wasm32"))]
fn projection(aspect: f64) -> [f32; 16] {
    let h = 1.3_f64.max(1.3 / aspect);
    let (near, far) = (0.1, 30.);
    let depth = far - near;
    let mut m = [0.; 16];
    m[0] = (1. / (h * aspect)) as f32;
    m[5] = (1. / h) as f32;
    m[10] = -2. / depth;
    m[14] = (2. * 6. - far - near) / depth;
    m[15] = 1.;
    m
}

#[cfg(any(test, target_arch = "wasm32"))]
fn model([x, y]: [f64; 2], scale: f64) -> [f32; 16] {
    let (sx, cx) = x.sin_cos();
    let (sy, cy) = y.sin_cos();
    let mut m = [0.; 16];
    for (i, col) in [
        [cy, sx * sy, -cx * sy],
        [0., cx, sx],
        [sy, -sx * cy, cx * cy],
    ]
    .into_iter()
    .enumerate()
    {
        m[i * 4..i * 4 + 3].copy_from_slice(&col.map(|v| (v * scale) as f32));
    }
    m[15] = 1.;
    m
}

// For a uniform scale and rotation the inverse is the transpose divided by scale².
// The orthographic pointer ray meets the world z=0 plane before this transform.
#[cfg(any(test, target_arch = "wasm32"))]
fn local_pointer(m: [f32; 16], p: [f32; 16], x: f64, y: f64) -> [f64; 3] {
    let x = (2. * x - 1.) / f64::from(p[0]);
    let y = (2. * y - 1.) / f64::from(p[5]);
    let scale_sq = m[..3].iter().map(|v| v * v).sum::<f32>();
    std::array::from_fn(|i| {
        (x * f64::from(m[i * 4]) + y * f64::from(m[i * 4 + 1])) / f64::from(scale_sq)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_round_trips_through_a_rotated_zoomed_surface() {
        for aspect in [0.5, 1., 2.] {
            let p = projection(aspect);
            let m = model([0.41, -0.9], 0.7);
            let point = local_pointer(m, p, 0.8, 0.4);
            for (row, expected) in [0.6, -0.2, 0.].into_iter().enumerate() {
                let world = (0..3)
                    .map(|i| point[i] * f64::from(m[4 * i + row]))
                    .sum::<f64>();
                assert!((world * f64::from(p[5 * row]) - expected).abs() < 1e-6);
            }
        }
    }
}
