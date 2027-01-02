//! Shared SVG mark animation wrappers for Cartesian, circular, and radar charts.
//!
//! Uses [`LiveLane`] and [`use_chart_motion`] on wasm32 so enter and data-update animations match
//! upstream Framer Motion geometry, dash drawing, opacity fades, and path morphing without
//! letting VDOM diffs overwrite live frames. Outside wasm32 (SSR), components render their exact
//! resting attributes and styles.

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

use crate::ui::chart_geometry::format_coord;

#[cfg(target_arch = "wasm32")]
use crate::{
    motion::{
        animation::Transition,
        browser::{
            dom::{self, ElementExt},
            lane::LiveLane,
        },
    },
    ui::chart_geometry::use_chart_motion,
};

/// Normalizes non-finite values and `-0.0` to `0.0`.
pub(crate) fn clean_zero(value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 {
        0.0
    } else {
        value
    }
}

/// Splits an SVG path `d` string into a command skeleton (`'#'` per number) and numeric values.
pub(crate) fn parse_path_template(d: &str) -> (String, Vec<f64>) {
    let bytes = d.as_bytes();
    let len = bytes.len();
    let mut skeleton = String::with_capacity(len);
    let mut numbers = Vec::new();
    let mut i = 0;

    while i < len {
        let b = bytes[i];
        let starts_num = b.is_ascii_digit()
            || (b == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit())
            || (b == b'-'
                && i + 1 < len
                && (bytes[i + 1].is_ascii_digit()
                    || (bytes[i + 1] == b'.' && i + 2 < len && bytes[i + 2].is_ascii_digit())));
        if starts_num {
            let start = i;
            if bytes[i] == b'-' {
                i += 1;
            }
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if i < len && bytes[i] == b'.' && i + 1 < len && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if let Ok(value) = d[start..i].parse::<f64>() {
                skeleton.push('#');
                numbers.push(value);
                continue;
            }
            skeleton.push_str(&d[start..i]);
        } else {
            let ch = d[i..].chars().next().unwrap_or('\0');
            skeleton.push(ch);
            i += ch.len_utf8();
        }
    }

    (skeleton, numbers)
}

/// Returns true when two SVG paths share the exact same command skeleton and number count.
pub(crate) fn can_blend_paths(from: &str, to: &str) -> bool {
    let (sk_a, nums_a) = parse_path_template(from);
    let (sk_b, nums_b) = parse_path_template(to);
    sk_a == sk_b && nums_a.len() == nums_b.len()
}

/// Interpolates numeric slots inside a pre-parsed path skeleton.
pub(crate) fn blend_path(skeleton: &str, from: &[f64], to: &[f64], share: f64) -> String {
    let mut out = String::with_capacity(skeleton.len() + from.len() * 6);
    let mut iter = from.iter().zip(to.iter());
    for ch in skeleton.chars() {
        if ch == '#'
            && let Some((&a, &b)) = iter.next()
        {
            out.push_str(&format_coord(a + (b - a) * share));
        } else {
            out.push(ch);
        }
    }
    out
}

/// Blends between two SVG paths when their templates match; otherwise snaps cleanly to `to`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn safe_blend_path(from: &str, to: &str, share: f64) -> String {
    if !can_blend_paths(from, to) || share >= 1.0 {
        return to.to_string();
    }
    if share <= 0.0 {
        return from.to_string();
    }
    let (sk_a, nums_a) = parse_path_template(from);
    let (_, nums_b) = parse_path_template(to);
    blend_path(&sk_a, &nums_a, &nums_b, share)
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn group_style(use_scale_box: bool, opacity: f64, scale: Option<f64>) -> String {
    let op = format_coord(opacity.clamp(0.0, 1.0));
    if use_scale_box {
        match scale {
            Some(s) if (s - 1.0).abs() > 1e-4 => format!(
                "transform: scale({}); transform-box: fill-box; transform-origin: 50% 50%; opacity: {op}",
                format_coord(s)
            ),
            _ => format!("transform-box: fill-box; transform-origin: 50% 50%; opacity: {op}"),
        }
    } else {
        format!("opacity: {op}")
    }
}

fn path_initial_style(
    use_scale_box: bool,
    initial_opacity: Option<f64>,
    opacity: f64,
    scale: Option<f64>,
) -> Option<String> {
    if use_scale_box {
        Some(group_style(true, opacity, scale))
    } else if initial_opacity.is_some() || (opacity - 1.0).abs() > f64::EPSILON {
        Some(format!(
            "opacity: {}",
            format_coord(opacity.clamp(0.0, 1.0))
        ))
    } else {
        None
    }
}

#[cfg(target_arch = "wasm32")]
fn mounted_svg(event: &MountedEvent) -> Option<(web_sys::Element, web_sys::SvgElement)> {
    let el = event.data().downcast::<web_sys::Element>()?.clone();
    let svg = el.clone().dyn_into::<web_sys::SvgElement>().ok()?;
    Some((el, svg))
}

#[cfg(target_arch = "wasm32")]
fn set_svg_prop(svg: &web_sys::SvgElement, prop: &str, value: &str) {
    dom::set_style_prop(&svg.style(), prop, value);
}

#[cfg(target_arch = "wasm32")]
fn set_scale_transform(svg: &web_sys::SvgElement, scale: f64) {
    if (scale - 1.0).abs() <= 1e-4 {
        set_svg_prop(svg, "transform", "");
    } else {
        set_svg_prop(svg, "transform", &format!("scale({})", format_coord(scale)));
    }
}

#[cfg(target_arch = "wasm32")]
fn animate_or_jump(lane: &LiveLane, target: f64, quiet: bool, transition: Transition) {
    if quiet || transition.is_instant() {
        lane.jump(target);
    } else {
        lane.to(target, transition, || {});
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
struct GroupTarget {
    opacity: f64,
}

#[cfg(target_arch = "wasm32")]
struct GroupState {
    svg: web_sys::SvgElement,
    opacity: LiveLane,
    scale: Option<LiveLane>,
    last_opacity: f64,
}

/// Animated SVG `<g>` wrapper supporting opacity fades and optional centered scale entrances.
#[component]
pub(crate) fn AnimatedChartGroup(
    opacity: f64,
    initial_scale: Option<f64>,
    use_scale_box: bool,
    onpointerenter: Option<EventHandler<PointerEvent>>,
    children: Element,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let motion = use_chart_motion();
        let mut target_cell = use_hook(|| CopyValue::new(GroupTarget { opacity }));
        target_cell.set(GroupTarget { opacity });
        let mut state_cell = use_hook(|| CopyValue::new(None::<GroupState>));
        let initial_style = use_hook(|| {
            let quiet = motion.peek().quiet;
            if quiet {
                group_style(use_scale_box, opacity, None)
            } else {
                group_style(use_scale_box, 0.0, initial_scale)
            }
        });

        use_effect(use_reactive((&opacity,), move |(next_op,)| {
            let timing = motion();
            let mut guard = state_cell.write_unchecked();
            let Some(state) = guard.as_mut() else {
                return;
            };
            if timing.quiet {
                if (state.last_opacity - next_op).abs() > f64::EPSILON
                    || (state.opacity.get() - next_op).abs() > f64::EPSILON
                {
                    state.opacity.jump(next_op);
                    state.last_opacity = next_op;
                }
                if let Some(scale) = &state.scale {
                    scale.jump(1.0);
                    set_svg_prop(&state.svg, "transform", "");
                }
            } else if (state.last_opacity - next_op).abs() > f64::EPSILON {
                state.opacity.to(next_op, timing.transition.native(), || {});
                state.last_opacity = next_op;
            }
        }));

        rsx! {
            g {
                style: "{initial_style}",
                onmounted: move |event| {
                    let Some((_el, svg)) = mounted_svg(&event) else {
                        return;
                    };
                    let timing = *motion.peek();
                    let target = target_cell.peek().opacity;
                    let svg_op = svg.clone();
                    let op_lane = LiveLane::new(if timing.quiet { target } else { 0.0 }, move |v| {
                        set_svg_prop(&svg_op, "opacity", &format_coord(v.clamp(0.0, 1.0)));
                    });
                    let scale_lane = initial_scale.map(|s0| {
                        let svg_sc = svg.clone();
                        LiveLane::new(if timing.quiet { 1.0 } else { s0 }, move |v| {
                            set_scale_transform(&svg_sc, v);
                        })
                    });
                    if use_scale_box {
                        set_svg_prop(&svg, "transform-box", "fill-box");
                        set_svg_prop(&svg, "transform-origin", "50% 50%");
                    }
                    if timing.quiet {
                        set_svg_prop(&svg, "opacity", &format_coord(target.clamp(0.0, 1.0)));
                        if use_scale_box {
                            set_svg_prop(&svg, "transform", "");
                        }
                    } else {
                        set_svg_prop(&svg, "opacity", "0");
                        op_lane.to(target, timing.transition.native(), || {});
                        if let (Some(s0), Some(lane)) = (initial_scale, scale_lane.as_ref()) {
                            set_scale_transform(&svg, s0);
                            let svg_done = svg.clone();
                            lane.to(1.0, timing.transition, move || {
                                set_svg_prop(&svg_done, "transform", "");
                            });
                        }
                    }
                    state_cell.set(Some(GroupState {
                        svg,
                        opacity: op_lane,
                        scale: scale_lane,
                        last_opacity: target,
                    }));
                },
                onpointerenter: move |e| {
                    if let Some(handler) = onpointerenter {
                        handler.call(e);
                    }
                },
                {children}
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = initial_scale;
        let resting = group_style(use_scale_box, opacity, None);
        rsx! {
            g {
                style: "{resting}",
                onpointerenter: move |e| {
                    if let Some(handler) = onpointerenter {
                        handler.call(e);
                    }
                },
                {children}
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
struct BarTarget {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    opacity: f64,
}

#[cfg(target_arch = "wasm32")]
struct BarState {
    x: LiveLane,
    y: LiveLane,
    width: LiveLane,
    height: LiveLane,
    opacity: LiveLane,
    last: BarTarget,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy)]
struct BarLive {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Animated SVG `<rect data-slot="chart-mark">` matching Framer Motion's transform-based bar
/// layout (`width`/`height` attributes, CSS `translateX`/`translateY`, no `x`/`y`/`opacity` attrs).
#[component]
pub(crate) fn AnimatedChartBar(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    start_y: f64,
    horizontal: bool,
    opacity: f64,
    fill: String,
    rx: &'static str,
    onpointerenter: EventHandler<PointerEvent>,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let motion = use_chart_motion();
        let target = BarTarget {
            x: clean_zero(x),
            y: clean_zero(y),
            width: clean_zero(width),
            height: clean_zero(height),
            opacity: opacity.clamp(0.0, 1.0),
        };
        let mut target_cell = use_hook(|| CopyValue::new(target));
        target_cell.set(target);
        let mut state_cell = use_hook(|| CopyValue::new(None::<BarState>));
        let (init_w, init_h, init_style) = use_hook(|| {
            let quiet = motion.peek().quiet;
            let (ix, iy, iw, ih, iop) = if quiet {
                (
                    target.x,
                    target.y,
                    target.width,
                    target.height,
                    target.opacity,
                )
            } else if horizontal {
                (target.x, target.y, 0.0, target.height, 0.0)
            } else {
                (target.x, clean_zero(start_y), target.width, 0.0, 0.0)
            };
            (
                format!("{}px", clean_zero(iw)),
                format!("{}px", clean_zero(ih)),
                format!(
                    "transform: translateX({}px) translateY({}px); transform-box: fill-box; transform-origin: 50% 50%; opacity: {}",
                    clean_zero(ix),
                    clean_zero(iy),
                    format_coord(iop)
                ),
            )
        });

        use_effect(use_reactive(
            (
                &target.x,
                &target.y,
                &target.width,
                &target.height,
                &target.opacity,
            ),
            move |(tx, ty, tw, th, top)| {
                let timing = motion();
                let mut guard = state_cell.write_unchecked();
                let Some(state) = guard.as_mut() else {
                    return;
                };
                if timing.quiet {
                    state.x.jump(tx);
                    state.y.jump(ty);
                    state.width.jump(tw);
                    state.height.jump(th);
                    state.opacity.jump(top);
                } else {
                    if (state.last.x - tx).abs() > f64::EPSILON {
                        animate_or_jump(&state.x, tx, false, timing.transition);
                    }
                    if (state.last.y - ty).abs() > f64::EPSILON {
                        animate_or_jump(&state.y, ty, false, timing.transition);
                    }
                    if (state.last.width - tw).abs() > f64::EPSILON {
                        animate_or_jump(&state.width, tw, false, timing.geometry_transition);
                    }
                    if (state.last.height - th).abs() > f64::EPSILON {
                        animate_or_jump(&state.height, th, false, timing.geometry_transition);
                    }
                    if (state.last.opacity - top).abs() > f64::EPSILON {
                        animate_or_jump(&state.opacity, top, false, timing.transition.native());
                    }
                }
                state.last = BarTarget {
                    x: tx,
                    y: ty,
                    width: tw,
                    height: th,
                    opacity: top,
                };
            },
        ));

        rsx! {
            rect {
                "data-slot": "chart-mark",
                fill: "{fill}",
                rx: "{rx}",
                width: "{init_w}",
                height: "{init_h}",
                style: "{init_style}",
                onmounted: move |event| {
                    let Some((el, svg)) = mounted_svg(&event) else {
                        return;
                    };
                    let timing = *motion.peek();
                    let t = *target_cell.peek();
                    let (ix, iy, iw, ih, iop) = if timing.quiet {
                        (t.x, t.y, t.width, t.height, t.opacity)
                    } else if horizontal {
                        (t.x, t.y, 0.0, t.height, 0.0)
                    } else {
                        (t.x, clean_zero(start_y), t.width, 0.0, 0.0)
                    };
                    let live = Rc::new(RefCell::new(BarLive {
                        x: ix,
                        y: iy,
                        width: iw,
                        height: ih,
                    }));
                    let apply_transform = {
                        let svg = svg.clone();
                        let live = Rc::clone(&live);
                        move || {
                            let s = *live.borrow();
                            set_svg_prop(
                                &svg,
                                "transform",
                                &format!(
                                    "translateX({}px) translateY({}px)",
                                    clean_zero(s.x),
                                    clean_zero(s.y)
                                ),
                            );
                        }
                    };
                    let x_lane = {
                        let live = Rc::clone(&live);
                        let apply = apply_transform.clone();
                        LiveLane::new(ix, move |v| {
                            live.borrow_mut().x = v;
                            apply();
                        })
                    };
                    let y_lane = {
                        let live = Rc::clone(&live);
                        let apply = apply_transform.clone();
                        LiveLane::new(iy, move |v| {
                            live.borrow_mut().y = v;
                            apply();
                        })
                    };
                    let w_lane = {
                        let el = el.clone();
                        let live = Rc::clone(&live);
                        LiveLane::new(iw, move |v| {
                            let w = clean_zero(v.max(0.0));
                            live.borrow_mut().width = w;
                            el.attr("width", &format!("{w}px"));
                        })
                    };
                    let h_lane = {
                        let el = el.clone();
                        let live = Rc::clone(&live);
                        LiveLane::new(ih, move |v| {
                            let h = clean_zero(v.max(0.0));
                            live.borrow_mut().height = h;
                            el.attr("height", &format!("{h}px"));
                        })
                    };
                    let op_lane = {
                        let svg = svg.clone();
                        LiveLane::new(iop, move |v| {
                            set_svg_prop(&svg, "opacity", &format_coord(v.clamp(0.0, 1.0)));
                        })
                    };
                    el.attr("width", &format!("{}px", clean_zero(iw)));
                    el.attr("height", &format!("{}px", clean_zero(ih)));
                    set_svg_prop(&svg, "transform-box", "fill-box");
                    set_svg_prop(&svg, "transform-origin", "50% 50%");
                    set_svg_prop(
                        &svg,
                        "transform",
                        &format!(
                            "translateX({}px) translateY({}px)",
                            clean_zero(ix),
                            clean_zero(iy)
                        ),
                    );
                    set_svg_prop(&svg, "opacity", &format_coord(iop));
                    if !timing.quiet {
                        animate_or_jump(&x_lane, t.x, false, timing.transition);
                        animate_or_jump(&y_lane, t.y, false, timing.transition);
                        animate_or_jump(&w_lane, t.width, false, timing.geometry_transition);
                        animate_or_jump(&h_lane, t.height, false, timing.geometry_transition);
                        animate_or_jump(&op_lane, t.opacity, false, timing.transition.native());
                    }
                    state_cell.set(Some(BarState {
                        x: x_lane,
                        y: y_lane,
                        width: w_lane,
                        height: h_lane,
                        opacity: op_lane,
                        last: t,
                    }));
                },
                onpointerenter: move |e| onpointerenter.call(e),
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (start_y, horizontal);
        let w = clean_zero(width);
        let h = clean_zero(height);
        let bx = clean_zero(x);
        let by = clean_zero(y);
        let op = format_coord(opacity.clamp(0.0, 1.0));
        rsx! {
            rect {
                "data-slot": "chart-mark",
                fill: "{fill}",
                rx: "{rx}",
                width: "{w}px",
                height: "{h}px",
                style: "transform: translateX({bx}px) translateY({by}px); transform-box: fill-box; transform-origin: 50% 50%; opacity: {op}",
                onpointerenter: move |e| onpointerenter.call(e),
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, PartialEq)]
struct PathTarget {
    d: String,
    opacity: f64,
}

#[cfg(target_arch = "wasm32")]
struct PathMorph {
    skeleton: String,
    from: Vec<f64>,
    to: Vec<f64>,
    target: String,
}

#[cfg(target_arch = "wasm32")]
struct PathState {
    el: web_sys::Element,
    svg: web_sys::SvgElement,
    cur_d: Rc<RefCell<String>>,
    morph: Rc<RefCell<Option<PathMorph>>>,
    path_t: LiveLane,
    path_len: Option<LiveLane>,
    opacity: Option<LiveLane>,
    scale: Option<LiveLane>,
    last: PathTarget,
}

/// Animated SVG `<path data-slot="chart-mark">` supporting stroke drawing (`pathLength`),
/// compatible template `d` morphing, opacity fades, and optional centered scale entrances.
#[component]
pub(crate) fn AnimatedChartPath(
    d: String,
    fill: String,
    fill_opacity: Option<&'static str>,
    stroke: Option<String>,
    stroke_width: Option<&'static str>,
    stroke_linecap: Option<&'static str>,
    stroke_linejoin: Option<&'static str>,
    animate_path_length: bool,
    initial_opacity: Option<f64>,
    opacity: f64,
    initial_scale: Option<f64>,
    use_scale_box: bool,
    onpointerenter: Option<EventHandler<PointerEvent>>,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let motion = use_chart_motion();
        let target_op = opacity.clamp(0.0, 1.0);
        let mut target_cell = use_hook(|| {
            CopyValue::new(PathTarget {
                d: d.clone(),
                opacity: target_op,
            })
        });
        target_cell.set(PathTarget {
            d: d.clone(),
            opacity: target_op,
        });
        let mut state_cell = use_hook(|| CopyValue::new(None::<PathState>));
        let (init_d, init_dash, init_style) = use_hook(|| {
            let quiet = motion.peek().quiet;
            let dash = animate_path_length.then_some(if quiet { "1 1" } else { "0 1" });
            let style = if quiet {
                path_initial_style(use_scale_box, initial_opacity, target_op, None)
            } else {
                let op = initial_opacity.unwrap_or(target_op);
                path_initial_style(use_scale_box, initial_opacity, op, initial_scale)
            };
            (d.clone(), dash, style)
        });

        use_effect(use_reactive((&d, &target_op), move |(next_d, next_op)| {
            let timing = motion();
            let mut guard = state_cell.write_unchecked();
            let Some(state) = guard.as_mut() else {
                return;
            };
            if timing.quiet {
                if state.last.d != next_d || *state.cur_d.borrow() != next_d {
                    state.morph.borrow_mut().take();
                    state.path_t.stop();
                    state.el.attr("d", &next_d);
                    *state.cur_d.borrow_mut() = next_d.clone();
                }
                if let Some(path_len) = &state.path_len {
                    path_len.jump(1.0);
                    state.el.attr("stroke-dasharray", "1 1");
                }
                if let Some(op_lane) = &state.opacity {
                    op_lane.jump(next_op);
                } else if initial_opacity.is_some()
                    || use_scale_box
                    || (next_op - 1.0).abs() > f64::EPSILON
                {
                    set_svg_prop(&state.svg, "opacity", &format_coord(next_op));
                }
                if let Some(scale) = &state.scale {
                    scale.jump(1.0);
                    set_svg_prop(&state.svg, "transform", "");
                }
            } else {
                if state.last.d != next_d {
                    let from_d = state.cur_d.borrow().clone();
                    let (sk_a, nums_a) = parse_path_template(&from_d);
                    let (sk_b, nums_b) = parse_path_template(&next_d);
                    if sk_a == sk_b && nums_a.len() == nums_b.len() && !nums_a.is_empty() {
                        *state.morph.borrow_mut() = Some(PathMorph {
                            skeleton: sk_a,
                            from: nums_a,
                            to: nums_b,
                            target: next_d.clone(),
                        });
                        state.path_t.jump(0.0);
                        let el_done = state.el.clone();
                        let cur_d_done = Rc::clone(&state.cur_d);
                        let morph_done = Rc::clone(&state.morph);
                        let exact = next_d.clone();
                        state.path_t.to(1.0, timing.transition, move || {
                            morph_done.borrow_mut().take();
                            el_done.attr("d", &exact);
                            *cur_d_done.borrow_mut() = exact;
                        });
                    } else {
                        state.morph.borrow_mut().take();
                        state.path_t.stop();
                        state.el.attr("d", &next_d);
                        *state.cur_d.borrow_mut() = next_d.clone();
                    }
                }
                if (state.last.opacity - next_op).abs() > f64::EPSILON {
                    if let Some(op_lane) = &state.opacity {
                        op_lane.to(next_op, timing.transition.native(), || {});
                    } else {
                        set_svg_prop(&state.svg, "opacity", &format_coord(next_op));
                    }
                }
            }
            state.last = PathTarget {
                d: next_d,
                opacity: next_op,
            };
        }));

        rsx! {
            path {
                "data-slot": "chart-mark",
                d: "{init_d}",
                fill: "{fill}",
                "fill-opacity": fill_opacity,
                stroke: stroke.as_deref(),
                "stroke-width": stroke_width,
                "stroke-linecap": stroke_linecap,
                "stroke-linejoin": stroke_linejoin,
                "pathLength": animate_path_length.then_some("1"),
                "stroke-dashoffset": animate_path_length.then_some("0"),
                "stroke-dasharray": init_dash,
                style: init_style.as_deref(),
                onmounted: move |event| {
                    let Some((el, svg)) = mounted_svg(&event) else {
                        return;
                    };
                    let timing = *motion.peek();
                    let t = target_cell.peek().clone();
                    let cur_d = Rc::new(RefCell::new(t.d.clone()));
                    let morph: Rc<RefCell<Option<PathMorph>>> = Rc::new(RefCell::new(None));
                    let path_t = {
                        let el = el.clone();
                        let cur_d = Rc::clone(&cur_d);
                        let morph = Rc::clone(&morph);
                        LiveLane::new(1.0, move |share| {
                            if let Some(active) = morph.borrow().as_ref() {
                                let blended = if share >= 1.0 {
                                    active.target.clone()
                                } else {
                                    blend_path(&active.skeleton, &active.from, &active.to, share)
                                };
                                el.attr("d", &blended);
                                *cur_d.borrow_mut() = blended;
                            }
                        })
                    };
                    let path_len = animate_path_length.then(|| {
                        let el = el.clone();
                        LiveLane::new(if timing.quiet { 1.0 } else { 0.0 }, move |v| {
                            el.attr("stroke-dasharray", &format!("{} 1", format_coord(v.clamp(0.0, 1.0))));
                        })
                    });
                    let track_opacity =
                        initial_opacity.is_some() || use_scale_box || (t.opacity - 1.0).abs() > f64::EPSILON;
                    let start_op = if timing.quiet {
                        t.opacity
                    } else {
                        initial_opacity.unwrap_or(t.opacity)
                    };
                    let op_lane = track_opacity.then(|| {
                        let svg = svg.clone();
                        LiveLane::new(start_op, move |v| {
                            set_svg_prop(&svg, "opacity", &format_coord(v.clamp(0.0, 1.0)));
                        })
                    });
                    let scale_lane = initial_scale.map(|s0| {
                        let svg = svg.clone();
                        LiveLane::new(if timing.quiet { 1.0 } else { s0 }, move |v| {
                            set_scale_transform(&svg, v);
                        })
                    });
                    el.attr("d", &t.d);
                    if use_scale_box {
                        set_svg_prop(&svg, "transform-box", "fill-box");
                        set_svg_prop(&svg, "transform-origin", "50% 50%");
                    }
                    if timing.quiet {
                        if animate_path_length {
                            el.attr("stroke-dasharray", "1 1");
                        }
                        if track_opacity {
                            set_svg_prop(&svg, "opacity", &format_coord(t.opacity));
                        }
                        if use_scale_box {
                            set_svg_prop(&svg, "transform", "");
                        }
                    } else {
                        if let Some(lane) = path_len.as_ref() {
                            el.attr("stroke-dasharray", "0 1");
                            let el_done = el.clone();
                            lane.to(1.0, timing.geometry_transition, move || {
                                el_done.attr("stroke-dasharray", "1 1");
                            });
                        }
                        if let Some(op0) = initial_opacity
                            && let Some(lane) = op_lane.as_ref()
                        {
                            set_svg_prop(&svg, "opacity", &format_coord(op0.clamp(0.0, 1.0)));
                            lane.to(t.opacity, timing.transition.native(), || {});
                        } else if track_opacity {
                            set_svg_prop(&svg, "opacity", &format_coord(t.opacity));
                        }
                        if let (Some(s0), Some(lane)) = (initial_scale, scale_lane.as_ref()) {
                            set_scale_transform(&svg, s0);
                            let svg_done = svg.clone();
                            lane.to(1.0, timing.transition, move || {
                                set_svg_prop(&svg_done, "transform", "");
                            });
                        }
                    }
                    state_cell.set(Some(PathState {
                        el,
                        svg,
                        cur_d,
                        morph,
                        path_t,
                        path_len,
                        opacity: op_lane,
                        scale: scale_lane,
                        last: t,
                    }));
                },
                onpointerenter: move |e| {
                    if let Some(handler) = onpointerenter {
                        handler.call(e);
                    }
                },
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (initial_scale,);
        let style = path_initial_style(
            use_scale_box,
            initial_opacity,
            opacity.clamp(0.0, 1.0),
            None,
        );
        rsx! {
            path {
                "data-slot": "chart-mark",
                d: "{d}",
                fill: "{fill}",
                "fill-opacity": fill_opacity,
                stroke: stroke.as_deref(),
                "stroke-width": stroke_width,
                "stroke-linecap": stroke_linecap,
                "stroke-linejoin": stroke_linejoin,
                "pathLength": animate_path_length.then_some("1"),
                "stroke-dashoffset": animate_path_length.then_some("0"),
                "stroke-dasharray": animate_path_length.then_some("1 1"),
                style: style.as_deref(),
                onpointerenter: move |e| {
                    if let Some(handler) = onpointerenter {
                        handler.call(e);
                    }
                },
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
struct CircleTarget {
    cx: f64,
    cy: f64,
    r: f64,
}

#[cfg(target_arch = "wasm32")]
struct CircleState {
    svg: web_sys::SvgElement,
    cx: LiveLane,
    cy: LiveLane,
    r: LiveLane,
    opacity: LiveLane,
    scale: Option<LiveLane>,
    last: CircleTarget,
}

/// Animated SVG `<circle>` for Cartesian inspection dots and radar vertices.
#[component]
pub(crate) fn AnimatedChartCircle(
    data_slot: Option<&'static str>,
    cx: f64,
    cy: f64,
    r: f64,
    fill: String,
    stroke: &'static str,
    stroke_width: &'static str,
    use_scale_box: bool,
    initial_scale: Option<f64>,
    initial_r: Option<f64>,
    onpointerenter: Option<EventHandler<PointerEvent>>,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let motion = use_chart_motion();
        let target = CircleTarget {
            cx: clean_zero(cx),
            cy: clean_zero(cy),
            r: clean_zero(r),
        };
        let mut target_cell = use_hook(|| CopyValue::new(target));
        target_cell.set(target);
        let mut state_cell = use_hook(|| CopyValue::new(None::<CircleState>));
        let (init_cx, init_cy, init_r, init_style) = use_hook(|| {
            let quiet = motion.peek().quiet;
            let ir = if quiet {
                target.r
            } else {
                initial_r.unwrap_or(target.r)
            };
            let style = if quiet {
                group_style(use_scale_box, 1.0, None)
            } else {
                group_style(use_scale_box, 0.0, initial_scale)
            };
            (
                format_coord(target.cx),
                format_coord(target.cy),
                format_coord(ir),
                style,
            )
        });

        use_effect(use_reactive(
            (&target.cx, &target.cy, &target.r),
            move |(tcx, tcy, tr)| {
                let timing = motion();
                let mut guard = state_cell.write_unchecked();
                let Some(state) = guard.as_mut() else {
                    return;
                };
                if timing.quiet {
                    state.cx.jump(tcx);
                    state.cy.jump(tcy);
                    state.r.jump(tr);
                    state.opacity.jump(1.0);
                    if let Some(scale) = &state.scale {
                        scale.jump(1.0);
                        set_svg_prop(&state.svg, "transform", "");
                    }
                } else {
                    if (state.last.cx - tcx).abs() > f64::EPSILON {
                        animate_or_jump(&state.cx, tcx, false, timing.transition);
                    }
                    if (state.last.cy - tcy).abs() > f64::EPSILON {
                        animate_or_jump(&state.cy, tcy, false, timing.transition);
                    }
                    if (state.last.r - tr).abs() > f64::EPSILON {
                        animate_or_jump(&state.r, tr, false, timing.geometry_transition);
                    }
                }
                state.last = CircleTarget {
                    cx: tcx,
                    cy: tcy,
                    r: tr,
                };
            },
        ));

        rsx! {
            circle {
                "data-slot": data_slot,
                cx: "{init_cx}",
                cy: "{init_cy}",
                r: "{init_r}",
                fill: "{fill}",
                stroke: "{stroke}",
                "stroke-width": "{stroke_width}",
                style: "{init_style}",
                onmounted: move |event| {
                    let Some((el, svg)) = mounted_svg(&event) else {
                        return;
                    };
                    let timing = *motion.peek();
                    let t = *target_cell.peek();
                    let start_r = if timing.quiet { t.r } else { initial_r.unwrap_or(t.r) };
                    let start_op = if timing.quiet { 1.0 } else { 0.0 };
                    let cx_lane = {
                        let el = el.clone();
                        LiveLane::new(t.cx, move |v| el.attr("cx", &format_coord(v)))
                    };
                    let cy_lane = {
                        let el = el.clone();
                        LiveLane::new(t.cy, move |v| el.attr("cy", &format_coord(v)))
                    };
                    let r_lane = {
                        let el = el.clone();
                        LiveLane::new(start_r, move |v| el.attr("r", &format_coord(v.max(0.0))))
                    };
                    let op_lane = {
                        let svg = svg.clone();
                        LiveLane::new(start_op, move |v| {
                            set_svg_prop(&svg, "opacity", &format_coord(v.clamp(0.0, 1.0)));
                        })
                    };
                    let scale_lane = initial_scale.map(|s0| {
                        let svg = svg.clone();
                        LiveLane::new(if timing.quiet { 1.0 } else { s0 }, move |v| {
                            set_scale_transform(&svg, v);
                        })
                    });
                    el.attr("cx", &format_coord(t.cx));
                    el.attr("cy", &format_coord(t.cy));
                    el.attr("r", &format_coord(start_r));
                    if use_scale_box {
                        set_svg_prop(&svg, "transform-box", "fill-box");
                        set_svg_prop(&svg, "transform-origin", "50% 50%");
                    }
                    set_svg_prop(&svg, "opacity", &format_coord(start_op));
                    if timing.quiet {
                        if use_scale_box {
                            set_svg_prop(&svg, "transform", "");
                        }
                    } else {
                        op_lane.to(1.0, timing.transition.native(), || {});
                        if initial_r.is_some() {
                            r_lane.to(t.r, timing.geometry_transition, || {});
                        }
                        if let (Some(s0), Some(lane)) = (initial_scale, scale_lane.as_ref()) {
                            set_scale_transform(&svg, s0);
                            let svg_done = svg.clone();
                            lane.to(1.0, timing.transition, move || {
                                set_svg_prop(&svg_done, "transform", "");
                            });
                        }
                    }
                    state_cell.set(Some(CircleState {
                        svg,
                        cx: cx_lane,
                        cy: cy_lane,
                        r: r_lane,
                        opacity: op_lane,
                        scale: scale_lane,
                        last: t,
                    }));
                },
                onpointerenter: move |e| {
                    if let Some(handler) = onpointerenter {
                        handler.call(e);
                    }
                },
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (initial_scale, initial_r);
        let resting = group_style(use_scale_box, 1.0, None);
        rsx! {
            circle {
                "data-slot": data_slot,
                cx: "{format_coord(cx)}",
                cy: "{format_coord(cy)}",
                r: "{format_coord(r)}",
                fill: "{fill}",
                stroke: "{stroke}",
                "stroke-width": "{stroke_width}",
                style: "{resting}",
                onpointerenter: move |e| {
                    if let Some(handler) = onpointerenter {
                        handler.call(e);
                    }
                },
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Copy, PartialEq)]
struct LineTarget {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

#[cfg(target_arch = "wasm32")]
struct LineState {
    x1: LiveLane,
    x2: LiveLane,
    y1: LiveLane,
    y2: LiveLane,
    opacity: LiveLane,
    last: LineTarget,
}

/// Animated SVG crosshair `<line class="v-chart-crosshair">`.
#[component]
pub(crate) fn AnimatedChartLine(x1: f64, x2: f64, y1: f64, y2: f64) -> Element {
    #[cfg(target_arch = "wasm32")]
    {
        let motion = use_chart_motion();
        let target = LineTarget {
            x1: clean_zero(x1),
            x2: clean_zero(x2),
            y1: clean_zero(y1),
            y2: clean_zero(y2),
        };
        let mut target_cell = use_hook(|| CopyValue::new(target));
        target_cell.set(target);
        let mut state_cell = use_hook(|| CopyValue::new(None::<LineState>));
        let (ix1, ix2, iy1, iy2, istyle) = use_hook(|| {
            let quiet = motion.peek().quiet;
            (
                format_coord(target.x1),
                format_coord(target.x2),
                format_coord(target.y1),
                format_coord(target.y2),
                if quiet { "opacity: 1" } else { "opacity: 0" },
            )
        });

        use_effect(use_reactive(
            (&target.x1, &target.x2, &target.y1, &target.y2),
            move |(tx1, tx2, ty1, ty2)| {
                let timing = motion();
                let mut guard = state_cell.write_unchecked();
                let Some(state) = guard.as_mut() else {
                    return;
                };
                if timing.quiet {
                    state.x1.jump(tx1);
                    state.x2.jump(tx2);
                    state.y1.jump(ty1);
                    state.y2.jump(ty2);
                    state.opacity.jump(1.0);
                } else {
                    if (state.last.x1 - tx1).abs() > f64::EPSILON {
                        animate_or_jump(&state.x1, tx1, false, timing.transition);
                    }
                    if (state.last.x2 - tx2).abs() > f64::EPSILON {
                        animate_or_jump(&state.x2, tx2, false, timing.transition);
                    }
                    if (state.last.y1 - ty1).abs() > f64::EPSILON {
                        animate_or_jump(&state.y1, ty1, false, timing.transition);
                    }
                    if (state.last.y2 - ty2).abs() > f64::EPSILON {
                        animate_or_jump(&state.y2, ty2, false, timing.transition);
                    }
                }
                state.last = LineTarget {
                    x1: tx1,
                    x2: tx2,
                    y1: ty1,
                    y2: ty2,
                };
            },
        ));

        rsx! {
            line {
                class: "v-chart-crosshair",
                x1: "{ix1}",
                x2: "{ix2}",
                y1: "{iy1}",
                y2: "{iy2}",
                style: "{istyle}",
                onmounted: move |event| {
                    let Some((el, svg)) = mounted_svg(&event) else {
                        return;
                    };
                    let timing = *motion.peek();
                    let t = *target_cell.peek();
                    let x1_lane = {
                        let el = el.clone();
                        LiveLane::new(t.x1, move |v| el.attr("x1", &format_coord(v)))
                    };
                    let x2_lane = {
                        let el = el.clone();
                        LiveLane::new(t.x2, move |v| el.attr("x2", &format_coord(v)))
                    };
                    let y1_lane = {
                        let el = el.clone();
                        LiveLane::new(t.y1, move |v| el.attr("y1", &format_coord(v)))
                    };
                    let y2_lane = {
                        let el = el.clone();
                        LiveLane::new(t.y2, move |v| el.attr("y2", &format_coord(v)))
                    };
                    let op_lane = {
                        let svg = svg.clone();
                        LiveLane::new(if timing.quiet { 1.0 } else { 0.0 }, move |v| {
                            set_svg_prop(&svg, "opacity", &format_coord(v.clamp(0.0, 1.0)));
                        })
                    };
                    if timing.quiet {
                        set_svg_prop(&svg, "opacity", "1");
                    } else {
                        set_svg_prop(&svg, "opacity", "0");
                        op_lane.to(1.0, timing.transition.native(), || {});
                    }
                    state_cell.set(Some(LineState {
                        x1: x1_lane,
                        x2: x2_lane,
                        y1: y1_lane,
                        y2: y2_lane,
                        opacity: op_lane,
                        last: t,
                    }));
                },
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        rsx! {
            line {
                class: "v-chart-crosshair",
                x1: "{format_coord(x1)}",
                x2: "{format_coord(x2)}",
                y1: "{format_coord(y1)}",
                y2: "{format_coord(y2)}",
                style: "opacity: 1",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blends_compatible_line_arc_and_radar_paths_and_preserves_flags() {
        let a = "M10,20L30,40L50,60";
        let b = "M-10,40L50,20L70,80";
        assert!(can_blend_paths(a, b));
        assert_eq!(safe_blend_path(a, b, 0.0), a);
        assert_eq!(safe_blend_path(a, b, 1.0), b);
        assert_eq!(safe_blend_path(a, b, 0.5), "M0,30L40,30L60,70");

        let arc_a = "M100,20A80,80 0 0 1 100,180A80,80 0 0 1 100,20L100,100Z";
        let arc_b = "M100,40A60,60 0 0 1 100,160A60,60 0 0 1 100,40L100,100Z";
        assert!(can_blend_paths(arc_a, arc_b));
        assert_eq!(
            safe_blend_path(arc_a, arc_b, 0.5),
            "M100,30A70,70 0 0 1 100,170A70,70 0 0 1 100,30L100,100Z"
        );

        let radar_a = "M50,10Q60,20 70,30Z";
        let radar_b = "M50,20Q80,40 90,50Z";
        assert_eq!(
            safe_blend_path(radar_a, radar_b, 0.5),
            "M50,15Q70,30 80,40Z"
        );
    }

    #[test]
    fn incompatible_path_templates_snap_to_target() {
        let line = "M0,0L10,10";
        let curve = "M0,0C3,0 7,10 10,10";
        let step = "M0,0H10V10";
        let longer = "M0,0L10,10L20,0";
        assert!(!can_blend_paths(line, curve));
        assert!(!can_blend_paths(line, step));
        assert!(!can_blend_paths(line, longer));
        assert_eq!(safe_blend_path(line, curve, 0.5), curve);
        assert_eq!(safe_blend_path(line, step, 0.5), step);
        assert_eq!(safe_blend_path(line, longer, 0.5), longer);
    }

    #[test]
    fn handles_sign_flips_and_clean_zero() {
        assert_eq!(safe_blend_path("M10,20", "M-5,20", 0.5), "M2.5,20");
        assert_eq!(clean_zero(-0.0), 0.0);
        assert_eq!(clean_zero(f64::NAN), 0.0);
        assert_eq!(clean_zero(f64::INFINITY), 0.0);
        assert_eq!(clean_zero(4.25), 4.25);
    }
}
