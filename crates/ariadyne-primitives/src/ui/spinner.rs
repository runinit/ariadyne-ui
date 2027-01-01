use crate::{
    attributes::merge,
    motion::{
        animation::{Ease, bezier},
        browser::dom::{ElementExt, StyleExt},
        choreography::ease::{IN_OUT, SETTLE},
        geometry::js_round,
        use_loop, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{f64::consts::TAU, fmt::Write, sync::LazyLock};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, SvgElement};

/// Shape of a blooming [`Spinner`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpinnerVariant {
    /// Moves between a pebble, a star and a puff.
    #[default]
    Default,
    /// A pointed star.
    Point,
}

/// How a [`Spinner`] shows that work goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpinnerAppearance {
    /// One shape that turns and changes.
    #[default]
    Bloom,
    /// Three marks around a hub.
    Orbit,
    /// Three tiles that hop in turn.
    Relay,
}

const POINTS: usize = 64;
type Outline = [(f64, f64); POINTS];

fn outline(radius: impl Fn(f64) -> f64) -> Outline {
    let place = |v: f64| js_round((50.0 + v) * 100.0) / 100.0;
    std::array::from_fn(|i| {
        let angle = i as f64 / POINTS as f64 * TAU;
        let r = radius(angle);
        (place(r * angle.cos()), place(r * angle.sin()))
    })
}
fn pebble() -> Outline {
    outline(|t| 41.0 + 2.4 * (3.0 * t + 0.6).cos() + 1.4 * (5.0 * t).sin())
}
fn star() -> Outline {
    outline(|t| 21.0 + 23.0 * (2.0 * t).cos().abs().powf(1.9))
}
fn puff() -> Outline {
    outline(|t| 36.0 + 6.0 * (4.0 * t).cos().abs())
}
fn point() -> Outline {
    outline(|t| 12.0 + 32.0 * (2.0 * t).cos().abs().powf(2.4))
}
fn soft_point() -> Outline {
    outline(|t| 16.0 + 28.0 * (2.0 * t).cos().abs().powf(2.2))
}

fn write_path(d: &mut String, points: impl Iterator<Item = (f64, f64)>) {
    d.clear();
    d.push('M');
    for (i, (x, y)) in points.enumerate() {
        let _ = write!(d, "{}{x} {y}", if i > 0 { "L" } else { "" });
    }
    d.push('Z');
}

fn resting_path(pointed: bool) -> String {
    let mut d = String::new();
    write_path(&mut d, if pointed { point() } else { star() }.into_iter());
    d
}

/// Where a repeating animation is: which pair of keyframes, and how far between them.
fn keyframe(elapsed: f64, seconds: f64, times: &[f64], ease: Ease) -> (usize, f64) {
    let progress = (elapsed.max(0.0) / 1000.0 / seconds).fract();
    let from = times
        .iter()
        .rposition(|time| *time <= progress)
        .unwrap_or(0)
        .min(times.len() - 2);
    (
        from,
        bezier(
            ease,
            (progress - times[from]) / (times[from + 1] - times[from]),
        ),
    )
}

fn seed(d: &mut String, elapsed: f64, pointed: bool) {
    static POINT: LazyLock<[Outline; 2]> = LazyLock::new(|| [point(), soft_point()]);
    static BLOOM: LazyLock<[Outline; 3]> = LazyLock::new(|| [pebble(), star(), puff()]);
    let (shapes, seconds, times): (&[&Outline], _, &[f64]) = if pointed {
        let [a, b] = &*POINT;
        (&[a, b, a], 2.8, &[0.0, 0.5, 1.0])
    } else {
        let [a, b, c] = &*BLOOM;
        (&[a, b, b, c, a], 4.2, &[0.0, 0.3, 0.45, 0.75, 1.0])
    };
    let (from, mix) = keyframe(elapsed, seconds, times, SETTLE);
    let between = |a: f64, b: f64| js_round((a + (b - a) * mix) * 1e5) / 1e5;
    write_path(
        d,
        shapes[from]
            .iter()
            .zip(shapes[from + 1])
            .map(|(a, b)| (between(a.0, b.0), between(a.1, b.1))),
    )
}

/// A value that leaves `rest`, reaches `peak` halfway and returns.
fn there_and_back(elapsed: f64, seconds: f64, ease: Ease, rest: f64, peak: f64) -> f64 {
    let (half, mix) = keyframe(elapsed, seconds, &[0.0, 0.5, 1.0], ease);
    if half == 0 {
        rest + (peak - rest) * mix
    } else {
        peak + (rest - peak) * mix
    }
}

/// [`there_and_back`] with one easing for the whole round trip.
fn swell(elapsed: f64, seconds: f64, ease: Ease, rest: f64, peak: f64) -> f64 {
    let progress = bezier(ease, (elapsed.max(0.0) / 1000.0 / seconds).fract());
    peak - (peak - rest) * (2.0 * progress - 1.0).abs()
}

struct SpinnerTargets {
    root: HtmlElement,
    group: Option<SvgElement>,
    seed: Option<SvgElement>,
    drawn: String,
    next: String,
    core: Option<SvgElement>,
    tiles: [Option<SvgElement>; 3],
}

impl SpinnerTargets {
    fn query(root: &HtmlElement) -> Self {
        let find = |selector: &str| {
            root.query_selector(selector)
                .ok()
                .flatten()
                .map(|el| el.unchecked_into::<SvgElement>())
        };
        let seed = find(".seed");
        Self {
            root: root.clone(),
            group: find("svg > g"),
            drawn: seed
                .as_ref()
                .and_then(|el| el.get_attribute("d"))
                .unwrap_or_default(),
            next: String::new(),
            seed,
            core: find(".core"),
            tiles: [
                find("rect.v-pulse__mark--0"),
                find("rect.v-pulse__mark--1"),
                find("rect.v-pulse__mark--2"),
            ],
        }
    }
}

/// Draws one frame, or the resting state when `elapsed` is `None`.
fn paint(targets: &mut SpinnerTargets, elapsed: Option<f64>, pointed: bool) {
    let set = |el: Option<&SvgElement>, property: &str, value: Option<String>| {
        if let Some(el) = el {
            el.style_to(property, &value.unwrap_or_default());
        }
    };
    let turn = |seconds: f64| {
        elapsed.map(|t| format!("rotate({}deg)", t / 1000.0 / seconds * 360.0 % 360.0))
    };
    if let Some(seed_path) = targets.seed.as_ref() {
        if let Some(t) = elapsed {
            seed(&mut targets.next, t, pointed);
        } else {
            targets.next = resting_path(pointed);
        }
        if targets.next != targets.drawn && seed_path.set_attribute("d", &targets.next).is_ok() {
            std::mem::swap(&mut targets.next, &mut targets.drawn);
        }
        set(targets.group.as_ref(), "transform", turn(16.0));
        let pulse = |t| format!("scale({})", there_and_back(t, 2.1, IN_OUT, 1.0, 0.6));
        set(targets.core.as_ref(), "transform", elapsed.map(pulse));
        return;
    }
    set(targets.group.as_ref(), "transform", turn(3.6));
    for (i, tile) in targets.tiles.iter().enumerate() {
        let elapsed = elapsed.map(|t| t - (i as f64) * 220.0);
        let hop = |rest, peak| elapsed.map(|t| there_and_back(t, 1.8, SETTLE, rest, peak));
        if let Some(tile) = tile.as_ref() {
            tile.attr("rx", &hop(10.0, 5.0).unwrap_or(10.0).to_string());
        }
        set(
            tile.as_ref(),
            "opacity",
            elapsed.map(|t| swell(t, 1.8, SETTLE, 0.45, 1.0).to_string()),
        );
        set(
            tile.as_ref(),
            "transform",
            hop(0.0, -15.0)
                .filter(|y| *y != 0.0)
                .map(|y| format!("translateY({y}px)")),
        );
    }
}

/// Says that work is going on. It keeps still offscreen and with reduced motion.
#[component]
pub fn Spinner(
    #[props(default)] variant: SpinnerVariant,
    #[props(default)] appearance: SpinnerAppearance,
    /// Text shown below, which also names the spinner. Without it the name is "Working".
    #[props(into)]
    label: Option<String>,
    /// Keeps it still.
    #[props(default)]
    paused: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let pointed = variant == SpinnerVariant::Point;
    let (watch, stage) = use_motion_visibility();
    let active = use_memo(move || stage().enabled && stage().in_view && !paused());
    let cached_targets = use_hook(|| CopyValue::new(None::<SpinnerTargets>));
    let animate = use_loop(active.into(), move |root, elapsed| {
        let mut targets_slot = cached_targets;
        let Ok(mut slot) = targets_slot.try_write() else {
            return;
        };
        if slot
            .as_ref()
            .is_some_and(|t| !t.root.is_same_node(Some(root)))
        {
            *slot = None;
        }
        paint(
            slot.get_or_insert_with(|| SpinnerTargets::query(root)),
            elapsed,
            pointed,
        );
    });
    let label = label.filter(|label| !label.is_empty());
    let base = attributes!(span {
        class: if pointed { "v-pulse -point" } else { "v-pulse" },
        "data-slot": "spinner",
        "data-part": "root",
        "data-appearance": match appearance {
            SpinnerAppearance::Bloom => "bloom",
            SpinnerAppearance::Orbit => "orbit",
            SpinnerAppearance::Relay => "relay",
        },
        "data-paused": paused().then_some("true"),
        "data-animated": active().then_some("true"),
        role: "status",
        aria_label: label.clone().unwrap_or_else(|| "Working".to_string()),
        onmounted: move |event: MountedEvent| {
            watch.call(event.clone());
            animate.call(event);
        },
    });
    let still = use_hook(|| resting_path(pointed));
    rsx! {
        span { ..merge(vec![base, attributes]),
            svg { view_box: "0 0 100 100", "aria-hidden": "true",
                match appearance {
                    SpinnerAppearance::Bloom => rsx! {
                        g { path { class: "seed", d: still } }
                        circle { class: "core", cx: "50", cy: "50", r: "5" }
                    },
                    SpinnerAppearance::Orbit => rsx! {
                        circle { class: "v-pulse__orbit", cx: "50", cy: "50", r: "33" }
                        g {                             for i in 0..3 {
                                g { transform: "rotate({i * 120} 50 50)",
                                    ellipse {
                                        class: "v-pulse__mark v-pulse__mark--{i}",
                                        cx: "50",
                                        cy: "17",
                                        rx: 9 - i * 2,
                                        ry: 12 - i * 2,
                                    }
                                }
                            }
                        }
                        path { class: "v-pulse__hub", d: "M50 39Q51 49 61 50Q51 51 50 61Q49 51 39 50Q49 49 50 39Z" }
                    },
                    SpinnerAppearance::Relay => rsx! {
                        path { class: "v-pulse__orbit", d: "M15 58H85" }
                        for i in 0..3 {
                            rect {
                                class: "v-pulse__mark v-pulse__mark--{i}",
                                x: 9 + i * 30,
                                y: "39",
                                width: "22",
                                height: "28",
                                rx: "10",
                            }
                        }
                    },
                }
            }
            if let Some(label) = label {
                SpinnerLabel { {label} }
            }
            {children}
        }
    }
}

/// The text below a [`Spinner`].
#[component]
pub fn SpinnerLabel(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span { class: "v-pulse__label", "data-slot": "spinner-label", "data-part": "label" });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reusing_path_storage_preserves_both_spinner_cycles() {
        let mut d = String::new();
        for (pointed, ms, shape) in [
            (false, 0., pebble()),
            (false, 1500., star()),
            (false, 3150., puff()),
            (false, 4200., pebble()),
            (true, 0., point()),
            (true, 1400., soft_point()),
            (true, 2800., point()),
        ] {
            seed(&mut d, ms, pointed);
            let mut expected = String::new();
            write_path(&mut expected, shape.into_iter());
            assert_eq!(d, expected);
        }
    }
}
