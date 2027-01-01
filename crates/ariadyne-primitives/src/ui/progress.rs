use crate::{
    attributes::merge,
    motion::{
        BROWSER,
        animation::Transition,
        browser::{
            dom::{ElementExt, Resizes, StyleExt},
            lane::LiveLane,
        },
        choreography::spring::RESPONSIVE,
        shapes::push_short,
        use_behaviour, use_choreography, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::Cell, f64::consts::PI, fmt::Write, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::SvgElement;

fn bounded(value: f64, min: f64, max: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    }
}

fn fmt_num(value: f64) -> String {
    let mut out = String::new();
    push_short(&mut out, value);
    out
}

/// Clamped completion ratio in `[0, 1]`. Non-finite values resolve to `0`.
pub(crate) fn progress_ratio(value: f64, max: f64) -> f64 {
    let denom = if max.is_finite() && max > 0.0 {
        max
    } else {
        100.0
    };
    bounded(value / denom, 0.0, 1.0)
}

/// Bounded segment count for segmented progress tracks (`3..=32`).
pub(crate) fn segment_count(value: f64) -> usize {
    bounded(value, 3.0, 32.0).round() as usize
}

/// Organic filled pill contour bounded strictly to `[0, width * ratio] × [0, height]`.
pub(crate) fn organic_band_path(width: f64, height: f64, ratio: f64, energy: f64) -> String {
    let w = if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    };
    let h = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    let end = w * bounded(ratio, 0.0, 1.0);
    if end == 0.0 || h == 0.0 {
        return "M0 0Z".to_string();
    }
    let cy = h / 2.0;
    let r = (h * 0.4).min(end / 2.0);
    let s = bounded(energy, -1.0, 1.0);
    let top = cy - r;
    let bottom = cy + r;
    let waist = (end * 0.26).min(h * 1.4);
    let bend = s * r * 0.22;
    let mut d = String::with_capacity(192);
    let _ = write!(
        d,
        "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} 0 {} 0 {}C0 {} {} {} {} {}Z",
        fmt_num(r),
        fmt_num(top),
        fmt_num(end * 0.32),
        fmt_num(top + bend),
        fmt_num(end - waist),
        fmt_num(top - bend),
        fmt_num(end - r),
        fmt_num(top),
        fmt_num(end - r * 0.35),
        fmt_num(top),
        fmt_num(end),
        fmt_num(cy - r * 0.6),
        fmt_num(end),
        fmt_num(cy),
        fmt_num(end),
        fmt_num(cy + r * 0.6),
        fmt_num(end - r * 0.35),
        fmt_num(bottom),
        fmt_num(end - r),
        fmt_num(bottom),
        fmt_num(end - waist),
        fmt_num(bottom + bend),
        fmt_num(end * 0.32),
        fmt_num(bottom - bend),
        fmt_num(r),
        fmt_num(bottom),
        fmt_num(r * 0.35),
        fmt_num(bottom),
        fmt_num(cy + r * 0.6),
        fmt_num(cy),
        fmt_num(cy - r * 0.6),
        fmt_num(r * 0.35),
        fmt_num(top),
        fmt_num(r),
        fmt_num(top),
    );
    d
}

/// Organic stroke contour for the `line` progress appearance.
pub(crate) fn organic_line_path(width: f64, height: f64, ratio: f64, energy: f64) -> String {
    let w = if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    };
    let h = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    let end = w * bounded(ratio, 0.0, 1.0);
    let y = h / 2.0;
    let b = bounded(energy, -1.0, 1.0) * h * 0.22;
    format!(
        "M0 {}C{} {} {} {} {} {}C{} {} {} {} {} {}",
        fmt_num(y),
        fmt_num(end * 0.25),
        fmt_num(y - b),
        fmt_num(end * 0.35),
        fmt_num(y + b),
        fmt_num(end * 0.5),
        fmt_num(y),
        fmt_num(end * 0.7),
        fmt_num(y - b),
        fmt_num(end * 0.85),
        fmt_num(y + b),
        fmt_num(end),
        fmt_num(y),
    )
}

/// Organic thumb contour shared with Slider.
#[cfg_attr(not(test), allow(dead_code, reason = "used by Slider in Phase 3"))]
pub(crate) fn organic_thumb_path(engagement: f64, energy: f64) -> String {
    let e = bounded(engagement, 0.0, 1.0);
    let speed = bounded(energy, -1.0, 1.0);
    let points: [(f64, f64); 8] = std::array::from_fn(|i| {
        let a = i as f64 * PI / 4.0;
        let r = 9.2 + (a * 3.0 + 0.35).sin() * (0.55 + e * 0.6) + (a * 2.0).cos() * speed * 0.6;
        (12.0 + a.cos() * r, 12.0 + a.sin() * r * (1.0 - e * 0.1))
    });
    let mut d = format!("M{} {}", fmt_num(points[0].0), fmt_num(points[0].1));
    for i in 0..8 {
        let p = points[(i + 7) % 8];
        let a = points[i];
        let b = points[(i + 1) % 8];
        let n = points[(i + 2) % 8];
        let _ = write!(
            d,
            "C{} {} {} {} {} {}",
            fmt_num(a.0 + (b.0 - p.0) / 6.0),
            fmt_num(a.1 + (b.1 - p.1) / 6.0),
            fmt_num(b.0 - (n.0 - a.0) / 6.0),
            fmt_num(b.1 - (n.1 - a.1) / 6.0),
            fmt_num(b.0),
            fmt_num(b.1),
        );
    }
    d.push('Z');
    d
}

/// Organic circular arc contour in a `100 × 100` viewBox for the `orbit` progress appearance.
pub(crate) fn organic_orbit_path(ratio: f64, energy: f64) -> String {
    let p = bounded(ratio, 0.0, 1.0);
    let e = bounded(energy, -1.0, 1.0);
    const COUNT: usize = 12;
    let points: [(f64, f64); COUNT + 1] = std::array::from_fn(|i| {
        let a = -PI / 2.0 + (i as f64 / COUNT as f64) * p * PI * 2.0;
        let r = 40.0 + (a * 3.0).sin() * e * 1.5;
        (50.0 + a.cos() * r, 50.0 + a.sin() * r)
    });
    let mut d = format!("M{} {}", fmt_num(points[0].0), fmt_num(points[0].1));
    for i in 0..COUNT {
        let a = points[i];
        let b = points[i + 1];
        let before = if i > 0 {
            points[i - 1]
        } else {
            (a.0 - (b.0 - a.0), a.1 - (b.1 - a.1))
        };
        let after = if i + 1 < COUNT {
            points[i + 2]
        } else {
            (b.0 + (b.0 - a.0), b.1 + (b.1 - a.1))
        };
        let _ = write!(
            d,
            "C{} {} {} {} {} {}",
            fmt_num(a.0 + (b.0 - before.0) / 6.0),
            fmt_num(a.1 + (b.1 - before.1) / 6.0),
            fmt_num(b.0 - (after.0 - a.0) / 6.0),
            fmt_num(b.1 - (after.1 - a.1) / 6.0),
            fmt_num(b.0),
            fmt_num(b.1),
        );
    }
    d
}

/// Surface variant of a [`Progress`] bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressVariant {
    /// Standard beige track.
    #[default]
    Default,
    /// Canvas track for sitting on beige surfaces.
    Cream,
    /// Hatched unavailable track.
    Unavail,
}

/// Height or diameter scale of a [`Progress`] bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressSize {
    /// Standard track thickness.
    #[default]
    Default,
    /// Slim track.
    Sm,
    /// Tall track.
    Lg,
}

/// Visual geometry of a [`Progress`] bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ProgressAppearance {
    /// Filled organic pill band.
    #[default]
    Organic,
    /// Single organic stroke line.
    Line,
    /// Row of discrete organic bands.
    Segmented,
    /// Circular orbit with centred percentage readout.
    Orbit,
}

impl ProgressAppearance {
    fn name(self) -> &'static str {
        match self {
            Self::Organic => "organic",
            Self::Line => "line",
            Self::Segmented => "segmented",
            Self::Orbit => "orbit",
        }
    }
}

struct PaintState {
    svg: web_sys::Element,
    appearance: ProgressAppearance,
    segments: usize,
    width: Cell<f64>,
    height: Cell<f64>,
    position: Cell<f64>,
    energy: Cell<f64>,
}

impl PaintState {
    fn paint(&self) {
        let w = self.width.get();
        let h = self.height.get();
        let p = self.position.get();
        let e = self.energy.get();
        match self.appearance {
            ProgressAppearance::Orbit => {
                if let Ok(Some(fill)) = self.svg.query_selector(".v-progress__fill") {
                    fill.attr("d", &organic_orbit_path(p, e));
                    if let Some(el) = fill.dyn_ref::<SvgElement>() {
                        el.style_to("opacity", if p <= 0.0 { "0" } else { "1" });
                    }
                }
            }
            ProgressAppearance::Organic | ProgressAppearance::Line => {
                self.svg.attr("viewBox", &format!("0 0 {w} {h}"));
                let (track_d, fill_d) = if self.appearance == ProgressAppearance::Line {
                    (
                        organic_line_path(w, h, 1.0, 0.0),
                        organic_line_path(w, h, p, e),
                    )
                } else {
                    (
                        organic_band_path(w, h, 1.0, 0.0),
                        organic_band_path(w, h, p, e),
                    )
                };
                if let Ok(Some(track)) = self.svg.query_selector(".v-progress__track") {
                    track.attr("d", &track_d);
                }
                if let Ok(Some(fill)) = self.svg.query_selector(".v-progress__fill") {
                    fill.attr("d", &fill_d);
                    if let Some(el) = fill.dyn_ref::<SvgElement>() {
                        el.style_to("opacity", if p <= 0.0 { "0" } else { "1" });
                    }
                }
            }
            ProgressAppearance::Segmented => {
                self.svg.attr("viewBox", &format!("0 0 {w} {h}"));
                let count = self.segments;
                let seg_w = (w / count as f64 - 3.0).max(0.0);
                let bg_d = organic_band_path(seg_w, h, 1.0, 0.0);
                if let Ok(groups) = self.svg.query_selector_all("g") {
                    for i in 0..groups.length() {
                        let Some(g) = groups.item(i).and_then(|n| n.dyn_into::<SvgElement>().ok())
                        else {
                            continue;
                        };
                        let x = w / count as f64 * i as f64;
                        g.style_to("transform-box", "fill-box");
                        g.style_to("transform-origin", "50% 50%");
                        g.style_to(
                            "transform",
                            &if x == 0.0 {
                                "none".to_string()
                            } else {
                                format!("translateX({x}px)")
                            },
                        );
                        let seg_ratio = (p * count as f64 - i as f64).clamp(0.0, 1.0);
                        let fill_d = organic_band_path(seg_w, h, seg_ratio, e);
                        if let Ok(Some(track)) = g.query_selector(".v-progress__track") {
                            track.attr("d", &bg_d);
                        }
                        if let Ok(Some(fill)) = g.query_selector(".v-progress__fill") {
                            fill.attr("d", &fill_d);
                        }
                    }
                }
            }
        }
    }
}

struct OrganicController {
    position: LiveLane,
    energy: LiveLane,
    previous: Cell<f64>,
    _resize: Option<Resizes>,
}

/// Measures completion toward a goal with organic track geometry.
#[component]
pub fn Progress(
    /// Current measured value. Omit or pass `None` when completion is unavailable.
    #[props(default, into)]
    value: crate::Controlled<Option<f64>>,
    /// Maximum value of the range. Defaults to `100.0`.
    #[props(default = 100.0)]
    max: f64,
    #[props(default)] variant: ProgressVariant,
    #[props(default)] size: ProgressSize,
    #[props(default)] appearance: ProgressAppearance,
    /// Number of segments when `appearance` is [`ProgressAppearance::Segmented`] (clamped to `3..=32`).
    #[props(default = 12)]
    segments: u32,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Optional custom indicator children (such as [`ProgressIndicator`]).
    children: Option<Element>,
) -> Element {
    let choreography = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let total = if max.is_finite() && max > 0.0 {
        max
    } else {
        100.0
    };
    let supplied = match value {
        crate::Controlled::Uncontrolled => None,
        crate::Controlled::Value(value) => value,
        crate::Controlled::Signal(value) => value(),
    }
    .filter(|v| v.is_finite());
    let current = supplied.map(|v| v.clamp(0.0, total));
    let unavailable = variant == ProgressVariant::Unavail || current.is_none();
    let ratio = if unavailable {
        0.0
    } else {
        progress_ratio(current.unwrap_or(0.0), total)
    };
    let count = segment_count(f64::from(segments));
    let has_custom = children.is_some();

    let mut controller = use_signal(|| None::<Rc<OrganicController>>);
    let initial_ratio = use_hook(|| ratio);

    let mount_svg = use_behaviour(move |el| {
        let svg: web_sys::Element = el.clone().into();
        let rect = svg.get_bounding_client_rect();
        let init_w = if rect.width() > 0.0 {
            rect.width()
        } else {
            100.0
        };
        let init_h = if rect.height() > 0.0 {
            rect.height()
        } else {
            20.0
        };
        let state = Rc::new(PaintState {
            svg: svg.clone(),
            appearance,
            segments: count,
            width: Cell::new(init_w),
            height: Cell::new(init_h),
            position: Cell::new(initial_ratio),
            energy: Cell::new(0.0),
        });
        let position = LiveLane::new(initial_ratio, {
            let state = state.clone();
            move |p| {
                state.position.set(p);
                state.paint();
            }
        });
        let energy = LiveLane::new(0.0, {
            let state = state.clone();
            move |e| {
                state.energy.set(e);
                state.paint();
            }
        });
        let resize = if appearance != ProgressAppearance::Orbit {
            Resizes::new({
                let state = state.clone();
                let svg = svg.clone();
                move |_| {
                    let box_rect = svg.get_bounding_client_rect();
                    state.width.set(box_rect.width());
                    state.height.set(box_rect.height());
                    state.paint();
                }
            })
            .inspect(|observer| observer.observe(&svg))
        } else {
            None
        };
        state.paint();
        let ctrl = Rc::new(OrganicController {
            position,
            energy,
            previous: Cell::new(initial_ratio),
            _resize: resize,
        });
        controller.set(Some(ctrl.clone()));
        struct Guard(Rc<OrganicController>, Signal<Option<Rc<OrganicController>>>);
        impl Drop for Guard {
            fn drop(&mut self) {
                self.0.position.stop();
                self.0.energy.stop();
                let _ = self.1.try_write().map(|mut slot| *slot = None);
            }
        }
        Some(Guard(ctrl, controller))
    });

    let quiet = !stage().enabled || !stage().in_view || unavailable || has_custom;
    let global_quiet = choreography().quiet;
    let transition = choreography().transition;

    use_effect(use_reactive(
        (&ratio, &quiet, &global_quiet, &transition),
        move |(ratio, quiet, global_quiet, transition)| {
            let Some(ctrl) = controller() else { return };
            let delta = ratio - ctrl.previous.replace(ratio);
            if quiet || global_quiet {
                ctrl.position.jump(ratio);
                ctrl.energy.jump(0.0);
                return;
            }
            ctrl.position.to(ratio, transition, || {});
            if delta != 0.0 {
                ctrl.energy.set((delta * 5.0).clamp(-1.0, 1.0));
            }
            let (stiffness, damping, mass) = RESPONSIVE;
            ctrl.energy
                .to(0.0, Transition::spring(stiffness, damping, mass), || {});
        },
    ));

    let effective_variant = if unavailable {
        ProgressVariant::Unavail
    } else {
        variant
    };
    let class = [
        "v-track",
        match effective_variant {
            ProgressVariant::Default => "",
            ProgressVariant::Cream => "-cream",
            ProgressVariant::Unavail => "-unavail",
        },
        match size {
            ProgressSize::Default => "",
            ProgressSize::Sm => "-sm",
            ProgressSize::Lg => "-lg",
        },
    ]
    .into_iter()
    .filter(|name| !name.is_empty())
    .collect::<Vec<_>>()
    .join(" ");

    let base = attributes!(div {
        class,
        "data-slot": "progress",
        "data-part": "root",
        role: "progressbar",
        "aria-valuemin": "0",
        "aria-valuemax": total.to_string(),
        "aria-valuenow": (!unavailable).then(|| current.unwrap_or(0.0).to_string()),
        "aria-valuetext": unavailable.then_some("Unavailable"),
        "data-state": if unavailable { "unavailable" } else { "determinate" },
        "data-appearance": appearance.name(),
        "data-custom": has_custom.then_some("true"),
        onmounted: watch_vis,
    });

    let initial_p = if BROWSER { initial_ratio } else { ratio };
    let opacity_style = if initial_p <= 0.0 {
        "opacity:0"
    } else {
        "opacity:1"
    };

    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(custom) = children {
                {custom}
            } else {
                i { "data-slot": "progress-indicator", "data-part": "indicator", "data-organic": "true",
                    if appearance == ProgressAppearance::Orbit {
                        svg {
                            class: "v-progress__paint",
                            view_box: "0 0 100 100",
                            "aria-hidden": "true",
                            onmounted: mount_svg,
                            path { class: "v-progress__track", d: organic_orbit_path(1.0, 0.0) }
                            path { class: "v-progress__fill", d: organic_orbit_path(initial_p, 0.0), style: opacity_style }
                        }
                    } else if appearance == ProgressAppearance::Segmented {
                        svg {
                            class: "v-progress__paint",
                            view_box: "0 0 100 20",
                            preserve_aspect_ratio: "none",
                            "aria-hidden": "true",
                            onmounted: mount_svg,
                            for i in 0..count {
                                {
                                    let seg_w = (100.0 / count as f64 - 3.0).max(0.0);
                                    let seg_ratio = (initial_p * count as f64 - i as f64).clamp(0.0, 1.0);
                                    let x = 100.0 / count as f64 * i as f64;
                                    let transform = if x == 0.0 {
                                        "transform-box:fill-box;transform-origin:50% 50%;transform:none".to_string()
                                    } else {
                                        format!("transform-box:fill-box;transform-origin:50% 50%;transform:translateX({x}px)")
                                    };
                                    rsx! {
                                        g { key: "{i}", style: "{transform}",
                                            path { class: "v-progress__track", d: organic_band_path(seg_w, 20.0, 1.0, 0.0) }
                                            path { class: "v-progress__fill", d: organic_band_path(seg_w, 20.0, seg_ratio, 0.0) }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        {
                            let (track_d, fill_d) = if appearance == ProgressAppearance::Line {
                                (
                                    organic_line_path(100.0, 20.0, 1.0, 0.0),
                                    organic_line_path(100.0, 20.0, initial_p, 0.0),
                                )
                            } else {
                                (
                                    organic_band_path(100.0, 20.0, 1.0, 0.0),
                                    organic_band_path(100.0, 20.0, initial_p, 0.0),
                                )
                            };
                            rsx! {
                                svg {
                                    class: "v-progress__paint",
                                    view_box: "0 0 100 20",
                                    preserve_aspect_ratio: "none",
                                    "aria-hidden": "true",
                                    onmounted: mount_svg,
                                    path { class: "v-progress__track", d: track_d }
                                    path { class: "v-progress__fill", d: fill_d, style: opacity_style }
                                }
                            }
                        }
                    }
                }
                if appearance == ProgressAppearance::Orbit {
                    span { class: "v-progress__value", aria_hidden: "true",
                        if unavailable {
                            "—"
                        } else {
                            "{(ratio * 100.0).round() as i64}%"
                        }
                    }
                }
            }
        }
    }
}

/// Custom indicator retaining the `--p` width and `--c` colour composition API.
#[component]
pub fn ProgressIndicator(
    #[props(extends = GlobalAttributes, extends = i)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(i {
        "data-slot": "progress-indicator",
        "data-part": "indicator",
    });
    rsx! {
        i { ..merge(vec![base, attributes]) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(path: &str) -> Vec<f64> {
        let mut out = Vec::new();
        let bytes = path.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_digit() || bytes[i] == b'-' || bytes[i] == b'.' {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                if let Ok(n) = path[start..i].parse::<f64>() {
                    out.push(n);
                }
            } else {
                i += 1;
            }
        }
        out
    }

    /// Ported from `upstream/tests/progress-geometry.test.ts`.
    #[test]
    fn progress_values_and_segment_counts_are_bounded() {
        assert_eq!(progress_ratio(50.0, 200.0), 0.25);
        assert_eq!(progress_ratio(-20.0, 100.0), 0.0);
        assert_eq!(progress_ratio(f64::INFINITY, 100.0), 0.0);
        assert_eq!(progress_ratio(400.0, 200.0), 1.0);
        assert_eq!(segment_count(100.0), 32);
        assert_eq!(segment_count(-1.0), 3);
    }

    /// Ported from `upstream/tests/progress-geometry.test.ts`.
    #[test]
    fn organic_bands_stay_bounded_including_tiny_and_invalid_boxes() {
        for w in [0.0, 3.0, 100.0, 780.0] {
            for h in [2.0, 12.0, 30.0] {
                for p in [0.0, 0.001, 0.2, 1.0] {
                    for energy in [-1.0, 0.0, 1.0] {
                        let nums = numbers(&organic_band_path(w, h, p, energy));
                        for (i, v) in nums.into_iter().enumerate() {
                            let upper = if i % 2 == 1 { h } else { w * p };
                            assert!(
                                (-0.001..=upper + 0.001).contains(&v),
                                "{w},{h},{p},{energy}: {v}"
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(organic_band_path(f64::NAN, 8.0, 1.0, 0.0), "M0 0Z");
        assert_ne!(
            organic_band_path(100.0, 12.0, 0.6, 1.0),
            organic_band_path(100.0, 12.0, 0.6, -1.0)
        );
    }

    /// Ported from `upstream/tests/progress-geometry.test.ts`.
    #[test]
    fn line_thumb_and_orbit_contours_keep_stable_topology() {
        for e in [-1.0, 0.0, 1.0] {
            assert_eq!(
                organic_line_path(100.0, 12.0, 0.5, e).matches('C').count(),
                2
            );
            assert_eq!(organic_thumb_path(1.0, e).matches('C').count(), 8);
            assert_eq!(organic_orbit_path(0.5, e).matches('C').count(), 12);
        }
        for p in [0.0, 0.01, 0.5, 1.0] {
            for e in [-1.0, 0.0, 1.0] {
                for v in numbers(&organic_orbit_path(p, e)) {
                    assert!((0.0..=100.0).contains(&v), "{p},{e}: {v}");
                }
            }
        }
        assert_ne!(organic_thumb_path(0.0, 0.0), organic_thumb_path(1.0, 0.0));
    }
}
