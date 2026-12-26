//! Sculpted status field that shifts contour and pigment as an agent thinks, works, waits, or finishes.

use crate::attributes::merge;
use crate::motion::{
    BROWSER, animation,
    choreography::{Choreography, ease},
    shapes, use_choreography,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{dom, frame, lane::LiveLane};
#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
#[cfg(target_arch = "wasm32")]
use web_sys::{
    Element as WebElement, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit,
};

static NEXT_AGENT_STATE_ID: AtomicUsize = AtomicUsize::new(1);

const SILHOUETTE_IDLE: &str = "M90 24C116 17 151 32 153 60C157 84 139 96 124 116C111 135 81 141 59 126C34 113 22 85 32 61C43 36 65 31 90 24Z";
const SILHOUETTE_THINKING: &str = "M90 18C120 27 132 19 148 51C163 78 141 92 135 116C127 146 94 137 68 129C40 123 18 98 30 70C40 48 66 7 90 18Z";
const SILHOUETTE_WORKING: &str = "M90 17C114 11 156 41 151 65C146 85 165 110 134 123C106 140 85 121 61 131C34 140 17 94 30 71C44 47 68 25 90 17Z";
const SILHOUETTE_NEEDS_INPUT: &str = "M90 27C121 20 147 29 145 61C143 82 162 111 134 125C108 138 91 114 65 127C35 140 28 101 31 76C34 48 62 33 90 27Z";
const SILHOUETTE_COMPLETE: &str = "M90 24C118 24 145 36 150 63C155 91 134 116 112 125C87 137 63 128 47 113C29 95 25 69 40 47C53 28 66 24 90 24Z";
const SILHOUETTE_ERROR: &str = "M90 30C113 7 131 35 147 54C167 77 135 93 139 117C142 142 105 128 83 132C55 139 18 117 28 89C37 65 60 40 90 30Z";

const FOLD_DURATION_MS: f64 = 10_000.0;
const FOLD_ROTATE_KEYS: &[f64] = &[0.0, 12.0, -6.0, 0.0];
const FOLD_X_KEYS: &[f64] = &[0.0, 5.0, -3.0, 0.0];

/// Current phase communicated by an [`AgentState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentStatus {
    /// Waiting for the next prompt or action.
    #[default]
    Idle,
    /// Planning or synthesizing context before acting.
    Thinking,
    /// Actively executing a step.
    Working,
    /// Paused until the user answers or confirms.
    NeedsInput,
    /// Finished cleanly and ready to review.
    Complete,
    /// Interrupted and needing attention or retry.
    Error,
}

impl AgentStatus {
    /// Every status variant in upstream display order.
    pub const ALL: &[Self] = &[
        Self::Idle,
        Self::Thinking,
        Self::Working,
        Self::NeedsInput,
        Self::Complete,
        Self::Error,
    ];

    /// Value emitted on `data-status`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Thinking => "thinking",
            Self::Working => "working",
            Self::NeedsInput => "needs-input",
            Self::Complete => "complete",
            Self::Error => "error",
        }
    }

    /// Default visible label when callers omit `label`.
    pub const fn default_label(self) -> &'static str {
        match self {
            Self::Idle => "Ready when you are",
            Self::Thinking => "Thinking",
            Self::Working => "Working",
            Self::NeedsInput => "Your decision",
            Self::Complete => "Complete",
            Self::Error => "Needs attention",
        }
    }

    /// Equal-topology cubic contour path for this status.
    const fn silhouette(self) -> &'static str {
        match self {
            Self::Idle => SILHOUETTE_IDLE,
            Self::Thinking => SILHOUETTE_THINKING,
            Self::Working => SILHOUETTE_WORKING,
            Self::NeedsInput => SILHOUETTE_NEEDS_INPUT,
            Self::Complete => SILHOUETTE_COMPLETE,
            Self::Error => SILHOUETTE_ERROR,
        }
    }

    /// Whether this status breathes continuously when motion is allowed and visible.
    const fn is_active(self) -> bool {
        matches!(self, Self::Thinking | Self::Working)
    }

    /// Cycle duration in milliseconds for active status silhouettes.
    #[cfg(target_arch = "wasm32")]
    const fn cycle_duration_ms(self) -> f64 {
        match self {
            Self::Working => 5_000.0,
            _ => 7_000.0,
        }
    }

    /// Opposite contour paired with an active status during breathing cycles.
    #[cfg(target_arch = "wasm32")]
    const fn alternate_silhouette(self) -> &'static str {
        match self {
            Self::Thinking => SILHOUETTE_WORKING,
            _ => SILHOUETTE_THINKING,
        }
    }
}

/// Visual size preset for an [`AgentState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentStateSize {
    /// Compact inline indicator beside a task row.
    Sm,
    /// Balanced layout inside a conversation or panel.
    #[default]
    Md,
    /// Centered hero indicator for empty or waiting views.
    Lg,
}

impl AgentStateSize {
    /// Every size preset.
    pub const ALL: &[Self] = &[Self::Sm, Self::Md, Self::Lg];

    /// Value emitted on `data-size`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Samples evenly spaced keyframes using Motion's per-segment `easeInOut` curve.
fn sample_keyframes(values: &[f64], progress: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    if values.len() == 1 || progress <= 0.0 {
        return values[0];
    }
    if progress >= 1.0 {
        return values[values.len() - 1];
    }
    let segments = (values.len() - 1) as f64;
    let scaled = progress * segments;
    let index = (scaled.floor() as usize).min(values.len() - 2);
    let local = scaled - index as f64;
    let eased = animation::bezier(ease::IN_OUT, local);
    values[index] + (values[index + 1] - values[index]) * eased
}

/// Computes the blended contour path at `elapsed_ms` within an infinite `[contour, alternate, contour]` cycle.
#[cfg_attr(
    not(any(target_arch = "wasm32", test)),
    expect(
        dead_code,
        reason = "used by browser animation loop and native unit tests"
    )
)]
fn sample_path_cycle(contour: &str, alternate: &str, elapsed_ms: f64, duration_ms: f64) -> String {
    if duration_ms <= 0.0 {
        return contour.to_string();
    }
    let progress = (elapsed_ms.max(0.0) % duration_ms) / duration_ms;
    let mix = sample_keyframes(&[0.0, 1.0, 0.0], progress);
    if mix <= 0.0 {
        contour.to_string()
    } else if mix >= 1.0 {
        alternate.to_string()
    } else {
        shapes::blend(contour, alternate, mix)
    }
}

/// Computes the inner fold `(x_px, rotate_deg)` at `elapsed_ms` within the 10s loop.
#[cfg_attr(
    not(any(target_arch = "wasm32", test)),
    expect(
        dead_code,
        reason = "used by browser animation loop and native unit tests"
    )
)]
fn sample_fold_cycle(elapsed_ms: f64) -> (f64, f64) {
    let progress = (elapsed_ms.max(0.0) % FOLD_DURATION_MS) / FOLD_DURATION_MS;
    (
        sample_keyframes(FOLD_X_KEYS, progress),
        sample_keyframes(FOLD_ROTATE_KEYS, progress),
    )
}

/// Formats the fold group's CSS transform, returning `"none"` at rest.
#[cfg_attr(
    not(any(target_arch = "wasm32", test)),
    expect(
        dead_code,
        reason = "used by browser animation loop and native unit tests"
    )
)]
fn format_fold_transform(x: f64, rotate: f64) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    if x.abs() >= 1e-6 {
        let _ = write!(out, "translateX({x}px)");
    }
    if rotate.abs() >= 1e-6 {
        if !out.is_empty() {
            out.push(' ');
        }
        let _ = write!(out, "rotate({rotate}deg)");
    }
    if out.is_empty() {
        out.push_str("none");
    }
    out
}

#[cfg(target_arch = "wasm32")]
struct ViewObserver {
    observer: IntersectionObserver,
    _closure: Closure<dyn FnMut(js_sys::Array)>,
}

#[cfg(target_arch = "wasm32")]
impl ViewObserver {
    fn new(
        target: &WebElement,
        margin: &str,
        mut on_change: impl FnMut(bool) + 'static,
    ) -> Option<Self> {
        let closure = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
            if let Some(entry) = entries
                .iter()
                .last()
                .and_then(|item| item.dyn_into::<IntersectionObserverEntry>().ok())
            {
                on_change(entry.is_intersecting());
            }
        });
        let options = IntersectionObserverInit::new();
        options.set_root_margin(margin);
        options.set_threshold(&JsValue::from_f64(0.0));
        let observer =
            IntersectionObserver::new_with_options(closure.as_ref().unchecked_ref(), &options)
                .ok()?;
        observer.observe(target);
        Some(Self {
            observer,
            _closure: closure,
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for ViewObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

#[cfg(target_arch = "wasm32")]
struct ShownState {
    d: String,
    x: f64,
    rotate: f64,
}

#[cfg(target_arch = "wasm32")]
struct SvgTargets {
    clip_path: WebElement,
    body_path: WebElement,
    rim_path: WebElement,
    fold_group: web_sys::SvgElement,
}

#[cfg(target_arch = "wasm32")]
impl SvgTargets {
    fn find(root: &HtmlElement) -> Option<Self> {
        let svg = root.query_selector("svg.v-agent-state__field").ok()??;
        let clip_path = svg.query_selector("clipPath > path").ok()??;
        let top_paths = svg.query_selector_all(":scope > path").ok()?;
        let body_path = top_paths.get(0)?.dyn_into::<WebElement>().ok()?;
        let rim_path = top_paths.get(1)?.dyn_into::<WebElement>().ok()?;
        let fold_group = svg
            .query_selector(":scope > g > g")
            .ok()??
            .dyn_into::<web_sys::SvgElement>()
            .ok()?;
        Some(Self {
            clip_path,
            body_path,
            rim_path,
            fold_group,
        })
    }

    fn apply_path(&self, d: &str) {
        let _ = self.clip_path.set_attribute("d", d);
        let _ = self.body_path.set_attribute("d", d);
        let _ = self.rim_path.set_attribute("d", d);
    }

    fn apply_fold(&self, x: f64, rotate: f64) {
        let style = self.fold_group.style();
        let _ = style.set_property("transform", &format_fold_transform(x, rotate));
    }
}

#[cfg(target_arch = "wasm32")]
enum AnimationDriver {
    Active(
        #[expect(dead_code, reason = "keeps the frame ticker alive until dropped")] frame::Ticker,
    ),
    Settling(
        #[expect(
            dead_code,
            reason = "keeps the spring lanes alive until settled or dropped"
        )]
        Vec<LiveLane>,
    ),
    Idle,
}

#[cfg(target_arch = "wasm32")]
fn drive_svg(
    root: &HtmlElement,
    status: AgentStatus,
    active: bool,
    visible: bool,
    in_view: bool,
    choreography: Choreography,
    shown: &Rc<RefCell<ShownState>>,
) -> AnimationDriver {
    let Some(targets) = SvgTargets::find(root) else {
        return AnimationDriver::Idle;
    };
    let contour = status.silhouette();
    if active {
        let targets = Rc::new(targets);
        let shown = shown.clone();
        let alternate = status.alternate_silhouette();
        let duration_ms = status.cycle_duration_ms();
        let ticker = frame::repeat(move |elapsed| {
            let d = sample_path_cycle(contour, alternate, elapsed, duration_ms);
            let (x, rotate) = sample_fold_cycle(elapsed);
            targets.apply_path(&d);
            targets.apply_fold(x, rotate);
            let mut state = shown.borrow_mut();
            state.d = d;
            state.x = x;
            state.rotate = rotate;
        });
        return AnimationDriver::Active(ticker);
    }

    let (from_d, from_x, from_rotate) = {
        let state = shown.borrow();
        (state.d.clone(), state.x, state.rotate)
    };
    if choreography.quiet || !visible || !in_view {
        targets.apply_path(contour);
        targets.apply_fold(0.0, 0.0);
        let mut state = shown.borrow_mut();
        state.d = contour.to_string();
        state.x = 0.0;
        state.rotate = 0.0;
        return AnimationDriver::Idle;
    }

    let mut lanes = Vec::new();
    let targets = Rc::new(targets);
    if from_d != contour {
        let targets_d = targets.clone();
        let shown_d = shown.clone();
        let target_d = contour.to_string();
        let lane = LiveLane::new(0.0, move |percent| {
            let d = if percent >= 100.0 {
                target_d.clone()
            } else {
                shapes::blend(&from_d, &target_d, percent / 100.0)
            };
            targets_d.apply_path(&d);
            shown_d.borrow_mut().d = d;
        });
        lane.to(100.0, choreography.transition, || {});
        lanes.push(lane);
    } else {
        targets.apply_path(contour);
    }

    if from_x.abs() >= 1e-6 {
        let targets_x = targets.clone();
        let shown_x = shown.clone();
        let lane = LiveLane::new(from_x, move |x| {
            let rotate = {
                let mut state = shown_x.borrow_mut();
                state.x = x;
                state.rotate
            };
            targets_x.apply_fold(x, rotate);
        });
        lane.to(0.0, choreography.transition, || {});
        lanes.push(lane);
    }

    if from_rotate.abs() >= 1e-6 {
        let targets_r = targets.clone();
        let shown_r = shown.clone();
        let lane = LiveLane::new(from_rotate, move |rotate| {
            let x = {
                let mut state = shown_r.borrow_mut();
                state.rotate = rotate;
                state.x
            };
            targets_r.apply_fold(x, rotate);
        });
        lane.to(0.0, choreography.transition, || {});
        lanes.push(lane);
    }

    if from_x.abs() < 1e-6 && from_rotate.abs() < 1e-6 {
        targets.apply_fold(0.0, 0.0);
    }

    if lanes.is_empty() {
        AnimationDriver::Idle
    } else {
        AnimationDriver::Settling(lanes)
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct AnimationDriver;

#[cfg(not(target_arch = "wasm32"))]
struct ViewObserver;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Copy)]
struct ShownState;

#[cfg(not(target_arch = "wasm32"))]
fn drive_svg(
    _root: &(),
    _status: AgentStatus,
    _active: bool,
    _visible: bool,
    _in_view: bool,
    _choreography: Choreography,
    _shown: &ShownState,
) -> AnimationDriver {
    AnimationDriver
}

/// Sculpted live status field that announces changes politely via `role="status"`.
///
/// The upstream `children` prop is intentionally omitted, matching React's `Omit<div, "children">`.
#[component]
pub fn AgentState(
    /// Current agent activity state.
    #[props(default)]
    status: AgentStatus,
    /// Size preset (`sm`, `md`, or `lg`).
    #[props(default)]
    size: AgentStateSize,
    /// Optional status label; defaults to the label for `status` when omitted.
    #[props(into)]
    label: Option<String>,
    /// Optional supporting description. Empty strings are omitted like upstream.
    #[props(into)]
    description: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| {
        format!(
            "agent-state-{}",
            NEXT_AGENT_STATE_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let choreography = use_choreography();
    let mut in_view = use_signal(|| false);
    let mut visible = use_signal(|| {
        #[cfg(target_arch = "wasm32")]
        {
            !dom::hidden()
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            true
        }
    });

    let on_view_change = use_callback(move |next: bool| {
        if *in_view.peek() != next {
            in_view.set(next);
        }
    });
    let on_visible_change = use_callback(move |next: bool| {
        if *visible.peek() != next {
            visible.set(next);
        }
    });

    let mut _visibility_listener = use_hook(|| {
        #[cfg(target_arch = "wasm32")]
        {
            CopyValue::new(dom::document().map(|doc| {
                dom::listen(&doc, "visibilitychange", move |_: web_sys::Event| {
                    on_visible_change.call(!dom::hidden());
                })
            }))
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = on_visible_change;
            CopyValue::new(())
        }
    });

    #[cfg(target_arch = "wasm32")]
    let mut host = use_signal(|| None::<HtmlElement>);
    #[cfg(not(target_arch = "wasm32"))]
    let host = use_signal(|| None::<()>);

    let mut _view_observer = use_hook(|| CopyValue::new(None::<ViewObserver>));
    let mut _driver = use_hook(|| CopyValue::new(None::<AnimationDriver>));

    let first_contour = use_hook(|| status.silhouette());
    #[cfg(target_arch = "wasm32")]
    let shown = use_hook(|| {
        Rc::new(RefCell::new(ShownState {
            d: first_contour.to_string(),
            x: 0.0,
            rotate: 0.0,
        }))
    });
    #[cfg(not(target_arch = "wasm32"))]
    let shown = use_hook(|| ShownState);

    let timing = choreography();
    let active = !timing.quiet && in_view() && visible() && status.is_active();

    use_effect(use_reactive(&status, move |status| {
        let timing = choreography();
        let is_in_view = in_view();
        let is_visible = visible();
        let is_active = !timing.quiet && is_in_view && is_visible && status.is_active();
        _driver.set(None);
        if let Some(el) = host() {
            _driver.set(Some(drive_svg(
                &el, status, is_active, is_visible, is_in_view, timing, &shown,
            )));
        }
    }));

    let mount = use_callback(move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            _view_observer.set(None);
            let el = event
                .data()
                .downcast::<WebElement>()
                .map(|el| el.clone().unchecked_into::<HtmlElement>());
            if let Some(ref element) = el {
                _view_observer.set(ViewObserver::new(element, "40px", move |next| {
                    on_view_change.call(next);
                }));
            }
            host.set(el);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&event, &on_view_change, &_view_observer, &host);
        }
    });

    let body_id = format!("{id}-body");
    let fold_id = format!("{id}-fold");
    let rim_id = format!("{id}-rim");
    let clip_id = format!("{id}-clip");
    let body_url = format!("url(#{body_id})");
    let fold_url = format!("url(#{fold_id})");
    let rim_url = format!("url(#{rim_id})");
    let clip_url = format!("url(#{clip_id})");
    let contour = if BROWSER {
        first_contour
    } else {
        status.silhouette()
    };
    let label_text = label.unwrap_or_else(|| status.default_label().to_string());
    let description_text = description.filter(|text| !text.is_empty());

    let base = attributes!(div {
        class: "v-agent-state",
        "data-slot": "agent-state",
        "data-status": status.as_str(),
        "data-size": size.as_str(),
        "data-animated": active.then_some("true"),
        role: "status",
        aria_live: "polite",
        aria_atomic: "true",
        onmounted: mount,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            svg {
                class: "v-agent-state__field",
                "viewBox": "0 0 180 160",
                fill: "none",
                "aria-hidden": "true",
                "focusable": "false",
                defs {
                    radialGradient {
                        id: "{body_id}",
                        cx: ".3",
                        cy: ".2",
                        r: ".85",
                        stop { "stop-color": "var(--agent-light)" }
                        stop { offset: ".5", "stop-color": "var(--agent-base)" }
                        stop { offset: "1", "stop-color": "var(--agent-deep)" }
                    }
                    radialGradient {
                        id: "{fold_id}",
                        cx: ".65",
                        cy: ".22",
                        r: ".8",
                        stop {
                            "stop-color": "var(--cream-fixed)",
                            "stop-opacity": ".84",
                        }
                        stop {
                            offset: ".4",
                            "stop-color": "var(--agent-light)",
                            "stop-opacity": ".7",
                        }
                        stop {
                            offset: "1",
                            "stop-color": "var(--agent-deep)",
                            "stop-opacity": ".2",
                        }
                    }
                    linearGradient {
                        id: "{rim_id}",
                        x1: "30",
                        y1: "30",
                        x2: "138",
                        y2: "134",
                        "gradientUnits": "userSpaceOnUse",
                        stop {
                            "stop-color": "var(--cream-fixed)",
                            "stop-opacity": ".92",
                        }
                        stop {
                            offset: ".48",
                            "stop-color": "var(--agent-light)",
                            "stop-opacity": ".2",
                        }
                        stop {
                            offset: "1",
                            "stop-color": "var(--agent-deep)",
                            "stop-opacity": ".8",
                        }
                    }
                    clipPath { id: "{clip_id}",
                        path { d: "{contour}" }
                    }
                }
                ellipse {
                    cx: "92",
                    cy: "139",
                    rx: "43",
                    ry: "5",
                    fill: "var(--agent-deep)",
                    opacity: ".12",
                }
                path { d: "{contour}", fill: "{body_url}" }
                g { "clip-path": "{clip_url}",
                    g { style: "transform-box:fill-box;transform-origin:50% 50%;transform:none",
                        path {
                            d: "M15 61C51 32 81 110 128 89C165 72 142 24 105 14C163 7 181 113 125 142C74 168 20 125 15 61Z",
                            fill: "{fold_url}",
                        }
                        path {
                            d: "M26 48C64 18 59 134 119 110C147 99 132 71 155 47",
                            stroke: "{rim_url}",
                            "stroke-width": "1.2",
                        }
                        path {
                            d: "M30 44C69 19 58 139 125 111C151 99 136 69 159 43",
                            stroke: "{rim_url}",
                            "stroke-width": ".65",
                            opacity: ".75",
                        }
                        path {
                            d: "M35 42C74 26 64 143 131 109C154 97 141 65 162 40",
                            stroke: "{rim_url}",
                            "stroke-width": ".5",
                            opacity: ".5",
                        }
                        path {
                            d: "M24 92C47 78 93 148 139 118",
                            stroke: "var(--agent-deep)",
                            "stroke-opacity": ".25",
                            "stroke-width": "14",
                        }
                    }
                }
                path {
                    d: "{contour}",
                    stroke: "{rim_url}",
                    "stroke-width": "1.2",
                }
                g {
                    class: "v-agent-state__mark",
                    stroke: "var(--ink-fixed)",
                    "stroke-width": "2.3",
                    "stroke-linecap": "round",
                    "stroke-linejoin": "round",
                    match status {
                        AgentStatus::Complete => rsx! {
                            path { d: "m77 79 9 9 19-21" }
                        },
                        AgentStatus::Error => rsx! {
                            path { d: "M90 66v16" }
                            path { d: "M90 91h.01" }
                        },
                        AgentStatus::NeedsInput => rsx! {
                            path { d: "M84 72a7 7 0 0 1 14 0c0 5-8 6-8 11" }
                            path { d: "M90 92h.01" }
                        },
                        AgentStatus::Idle => rsx! {
                            path { d: "M77 77v5M101 77v5" }
                            path { d: "M84 91q6 4 12 0" }
                        },
                        AgentStatus::Thinking | AgentStatus::Working => rsx! {
                            path { d: "M77 77v5M101 77v5" }
                            path { d: "M85 91h10" }
                        },
                    }
                }
            }
            div { class: "v-agent-state__copy",
                span { class: "v-agent-state__label", "{label_text}" }
                if let Some(description) = description_text {
                    span { class: "v-agent-state__description", "{description}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path_numbers(d: &str) -> Vec<f64> {
        let is_num = |c: char| c.is_ascii_digit() || c == '.' || c == '-';
        d.split(|c| !is_num(c))
            .filter_map(|token| token.parse::<f64>().ok())
            .collect()
    }

    #[test]
    fn all_silhouettes_share_equal_cubic_topology() {
        let baseline = path_numbers(AgentStatus::Idle.silhouette());
        for &status in AgentStatus::ALL {
            let d = status.silhouette();
            assert!(d.starts_with('M') && d.ends_with('Z'));
            assert_eq!(d.matches('C').count(), 5);
            assert_eq!(path_numbers(d).len(), baseline.len());
        }
    }

    #[test]
    fn keyframe_cycles_loop_smoothly() {
        let mid = sample_path_cycle(SILHOUETTE_THINKING, SILHOUETTE_WORKING, 2_500.0, 5_000.0);
        assert_eq!(mid, SILHOUETTE_WORKING);
        let start = sample_path_cycle(SILHOUETTE_THINKING, SILHOUETTE_WORKING, 0.0, 5_000.0);
        assert_eq!(start, SILHOUETTE_THINKING);
        let quarter = sample_path_cycle(SILHOUETTE_THINKING, SILHOUETTE_WORKING, 1_250.0, 5_000.0);
        assert_eq!(
            quarter,
            shapes::blend(SILHOUETTE_THINKING, SILHOUETTE_WORKING, 0.5)
        );

        let (x0, r0) = sample_fold_cycle(0.0);
        assert_eq!((x0, r0), (0.0, 0.0));
        let (x1, r1) = sample_fold_cycle(FOLD_DURATION_MS / 3.0);
        assert!((x1 - 5.0).abs() < 1e-6);
        assert!((r1 - 12.0).abs() < 1e-6);
        let (x2, r2) = sample_fold_cycle(FOLD_DURATION_MS * 2.0 / 3.0);
        assert!((x2 - (-3.0)).abs() < 1e-6);
        assert!((r2 - (-6.0)).abs() < 1e-6);
        assert_eq!(format_fold_transform(0.0, 0.0), "none");
        assert_eq!(
            format_fold_transform(2.5, -4.0),
            "translateX(2.5px) rotate(-4deg)"
        );
    }
}
