//! Shared organic selector glyph used by [`Checkbox`](super::Checkbox), [`RadioGroup`](super::RadioGroup) and `Questionnaire`.

use crate::{
    attributes::style,
    motion::{
        BROWSER, MorphCategory,
        browser::{
            dom::{self, ElementExt, Listener, StyleExt},
            lane::LiveLane,
        },
        shapes, use_behaviour, use_choreography, use_morph,
    },
};
use dioxus::prelude::*;
use std::{f64::consts::PI, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{FocusEvent, KeyboardEvent, KeyboardEventInit, SvgElement};

/// Silhouette of a selection control's indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorShape {
    /// Soft organic wobble.
    #[default]
    Organic,
    /// Rounded squircle.
    Rounded,
    /// True circle.
    Circle,
    /// Soft pebble.
    Pebble,
    /// Leaf silhouette.
    Leaf,
    /// Five-petal flower.
    Flower,
}

impl SelectorShape {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Organic => "organic",
            Self::Rounded => "rounded",
            Self::Circle => "circle",
            Self::Pebble => "pebble",
            Self::Leaf => "leaf",
            Self::Flower => "flower",
        }
    }

    fn morph_shape(self) -> Option<&'static str> {
        match self {
            Self::Organic => None,
            Self::Rounded => Some("squircle"),
            Self::Circle => Some("circle"),
            Self::Pebble => Some("pebble"),
            Self::Leaf => Some("leaf"),
            Self::Flower => Some("flower-5"),
        }
    }

    pub(crate) fn path(self) -> String {
        match self {
            Self::Organic => shapes::contour(|t| {
                let r = 41.0 + 1.1 * (3.0 * t + 0.6).cos();
                (50.0 + r * t.cos(), 50.0 + r * t.sin())
            }),
            Self::Rounded => shapes::contour(|t| {
                let r = 40.0 / (t.cos().abs().powi(5) + t.sin().abs().powi(5)).powf(0.2);
                (50.0 + r * t.cos(), 50.0 + r * t.sin())
            }),
            Self::Circle => shapes::contour(|t| (50.0 + 41.0 * t.cos(), 50.0 + 41.0 * t.sin())),
            Self::Pebble => shapes::find("pebble-soft")
                .map(shapes::Shape::path)
                .unwrap_or_default(),
            Self::Leaf => shapes::contour(|t| {
                let x = 38.0 * t.cos();
                let y = 30.0 * t.sin() * (1.0 + 0.22 * t.cos());
                (50.0 + (x - y) * 0.707, 50.0 + (x + y) * 0.707)
            }),
            Self::Flower => shapes::contour(|t| {
                let r = 37.0 + 5.0 * (5.0 * t - PI / 2.0).cos();
                (50.0 + r * t.cos(), 50.0 + r * t.sin())
            }),
        }
    }
}

/// Accent colour of a selection control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorTone {
    /// Pink.
    #[default]
    Pink,
    /// Blue.
    Blue,
    /// Olive.
    Olive,
    /// Yellow.
    Yellow,
}

impl SelectorTone {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Pink => "pink",
            Self::Blue => "blue",
            Self::Olive => "olive",
            Self::Yellow => "yellow",
        }
    }

    pub(crate) fn var(self) -> &'static str {
        match self {
            Self::Pink => "var(--v-pink)",
            Self::Blue => "var(--v-blue)",
            Self::Olive => "var(--v-olive)",
            Self::Yellow => "var(--v-yellow)",
        }
    }
}

/// Visual size of a selection glyph (numeric sizes clamp to `16..=64` px).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SelectorSize {
    /// 20px glyph.
    Sm,
    /// 28px glyph.
    #[default]
    Default,
    /// 36px glyph.
    Lg,
    /// Explicit pixel size, clamped to `16..=64`.
    Px(f64),
}

impl SelectorSize {
    pub(crate) fn px(self) -> f64 {
        match self {
            Self::Sm => 20.0,
            Self::Default => 28.0,
            Self::Lg => 36.0,
            Self::Px(n) => {
                if n.is_finite() {
                    n.clamp(16.0, 64.0)
                } else {
                    28.0
                }
            }
        }
    }
}

/// Inner mark drawn when a selector is active.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorIndicator {
    /// Check for checkboxes, dot for radios.
    #[default]
    Auto,
    /// Centred circle.
    Dot,
    /// Checkmark stroke.
    Check,
    /// Centred diamond.
    Diamond,
    /// Small flower silhouette.
    Flower,
}

impl SelectorIndicator {
    fn resolved(self, kind: SelectorKind) -> &'static str {
        match self {
            Self::Auto => match kind {
                SelectorKind::Checkbox => "check",
                SelectorKind::Radio => "dot",
            },
            Self::Dot => "dot",
            Self::Check => "check",
            Self::Diamond => "diamond",
            Self::Flower => "flower",
        }
    }
}

/// Whether the selector acts as a checkbox or radio control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum SelectorKind {
    Checkbox,
    Radio,
}

/// Selection state rendered by `SelectorGlyph`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum SelectorState {
    Unchecked,
    Checked,
    Indeterminate,
}

impl SelectorState {
    fn active(self) -> bool {
        !matches!(self, Self::Unchecked)
    }

    fn name(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Checked => "checked",
            Self::Indeterminate => "indeterminate",
        }
    }
}

#[allow(missing_docs)]
pub fn selector_styles(tone: SelectorTone, size: SelectorSize) -> [Attribute; 2] {
    [
        style("--selector-accent", tone.var()),
        style("--selector-size", format!("{}px", size.px())),
    ]
}

struct MarkLanes {
    opacity: LiveLane,
    scale: LiveLane,
}

/// Shared silhouette and mark renderer for checkbox and radio controls.
#[component]
#[allow(missing_docs)]
pub fn SelectorGlyph(
    shape: SelectorShape,
    tone: SelectorTone,
    state: SelectorState,
    kind: SelectorKind,
    disabled: bool,
    indicator: SelectorIndicator,
    show_indicator: bool,
) -> Element {
    let choreography = use_choreography();
    let morph = use_morph(MorphCategory::Controls);
    let forward = use_behaviour(move |node| -> Option<Vec<Listener>> {
        let el: web_sys::Element = node.clone().into();
        let owner = el.within(r#"[role="checkbox"], [role="radio"], label"#)?;
        let mut listeners = Vec::with_capacity(4);
        for name in ["keydown", "keyup"] {
            let target = node.clone();
            listeners.push(dom::listen(&owner, name, move |event: KeyboardEvent| {
                let key = event.key();
                if key == " " || key == "Enter" {
                    let init = KeyboardEventInit::new();
                    init.set_key(&key);
                    if let Ok(copy) = KeyboardEvent::new_with_keyboard_event_init_dict(name, &init)
                    {
                        let _ = target.dispatch_event(&copy);
                    }
                }
            }));
        }
        for name in ["focusin", "focusout"] {
            let target = node.clone();
            listeners.push(dom::listen(&owner, name, move |_: FocusEvent| {
                if let Ok(copy) = FocusEvent::new(name) {
                    let _ = target.dispatch_event(&copy);
                }
            }));
        }
        Some(listeners)
    });

    let active = state.active();
    let show_mark = active && show_indicator;
    let mark = indicator.resolved(kind);
    let stroke_width = if active && !show_indicator {
        "2.5"
    } else if active {
        "1.25"
    } else {
        "1.5"
    };
    let fill = if disabled {
        "var(--v-disabled-face)"
    } else if active {
        tone.var()
    } else {
        "var(--v-canvas)"
    };
    let ink = if disabled {
        "var(--v-disabled-ink)"
    } else {
        "var(--v-on-accent)"
    };
    let stroke = if disabled {
        "var(--v-disabled-edge)"
    } else if active {
        ink
    } else {
        "var(--v-text-2)"
    };

    // Keep the mark mounted while it fades out, matching AnimatePresence(initial={false}).
    let mut rendered_mark = use_signal(|| show_mark);
    let last_state = use_signal(|| state);
    let mut mark_lanes = use_signal(|| None::<Rc<MarkLanes>>);
    let mut settled = use_hook(|| CopyValue::new(false));

    use_effect(use_reactive(
        (&show_mark, &state),
        move |(show_mark, state)| {
            if show_mark {
                crate::hooks::set_if_changed(last_state, state);
                crate::hooks::set_if_changed(rendered_mark, true);
            }
        },
    ));

    let finish_exit = use_callback(move |()| {
        rendered_mark.set(false);
    });

    let mount_mark = use_behaviour(move |el| {
        let svg_g = el.dyn_ref::<SvgElement>().cloned()?;
        let timing = *choreography.peek();
        let animate_in = !timing.quiet && *settled.peek();
        let start_opacity = if animate_in { 0.0 } else { 1.0 };
        let start_scale = if animate_in { 0.55 } else { 1.0 };
        let apply_opacity = {
            let g = svg_g.clone();
            move |o: f64| g.style_to("opacity", &o.to_string())
        };
        let apply_scale = {
            let g = svg_g.clone();
            move |s: f64| {
                g.style_to(
                    "transform",
                    &if (s - 1.0).abs() < 1e-6 {
                        "none".to_string()
                    } else {
                        format!("scale({s})")
                    },
                )
            }
        };
        apply_opacity(start_opacity);
        apply_scale(start_scale);
        let opacity = LiveLane::new(start_opacity, apply_opacity);
        let scale = LiveLane::new(start_scale, apply_scale);
        if animate_in {
            opacity.to(1.0, timing.transition.native(), || {});
            scale.to(1.0, timing.transition, || {});
        }
        let lanes = Rc::new(MarkLanes { opacity, scale });
        mark_lanes.set(Some(lanes.clone()));
        struct Guard(Rc<MarkLanes>, Signal<Option<Rc<MarkLanes>>>);
        impl Drop for Guard {
            fn drop(&mut self) {
                self.0.opacity.stop();
                self.0.scale.stop();
                let _ = self.1.try_write().map(|mut slot| *slot = None);
            }
        }
        Some(Guard(lanes, mark_lanes))
    });

    let timing = choreography();
    let quiet = timing.quiet;

    use_effect(use_reactive(
        (&show_mark, &timing),
        move |(show_mark, timing)| {
            settled.set(true);
            let Some(lanes) = mark_lanes() else {
                if !show_mark && *rendered_mark.peek() {
                    rendered_mark.set(false);
                }
                return;
            };
            if show_mark {
                if timing.quiet {
                    lanes.opacity.jump(1.0);
                    lanes.scale.jump(1.0);
                } else {
                    lanes.opacity.to(1.0, timing.transition.native(), || {});
                    lanes.scale.to(1.0, timing.transition, || {});
                }
            } else if timing.quiet {
                lanes.opacity.jump(0.0);
                finish_exit.call(());
            } else {
                lanes.opacity.to(0.0, timing.transition.native(), move || {
                    finish_exit.call(())
                });
                lanes.scale.to(0.55, timing.transition, || {});
            }
        },
    ));

    let shape_path = shape.path();
    let flower_path = (mark == "flower").then(|| SelectorShape::Flower.path());
    let draw_state = if show_mark { state } else { last_state() };
    let surface_style = format!(
        "position:absolute;width:calc(var(--selector-size,28px) - 4px);height:calc(var(--selector-size,28px) - 4px);border-radius:48% 52% 50% 50%;--mfill:{fill};--mstroke:{stroke}"
    );
    let initial_mark_style = if BROWSER {
        "transform-origin:50% 50%;transform-box:fill-box"
    } else {
        "transform-origin:50% 50%;transform-box:fill-box;opacity:1;transform:none"
    };

    rsx! {
        span {
            "data-slot": "selector-glyph",
            "data-selector-shape": shape.name(),
            "data-selector-tone": tone.name(),
            "data-selector-indicator": if show_indicator { mark } else { "none" },
            "data-state": state.name(),
            "data-motion-quiet": quiet.then_some("true"),
            aria_hidden: "true",
            style: "display:inline-grid;position:relative;place-items:center;width:var(--selector-size,28px);height:var(--selector-size,28px);flex-shrink:0",
            span {
                "data-slot": "selector-surface-host",
                "data-morph": "both",
                "data-tier": "tile",
                "data-shape": shape.morph_shape(),
                "data-depth": if shape == SelectorShape::Organic { "0.018" } else { "0" },
                "data-lobes": if shape == SelectorShape::Organic { "3" } else { "0" },
                "data-asym": ".1",
                "data-sw": stroke_width,
                "data-motion": (quiet || disabled).then_some("off"),
                aria_disabled: disabled.then_some("true"),
                style: "{surface_style}",
                onmounted: move |event: MountedEvent| {
                    morph.call(event.clone());
                    forward.call(event);
                },
            }
            svg {
                "data-slot": "selector-drawing",
                "aria-hidden": "true",
                "focusable": "false",
                view_box: "0 0 100 100",
                width: "100%",
                height: "100%",
                style: "display:block;overflow:visible;flex-shrink:0",
                path {
                    "data-slot": "selector-surface",
                    d: "{shape_path}",
                    fill: "{fill}",
                    stroke: "{stroke}",
                    stroke_width: "{stroke_width}",
                    "vector-effect": "non-scaling-stroke",
                    style: "transform-box:fill-box;transform-origin:50% 50%",
                }
                if rendered_mark() {
                    g {
                        "data-slot": "selector-mark",
                        style: "{initial_mark_style}",
                        onmounted: mount_mark,
                        if draw_state == SelectorState::Indeterminate {
                            path {
                                d: "M32 50H68",
                                stroke: "{ink}",
                                stroke_width: "9",
                                stroke_linecap: "round",
                            }
                        } else if mark == "check" {
                            path {
                                d: "M28 50 43 65 73 35",
                                fill: "none",
                                stroke: "{ink}",
                                stroke_width: "8",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                            }
                        } else if mark == "diamond" {
                            path { d: "M50 29 71 50 50 71 29 50Z", fill: "{ink}" }
                        } else if let Some(flower) = flower_path {
                            path { d: "{flower}", transform: "translate(28 28) scale(.44)", fill: "{ink}" }
                        } else {
                            circle { cx: "50", cy: "50", r: "13", fill: "{ink}" }
                        }
                    }
                }
            }
        }
    }
}
