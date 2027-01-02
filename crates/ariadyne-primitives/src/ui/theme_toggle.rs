//! Controlled light/dark theme switch with a morphing sun/moon icon.
//!
//! Exports [`ThemeToggle`], [`ThemeMode`], [`apply_theme`], [`ThemeChangeDetails`],
//! [`ThemeRevealOrigin`], and [`ThemeRevealOptions`]. The application owns persistence and the
//! theme scope.

use super::{Button, ButtonSize, ButtonVariant};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{
        BROWSER,
        animation::Transition,
        browser::{
            dom::{self, ElementExt},
            lane::LiveLane,
        },
        theme_transition::remember_theme_origin,
        use_choreography,
    },
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, HtmlElement, SvgElement};

pub use crate::motion::theme_transition::{
    ThemeChangeDetails, ThemeMode, ThemeRevealOptions, ThemeRevealOrigin, apply_theme,
};

const SUN: &str = "M12 5C15.866 5 19 8.134 19 12C19 15.866 15.866 19 12 19C8.134 19 5 15.866 5 12C5 8.134 8.134 5 12 5Z";
const MOON: &str = "M18.9 15.2C17.2 19.3 12.9 21.2 8.8 19.4C4.7 17.6 2.7 13 4.4 8.8C5.4 6.2 7.7 4.3 10.4 3.8C8.1 10.4 12.3 16.8 18.9 15.2Z";

const SUN_POINTS: [f64; 26] = [
    12.0, 5.0, 15.866, 5.0, 19.0, 8.134, 19.0, 12.0, 19.0, 15.866, 15.866, 19.0, 12.0, 19.0, 8.134,
    19.0, 5.0, 15.866, 5.0, 12.0, 5.0, 8.134, 8.134, 5.0, 12.0, 5.0,
];
const MOON_POINTS: [f64; 26] = [
    18.9, 15.2, 17.2, 19.3, 12.9, 21.2, 8.8, 19.4, 4.7, 17.6, 2.7, 13.0, 4.4, 8.8, 5.4, 6.2, 7.7,
    4.3, 10.4, 3.8, 8.1, 10.4, 12.3, 16.8, 18.9, 15.2,
];

/// Motion's default ease-out curve for duration-based transitions without an explicit `ease`.
const EASE_OUT: [f64; 4] = [0.0, 0.0, 0.58, 1.0];

fn fmt_num(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    let clean = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{clean:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn fmt_ray(value: f64) -> String {
    let clamped = value.clamp(0.0, 1.0);
    if clamped == 0.0 {
        return "0".to_string();
    }
    if clamped == 1.0 {
        return "1".to_string();
    }
    let text = format!("{clamped:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Linearly interpolates the 4-cubic sun and moon contours at `progress` (`0` = sun, `1` = moon).
pub(crate) fn interpolate_icon_path(progress: f64) -> String {
    let p = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if p <= 0.0 {
        return SUN.to_string();
    }
    if p >= 1.0 {
        return MOON.to_string();
    }
    let mut coords = [0.0_f64; 26];
    for (slot, (a, b)) in coords
        .iter_mut()
        .zip(SUN_POINTS.iter().zip(MOON_POINTS.iter()))
    {
        *slot = a + (b - a) * p;
    }
    let mut path = format!("M{} {}", fmt_num(coords[0]), fmt_num(coords[1]));
    let mut i = 2;
    while i < coords.len() {
        path.push_str(&format!(
            "C{} {} {} {} {} {}",
            fmt_num(coords[i]),
            fmt_num(coords[i + 1]),
            fmt_num(coords[i + 2]),
            fmt_num(coords[i + 3]),
            fmt_num(coords[i + 4]),
            fmt_num(coords[i + 5]),
        ));
        i += 6;
    }
    path.push('Z');
    path
}

fn apply_rotation(el: &SvgElement, deg: f64) {
    let style = el.style();
    if deg == 0.0 {
        dom::set_style_prop(&style, "transform", "none");
    } else {
        dom::set_style_prop(&style, "transform", &format!("rotate({deg}deg)"));
    }
}

fn apply_body(el: &SvgElement, progress: f64) {
    el.attr("d", &interpolate_icon_path(progress));
    apply_rotation(el, -12.0 * progress);
}

fn apply_ray(el: &SvgElement, progress: f64) {
    let p = progress.clamp(0.0, 1.0);
    let formatted = fmt_ray(p);
    dom::set_style_prop(&el.style(), "opacity", &formatted);
    el.attr("stroke-dasharray", &format!("{formatted} 1"));
    el.attr("stroke-dashoffset", "0");
}

struct IconLanes {
    g: Option<(SvgElement, LiveLane)>,
    body: Option<(SvgElement, LiveLane)>,
    rays: [Option<(SvgElement, LiveLane)>; 8],
}

impl Default for IconLanes {
    fn default() -> Self {
        Self {
            g: None,
            body: None,
            rays: std::array::from_fn(|_| None),
        }
    }
}

/// Controlled theme switch: the application owns persistence and the theme scope.
///
/// The `onclick` handler runs before `on_mode_change`; calling `prevent_default` suppresses the
/// mode toggle.
#[component]
pub fn ThemeToggle(
    /// Current light or dark theme mode.
    mode: ReadSignal<ThemeMode>,
    /// Called with the next mode and varied reveal origin when toggled.
    on_mode_change: EventHandler<(ThemeMode, Option<ThemeChangeDetails>)>,
    /// Whether to show the text label beside the icon.
    #[props(default = true)]
    show_label: bool,
    /// Optional custom label content. Defaults to `"Light"` or `"Dark"`.
    label: Option<Element>,
    /// Keep a label on desktop and collapse to the 44px icon target on small screens.
    #[props(default)]
    responsive: bool,
    /// Disables the underlying switch button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Optional click handler run before toggling the mode.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let current = mode();
    let dark = current == ThemeMode::Dark;
    // Capture the first-render state so Dioxus renders exact SSR/initial markup without
    // clobbering the live animated SVG attributes/styles when `mode` changes later.
    let initial_dark = use_hook(|| dark);

    let mut host = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let mut g_el = use_signal(|| None::<SvgElement>);
    let mut body_el = use_signal(|| None::<SvgElement>);
    let mut ray_els = use_signal(|| std::array::from_fn::<_, 8, _>(|_| None::<SvgElement>));
    let mut lanes = use_hook(|| CopyValue::new(IconLanes::default()));

    let quiet = choreography().quiet;
    let transition = choreography().transition;

    use_effect(use_reactive(
        (&g_el, &body_el, &ray_els, &dark, &quiet, &transition),
        move |(g_sig, body_sig, rays_sig, dark, quiet, transition)| {
            if !BROWSER {
                return;
            }
            let g_target = if dark { 45.0 } else { 0.0 };
            let body_target = if dark { 1.0 } else { 0.0 };
            let ray_target = if dark { 0.0 } else { 1.0 };

            let mut state = lanes.write();
            match g_sig() {
                Some(el) => {
                    let is_new = state.g.as_ref().is_none_or(|(prev, _)| prev != &el);
                    if is_new {
                        let target_el = el.clone();
                        let lane = LiveLane::new(g_target, move |deg| {
                            apply_rotation(&target_el, deg);
                        });
                        let style = el.style();
                        dom::set_style_prop(&style, "transform-box", "fill-box");
                        dom::set_style_prop(&style, "transform-origin", "50% 50%");
                        apply_rotation(&el, g_target);
                        state.g = Some((el, lane));
                    } else if let Some((_, lane)) = state.g.as_ref() {
                        if quiet {
                            lane.jump(g_target);
                        } else {
                            lane.to(g_target, transition, || {});
                        }
                    }
                }
                None => state.g = None,
            }

            match body_sig() {
                Some(el) => {
                    let is_new = state.body.as_ref().is_none_or(|(prev, _)| prev != &el);
                    if is_new {
                        let target_el = el.clone();
                        let lane = LiveLane::new(body_target, move |p| {
                            apply_body(&target_el, p);
                        });
                        let style = el.style();
                        dom::set_style_prop(&style, "transform-box", "fill-box");
                        dom::set_style_prop(&style, "transform-origin", "50% 50%");
                        apply_body(&el, body_target);
                        state.body = Some((el, lane));
                    } else if let Some((_, lane)) = state.body.as_ref() {
                        if quiet {
                            lane.jump(body_target);
                        } else {
                            lane.to(body_target, transition, || {});
                        }
                    }
                }
                None => state.body = None,
            }

            let rays = rays_sig();
            for (i, slot) in rays.into_iter().enumerate() {
                match slot {
                    Some(el) => {
                        let is_new = state.rays[i].as_ref().is_none_or(|(prev, _)| prev != &el);
                        if is_new {
                            let target_el = el.clone();
                            let lane = LiveLane::new(ray_target, move |p| {
                                apply_ray(&target_el, p);
                            });
                            apply_ray(&el, ray_target);
                            state.rays[i] = Some((el, lane));
                        } else if let Some((_, lane)) = state.rays[i].as_ref() {
                            if quiet {
                                lane.jump(ray_target);
                            } else {
                                let ray_transition =
                                    Transition::tween(0.2, EASE_OUT).after(i as f64 * 0.015);
                                lane.to(ray_target, ray_transition, || {});
                            }
                        }
                    }
                    None => state.rays[i] = None,
                }
            }
        },
    ));

    let mount_host = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        host.set(el);
    });
    let mount_g = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .and_then(|el| el.clone().dyn_into::<SvgElement>().ok());
        g_el.set(el);
    });
    let mount_body = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .and_then(|el| el.clone().dyn_into::<SvgElement>().ok());
        body_el.set(el);
    });
    let mount_ray = use_callback(move |(index, event): (usize, MountedEvent)| {
        let el = event
            .data()
            .downcast::<DomElement>()
            .and_then(|el| el.clone().dyn_into::<SvgElement>().ok());
        ray_els.write()[index] = el;
    });

    let base = attributes!(button {
        class: "v-theme-toggle",
        role: "switch",
        "aria-checked": if dark { "true" } else { "false" },
        "aria-label": "Dark appearance",
        title: if dark { "Switch to light theme" } else { "Switch to dark theme" },
        "data-slot": "theme-toggle",
        "data-label": if show_label { "visible" } else { "hidden" },
        "data-responsive": if responsive { "true" } else { "false" },
        "data-morph": "both",
        "data-tier": "pill",
        "data-lobes": "3",
        "data-depth": ".008",
        "data-asym": ".05",
        onmounted: mount_host,
    });

    let handle_click = use_callback(move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event.clone());
        }
        let prevented = !event.default_action_enabled()
            || event
                .data()
                .downcast::<web_sys::MouseEvent>()
                .is_some_and(|e| e.default_prevented());
        if !prevented {
            let details = host.peek().as_ref().map(remember_theme_origin);
            let next = mode.peek().toggled();
            on_mode_change.call((next, details));
        }
    });

    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            disabled,
            onclick: handle_click,
            attributes: merge(vec![base, attributes]),
            svg {
                "data-slot": "theme-toggle-icon",
                view_box: "0 0 24 24",
                width: "22",
                height: "22",
                fill: "none",
                "aria-hidden": "true",
                "focusable": "false",
                g {
                    onmounted: mount_g,
                    style: if initial_dark {
                        "transform:rotate(45deg);transform-box:fill-box;transform-origin:50% 50%"
                    } else {
                        "transform:none;transform-box:fill-box;transform-origin:50% 50%"
                    },
                    for i in 0..8 {
                        path {
                            key: "{i}",
                            d: "M12 1.5V3",
                            transform: "rotate({i * 45} 12 12)",
                            stroke: "currentColor",
                            stroke_width: "1.6",
                            stroke_linecap: "round",
                            "pathLength": "1",
                            style: if initial_dark { "opacity:0" } else { "opacity:1" },
                            stroke_dasharray: if initial_dark { "0 1" } else { "1 1" },
                            stroke_dashoffset: "0",
                            onmounted: move |event: MountedEvent| mount_ray.call((i, event)),
                        }
                    }
                }
                path {
                    onmounted: mount_body,
                    d: if initial_dark { MOON } else { SUN },
                    fill: "currentColor",
                    style: if initial_dark {
                        "transform:rotate(-12deg);transform-box:fill-box;transform-origin:50% 50%"
                    } else {
                        "transform:none;transform-box:fill-box;transform-origin:50% 50%"
                    },
                }
            }
            if show_label {
                span { class: "v-theme-toggle__label",
                    {label.unwrap_or_else(|| rsx! { {if dark { "Dark" } else { "Light" }} })}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_path_interpolates_endpoints_and_midpoint() {
        assert_eq!(interpolate_icon_path(0.0), SUN);
        assert_eq!(interpolate_icon_path(-1.0), SUN);
        assert_eq!(interpolate_icon_path(1.0), MOON);
        assert_eq!(interpolate_icon_path(2.0), MOON);
        assert_eq!(interpolate_icon_path(f64::NAN), SUN);

        let mid = interpolate_icon_path(0.5);
        assert_eq!(mid.matches('C').count(), 4);
        assert!(mid.starts_with("M15.45 10.1C"));
        assert!(mid.ends_with("15.45 10.1Z"));
    }
}
