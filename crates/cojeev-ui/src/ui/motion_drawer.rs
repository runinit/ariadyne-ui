//! Reference-faithful edge drawer, floating quick panel, layered workspace and bottom action tray.
//!
//! Adapted from UI Layouts (`motion-drawer`, MIT License — Copyright (c) 2024 UI LAYOUT).
//!
//! Exports [`MotionDrawer`]. Supporting types are [`MotionDrawerVariant`], [`MotionDrawerSide`],
//! [`ButtonOpeningVariant`], [`MotionDrawerAnimationConfig`], [`MotionDrawerPanel`] and
//! [`MotionDrawerEvent`].
//!
//! Per D5 and D6, this module uses `dioxus_primitives::use_controlled` directly and renders its
//! scrim and panel in the browser top layer (`popover="manual"`) with overlay stacked strictly
//! before content, shared LIFO overlay stack routing (single-layer `Escape` dismissal for nested
//! stacked drawers), modal `Tab` trapping, ref-counted scroll locking, body `pointer-events: none`
//! while open, `aria-modal="true"`, and RTL-aware `start`/`end` logical edges via
//! [`use_direction`] and [`resolve_direction`].
//!
//! Also hosts the pure `stack_outline` and `should_dismiss_drawer` helpers ported from upstream
//! `lib/stack-outline.ts` and `lib/reference-layouts.ts`.

use super::{
    Button, ButtonVariant, Icon, IconSize, ScrollArea, ScrollAreaVariant, TextDirection, icons,
    resolve_direction, use_direction,
};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        BROWSER, OverlayLayerConfig,
        animation::Transition,
        browser::{
            dom::{self, ElementExt, StyleExt},
            lane::LiveLane,
            timer::{self, Timer},
        },
        capture_active_element, focus_first_or_self, restore_focus, use_motion_visibility,
        use_overlay_layer, use_scroll_lock, use_top_layer,
    },
    ui::ElementScrollBar,
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, PointerEvent};

static NEXT_MOTION_DRAWER_ID: AtomicUsize = AtomicUsize::new(1);

const INTERACTIVE_SELECTOR: &str = "button, a, input, select, textarea, [contenteditable], [role=button], [role=slider], [data-no-drawer-drag]";

/// Motion's default ease-out curve for the scrim fade (matches 0.4332 at 64/220ms).
const OVERLAY_FADE_EASE: [f64; 4] = [0.0, 0.0, 0.58, 1.0];

// Ref-counted body[data-motion-drawer-open] flag so page chrome can step aside while any drawer
// panel is mounted, avoiding a document-wide body:has(...) restyle.
thread_local! {
    static OPEN_PANELS: Cell<usize> = const { Cell::new(0) };
    static BODY_POINTER_EVENTS: RefCell<BodyPointerEventsState> = const {
        RefCell::new(BodyPointerEventsState {
            count: 0,
            previous: String::new(),
        })
    };
}

struct BodyPointerEventsState {
    count: usize,
    previous: String,
}

struct OpenPanelGuard(());

fn acquire_open_panel() -> OpenPanelGuard {
    OPEN_PANELS.with(|count| {
        let current = count.get();
        if current == 0
            && let Some(body) = dom::document().and_then(|d| d.body())
        {
            let _ = body.set_attribute("data-motion-drawer-open", "");
        }
        count.set(current + 1);
    });
    OpenPanelGuard(())
}

impl Drop for OpenPanelGuard {
    fn drop(&mut self) {
        let _ = OPEN_PANELS.try_with(|count| {
            let next = count.get().saturating_sub(1);
            count.set(next);
            if next == 0
                && let Some(body) = dom::document().and_then(|d| d.body())
            {
                let _ = body.remove_attribute("data-motion-drawer-open");
            }
        });
    }
}

struct BodyPointerEventsGuard(());

fn acquire_body_pointer_events_none() -> BodyPointerEventsGuard {
    BODY_POINTER_EVENTS.with(|state| {
        let mut state = state.borrow_mut();
        if state.count == 0
            && let Some(body) = dom::document().and_then(|d| d.body())
        {
            state.previous = body
                .style()
                .get_property_value("pointer-events")
                .unwrap_or_default();
            let _ = body.style().set_property("pointer-events", "none");
        }
        state.count += 1;
    });
    BodyPointerEventsGuard(())
}

impl Drop for BodyPointerEventsGuard {
    fn drop(&mut self) {
        let _ = BODY_POINTER_EVENTS.try_with(|state| {
            let mut state = state.borrow_mut();
            state.count = state.count.saturating_sub(1);
            if state.count == 0
                && let Some(body) = dom::document().and_then(|d| d.body())
            {
                let prev = std::mem::take(&mut state.previous);
                if prev.is_empty() {
                    let _ = body.style().remove_property("pointer-events");
                } else {
                    let _ = body.style().set_property("pointer-events", &prev);
                }
            }
        });
    }
}

fn use_body_pointer_events_none(active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<BodyPointerEventsGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER && active() {
            guard.set(Some(acquire_body_pointer_events_none()));
        }
    });
}

/// Structural layout variant of [`MotionDrawer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionDrawerVariant {
    /// Edge-aligned 300px navigation drawer.
    #[default]
    Default,
    /// Inset content-sized floating quick panel.
    Floating,
    /// Wider layered workspace, with optional selectable card stack panels.
    Stack,
    /// Bottom action tray that dismisses downward from its header.
    Bottom,
}

impl MotionDrawerVariant {
    /// Returns the `data-variant` attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Floating => "floating",
            Self::Stack => "stack",
            Self::Bottom => "bottom",
        }
    }

    const fn default_width(self) -> f64 {
        match self {
            Self::Default => 300.0,
            Self::Floating => 360.0,
            Self::Stack => 540.0,
            Self::Bottom => 640.0,
        }
    }

    const fn inset(self) -> f64 {
        match self {
            Self::Default => 0.0,
            Self::Stack => 24.0,
            Self::Floating | Self::Bottom => 16.0,
        }
    }
}

/// Logical edge against which [`MotionDrawer`] opens, resolved against text direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionDrawerSide {
    /// Inline start edge (left in LTR, right in RTL).
    #[default]
    Start,
    /// Inline end edge (right in LTR, left in RTL).
    End,
}

/// Physical horizontal edge after resolving logical side against reading direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MotionDrawerPhysicalSide {
    Left,
    Right,
}

impl MotionDrawerPhysicalSide {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

/// How the launcher control responds as the drawer opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonOpeningVariant {
    /// Travels toward the drawer's close control and scales down while fading.
    #[default]
    Merge,
    /// Pushes briefly toward the viewport edge while fading.
    Push,
    /// Fades out in place.
    Stay,
}

/// Spring parameters for [`MotionDrawer`], ignored when motion is disabled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionDrawerAnimationConfig {
    /// Spring stiffness, bounded to `40..=600` (default `180`).
    pub stiffness: Option<f64>,
    /// Spring damping, bounded to `15..=60` (default `26`).
    pub damping: Option<f64>,
    /// Spring mass, bounded to `0.5..=2` (default `1`).
    pub mass: Option<f64>,
}

/// Selectable card panel rendered inside the `stack` variant of [`MotionDrawer`].
#[derive(Clone, PartialEq)]
pub struct MotionDrawerPanel {
    /// Stable panel identifier.
    pub value: String,
    /// Visible tab handle and active card heading.
    pub label: String,
    /// Optional decorative icon rendered beside the active card heading.
    pub icon: Option<Element>,
    /// Panel contents, kept mounted while inactive (`hidden` + `inert`).
    pub children: Element,
    /// Prevents selection while keeping the panel mounted.
    pub disabled: bool,
}

impl MotionDrawerPanel {
    /// Creates an enabled panel with no icon.
    pub fn new(value: impl Into<String>, label: impl Into<String>, children: Element) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            children,
            disabled: false,
        }
    }

    /// Sets a decorative icon rendered beside the active card heading.
    pub fn with_icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Marks the panel disabled so it cannot be selected.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Cancelable lifecycle event passed to `on_close_auto_focus` and `on_interact_outside`.
#[derive(Clone, Debug, Default)]
pub struct MotionDrawerEvent {
    prevented: Rc<Cell<bool>>,
}

impl MotionDrawerEvent {
    /// Cancels the default focus return or outside-pointer dismissal.
    pub fn prevent_default(&self) {
        self.prevented.set(true);
    }

    /// Returns `true` when [`Self::prevent_default`] has been called.
    pub fn is_default_prevented(&self) -> bool {
        self.prevented.get()
    }
}

/// Resolves a logical edge against the active reading direction.
pub(crate) const fn resolve_physical_side(
    side: MotionDrawerSide,
    direction: TextDirection,
) -> MotionDrawerPhysicalSide {
    let is_start = matches!(side, MotionDrawerSide::Start);
    let is_rtl = matches!(direction, TextDirection::Rtl);
    if is_start != is_rtl {
        MotionDrawerPhysicalSide::Left
    } else {
        MotionDrawerPhysicalSide::Right
    }
}

/// Clamps finite values into `[min, max]`, falling back when absent or non-finite.
pub(crate) fn bounded(value: Option<f64>, fallback: f64, min: f64, max: f64) -> f64 {
    match value {
        Some(v) if v.is_finite() => v.clamp(min, max),
        _ => fallback,
    }
}

/// Returns whether a horizontal drag `offset` past a panel of `width` should dismiss the drawer.
///
/// Ported from upstream `registry/cojeev/lib/reference-layouts.ts` (`shouldDismissDrawer`).
#[allow(dead_code, reason = "ported with upstream unit tests")]
pub(crate) fn should_dismiss_drawer(
    offset: f64,
    width: f64,
    side: MotionDrawerPhysicalSide,
) -> bool {
    let toward_edge = match side {
        MotionDrawerPhysicalSide::Left => -offset,
        MotionDrawerPhysicalSide::Right => offset,
    };
    offset.is_finite()
        && width.is_finite()
        && width > 0.0
        && toward_edge > 48.0_f64.max(width * 0.28)
}

/// Formats finite numbers cleanly without trailing `.0`, matching JS SVG path interpolation.
fn fmt_num(n: f64) -> String {
    let clean = if n == 0.0 || !n.is_finite() { 0.0 } else { n };
    let rounded = (clean * 1000.0).round() / 1000.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round() as i64)
    } else {
        let s = format!("{rounded:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// One continuous SVG path outline owning both a folder handle and its content surface.
///
/// Ported from upstream `registry/cojeev/lib/stack-outline.ts` (`stackOutline`).
pub(crate) fn stack_outline(
    width: f64,
    height: f64,
    index: usize,
    count: usize,
    tab_height: f64,
) -> String {
    if count == 0 {
        return String::new();
    }
    let w = width.max(1.0);
    let h = height.max(tab_height + 40.0);
    let count_f = count as f64;
    let start = (index as f64 * w) / count_f;
    let end = ((index + 1) as f64 * w) / count_f;
    let r = (12.0_f64).min(w / count_f / 4.0);
    let shoulder = (8.0_f64).min(w / count_f / 8.0);
    let body = 20.0;
    let y = tab_height;

    let mut path = vec![
        format!("M {} 0", fmt_num(start + r)),
        format!("H {}", fmt_num(end - r)),
        format!("Q {} 0 {} {}", fmt_num(end), fmt_num(end), fmt_num(r)),
    ];
    if index + 1 < count {
        path.push(format!("V {}", fmt_num(y - shoulder)));
        path.push(format!(
            "Q {} {} {} {}",
            fmt_num(end),
            fmt_num(y),
            fmt_num(end + shoulder),
            fmt_num(y)
        ));
        path.push(format!("H {}", fmt_num(w - body)));
        path.push(format!(
            "Q {} {} {} {}",
            fmt_num(w),
            fmt_num(y),
            fmt_num(w),
            fmt_num(y + body)
        ));
    }
    path.push(format!("V {}", fmt_num(h - body)));
    path.push(format!(
        "Q {} {} {} {}",
        fmt_num(w),
        fmt_num(h),
        fmt_num(w - body),
        fmt_num(h)
    ));
    path.push(format!("H {}", fmt_num(body)));
    path.push(format!("Q 0 {} 0 {}", fmt_num(h), fmt_num(h - body)));
    if index > 0 {
        path.push(format!("V {}", fmt_num(y + body)));
        path.push(format!(
            "Q 0 {} {} {}",
            fmt_num(y),
            fmt_num(body),
            fmt_num(y)
        ));
        path.push(format!("H {}", fmt_num(start - shoulder)));
        path.push(format!(
            "Q {} {} {} {}",
            fmt_num(start),
            fmt_num(y),
            fmt_num(start),
            fmt_num(y - shoulder)
        ));
    }
    path.push(format!("V {}", fmt_num(r)));
    path.push(format!("Q {} 0 {} 0", fmt_num(start), fmt_num(start + r)));
    path.push("Z".to_string());
    path.join(" ")
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CardPose {
    x: f64,
    y: f64,
    rotate: f64,
    scale: f64,
    opacity: f64,
}

fn stack_card_pose(
    index: usize,
    active_index: usize,
    count: usize,
    deck_width: f64,
    deck_height: f64,
    physical: MotionDrawerPhysicalSide,
    active: bool,
) -> CardPose {
    if count == 0 {
        return CardPose {
            x: 0.0,
            y: 0.0,
            rotate: 0.0,
            scale: 1.0,
            opacity: 1.0,
        };
    }
    let edge = match physical {
        MotionDrawerPhysicalSide::Left => -1.0,
        MotionDrawerPhysicalSide::Right => 1.0,
    };
    let raw_depth = (index + count - active_index) % count;
    let depth = if active {
        0
    } else if raw_depth == 0 {
        count
    } else {
        raw_depth
    };
    let depth_f = depth as f64;
    let peek_budget = (24.0_f64).min((deck_width / count as f64) * 0.06);
    let x = if active {
        0.0
    } else {
        (20.0_f64).min(depth_f * 7.0).min(peek_budget * 0.4)
    };
    let y = if active {
        0.0
    } else {
        (6.0_f64).min(depth_f * 2.0)
    };
    let scale = if active {
        1.0
    } else {
        (0.992_f64).max(1.0 - depth_f * 0.002)
    };
    let desired_rotation = (2.4_f64).min(depth_f * 0.8);
    let horizontal_room = (peek_budget - x).max(0.0);
    let vertical_room = (30.0 - y).max(0.0);
    let horizontal_rotation = if deck_height > 0.0 {
        (horizontal_room / (scale * deck_height))
            .min(1.0)
            .asin()
            .to_degrees()
    } else {
        0.0
    };
    let vertical_rotation = if deck_width > 0.0 {
        (vertical_room / ((scale * deck_width) / 2.0))
            .min(1.0)
            .asin()
            .to_degrees()
    } else {
        0.0
    };
    let rotation = desired_rotation
        .min(horizontal_rotation)
        .min(vertical_rotation);
    CardPose {
        x: -edge * x,
        y,
        rotate: -edge * rotation,
        scale,
        opacity: 1.0,
    }
}

fn drag_elastic(value: f64, min: f64, max: f64, factor: f64) -> f64 {
    if value < min {
        min + (value - min) * factor
    } else if value > max {
        max + (value - max) * factor
    } else {
        value
    }
}

fn fmt_num_precise(n: f64) -> String {
    let clean = if n == 0.0 || !n.is_finite() { 0.0 } else { n };
    let rounded = (clean * 1_000_000.0).round() / 1_000_000.0;
    if (rounded - rounded.round()).abs() < 1e-9 {
        format!("{}", rounded.round() as i64)
    } else {
        let s = format!("{rounded:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn transform_css(x: f64, y: f64, scale: f64, rotate_deg: f64) -> String {
    let mut parts = Vec::with_capacity(4);
    if x.abs() > 1e-4 {
        parts.push(format!("translateX({}px)", fmt_num_precise(x)));
    }
    if y.abs() > 1e-4 {
        parts.push(format!("translateY({}px)", fmt_num_precise(y)));
    }
    if (scale - 1.0).abs() > 1e-4 {
        parts.push(format!("scale({})", fmt_num_precise(scale)));
    }
    if rotate_deg.abs() > 1e-4 {
        parts.push(format!("rotate({}deg)", fmt_num_precise(rotate_deg)));
    }
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(" ")
    }
}

fn spring_transition(config: Option<MotionDrawerAnimationConfig>, enabled: bool) -> Transition {
    if !enabled {
        return Transition::INSTANT;
    }
    let cfg = config.unwrap_or_default();
    Transition::spring(
        bounded(cfg.stiffness, 180.0, 40.0, 600.0),
        bounded(cfg.damping, 26.0, 15.0, 60.0),
        bounded(cfg.mass, 1.0, 0.5, 2.0),
    )
}

fn attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if attr.name == name {
            match &attr.value {
                AttributeValue::Text(s) => Some(s.clone()),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn parse_matrix_translation(transform: &str) -> (f64, f64) {
    let trimmed = transform.trim();
    if let Some(inner) = trimmed
        .strip_prefix("matrix(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let mut parts = inner
            .split(',')
            .filter_map(|p| p.trim().parse::<f64>().ok());
        let values: Vec<f64> = parts.by_ref().take(6).collect();
        if values.len() == 6 {
            return (values[4], values[5]);
        }
    } else if let Some(inner) = trimmed
        .strip_prefix("matrix3d(")
        .and_then(|s| s.strip_suffix(')'))
    {
        let values: Vec<f64> = inner
            .split(',')
            .filter_map(|p| p.trim().parse::<f64>().ok())
            .take(16)
            .collect();
        if values.len() == 16 {
            return (values[12], values[13]);
        }
    }
    (0.0, 0.0)
}

fn read_matrix_translation(el: &HtmlElement) -> (f64, f64) {
    parse_matrix_translation(&el.computed("transform"))
}

fn compute_launcher_offset(
    launcher: &HtmlElement,
    variant: MotionDrawerVariant,
    physical: MotionDrawerPhysicalSide,
    panel_width: f64,
    opening: ButtonOpeningVariant,
) -> (f64, f64) {
    let Some(window) = dom::window() else {
        return (0.0, 0.0);
    };
    let inner_width = window
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let rect = launcher.get_bounding_client_rect();
    let (m41, m42) = read_matrix_translation(launcher);
    let inset = variant.inset();
    let actual_width = panel_width.min(inner_width - (inset * 2.0).max(32.0));
    let left = match physical {
        MotionDrawerPhysicalSide::Left => inset,
        MotionDrawerPhysicalSide::Right => inner_width - inset - actual_width,
    };
    let x = if variant == MotionDrawerVariant::Bottom {
        0.0
    } else {
        match opening {
            ButtonOpeningVariant::Merge => {
                left + actual_width - 52.0 - (rect.x() + rect.width() / 2.0 - m41)
            }
            ButtonOpeningVariant::Push => {
                (if physical == MotionDrawerPhysicalSide::Left {
                    -1.0
                } else {
                    1.0
                }) * 40.0
            }
            ButtonOpeningVariant::Stay => 0.0,
        }
    };
    let y = if opening == ButtonOpeningVariant::Merge && variant != MotionDrawerVariant::Bottom {
        inset + 30.0 - (rect.y() + rect.height() / 2.0 - m42)
    } else {
        0.0
    };
    (x, y)
}

fn apply_panel_pose(el: &HtmlElement, pose: &CardPose) {
    el.style_to(
        "transform",
        &transform_css(pose.x, pose.y, pose.scale, pose.rotate),
    );
    el.style_to("opacity", &fmt_num_precise(pose.opacity));
}

struct PanelAnim {
    x: LiveLane,
    y: LiveLane,
    scale: LiveLane,
    rotate: LiveLane,
    opacity: LiveLane,
    pose: Rc<RefCell<CardPose>>,
}

impl PanelAnim {
    fn new(el: HtmlElement, initial: CardPose) -> Self {
        apply_panel_pose(&el, &initial);
        let pose = Rc::new(RefCell::new(initial));
        let make = |val: f64, setter: fn(&mut CardPose, f64)| {
            let el = el.clone();
            let pose = pose.clone();
            LiveLane::new(val, move |v| {
                let next = {
                    let mut p = pose.borrow_mut();
                    setter(&mut p, v);
                    *p
                };
                apply_panel_pose(&el, &next);
            })
        };
        Self {
            x: make(initial.x, |p, v| p.x = v),
            y: make(initial.y, |p, v| p.y = v),
            scale: make(initial.scale, |p, v| p.scale = v),
            rotate: make(initial.rotate, |p, v| p.rotate = v),
            opacity: make(initial.opacity, |p, v| p.opacity = v),
            pose,
        }
    }

    fn jump(&self, target: CardPose) {
        *self.pose.borrow_mut() = target;
        self.x.jump(target.x);
        self.y.jump(target.y);
        self.scale.jump(target.scale);
        self.rotate.jump(target.rotate);
        self.opacity.jump(target.opacity);
    }

    fn to(&self, target: CardPose, transition: Transition, on_done: Option<Rc<dyn Fn()>>) {
        if transition.is_instant() {
            self.jump(target);
            if let Some(done) = on_done {
                done();
            }
            return;
        }
        let done_x = on_done;
        self.x.to(target.x, transition, move || {
            if let Some(done) = done_x {
                done();
            }
        });
        self.y.to(target.y, transition, || {});
        self.scale.to(target.scale, transition, || {});
        self.rotate.to(target.rotate, transition, || {});
        self.opacity.to(target.opacity, transition, || {});
    }

    fn set_axis(&self, is_y: bool, value: f64) {
        if is_y {
            self.y.set(value);
        } else {
            self.x.set(value);
        }
    }

    fn stop(&self) {
        self.x.stop();
        self.y.stop();
        self.scale.stop();
        self.rotate.stop();
        self.opacity.stop();
    }
}

struct DragState {
    active: bool,
    pointer_id: i32,
    start_x: f64,
    start_y: f64,
    last_dx: f64,
    last_dy: f64,
}

struct DragListeners {
    _down: dom::Listener,
    _move: dom::Listener,
    _up: dom::Listener,
    _cancel: dom::Listener,
}

struct SheetAnim {
    _x: Rc<LiveLane>,
    _opacity: Rc<LiveLane>,
    _timer: Timer,
}

/// Reference-faithful edge drawer, floating quick panel, layered workspace and bottom action tray.
#[component]
pub fn MotionDrawer(
    /// Accessible dialog heading rendered in the panel header (or visually hidden for panel stacks).
    title: String,
    /// Optional supporting description for the dialog.
    #[props(default)]
    description: Option<String>,
    /// Label rendered inside the default launcher button.
    #[props(default = "Open navigation".to_string())]
    trigger_label: String,
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the drawer requests to open or close.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Logical edge against which the drawer anchors (resolved against direction).
    #[props(default)]
    side: MotionDrawerSide,
    /// Structural drawer variant.
    #[props(default)]
    variant: MotionDrawerVariant,
    /// Panel width in pixels, bounded to `200..=960`. Defaults: 300 / 360 / 540 / 640.
    #[props(default)]
    width: Option<f64>,
    /// Allows pointer dragging toward the drawer's edge to dismiss.
    #[props(default = true)]
    enable_drag: bool,
    /// Fraction of the panel extent required to dismiss on drag (`0.1..=0.9`).
    #[props(default = 0.3)]
    drag_threshold: f64,
    /// How the launcher animates when the drawer opens.
    #[props(default)]
    button_opening_variants: ButtonOpeningVariant,
    /// Optional spring overrides; ignored when motion is disabled.
    #[props(default)]
    animation_config: Option<MotionDrawerAnimationConfig>,
    /// Selectable mounted card panels for [`MotionDrawerVariant::Stack`].
    #[props(default)]
    panels: Option<Vec<MotionDrawerPanel>>,
    /// Controlled active panel value for [`MotionDrawerVariant::Stack`].
    value: ReadSignal<Option<String>>,
    /// Initial active panel value when uncontrolled.
    #[props(default)]
    default_value: Option<String>,
    /// Called when the user selects another stack panel.
    #[props(default)]
    on_value_change: Callback<String>,
    /// Delay in seconds between staggered stack card entrances (`0..=0.25`).
    #[props(default = 0.09)]
    stack_stagger: f64,
    /// Custom launcher element receiving dialog trigger attributes and handlers.
    #[props(default)]
    trigger: Option<AsChild>,
    /// Accessible label for the visible close button.
    #[props(default = "Close navigation".to_string())]
    close_label: String,
    /// Called before returning focus on close. Call `prevent_default()` to keep focus elsewhere.
    #[props(default)]
    on_close_auto_focus: Option<EventHandler<MotionDrawerEvent>>,
    /// Called on outside pointer-down. Call `prevent_default()` to cancel dismissal.
    #[props(default)]
    on_interact_outside: Option<EventHandler<MotionDrawerEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base_id = use_hook(|| NEXT_MOTION_DRAWER_ID.fetch_add(1, Ordering::Relaxed));
    let content_id = use_memo(move || format!("cojeev-motion-drawer-{base_id}"));
    let title_id = use_memo(move || format!("cojeev-motion-drawer-{base_id}-title"));
    let description_id = use_memo(move || format!("cojeev-motion-drawer-{base_id}-description"));

    let (is_open, set_open) = use_controlled(open, default_open, on_open_change);
    let (visibility_mount, stage) = use_motion_visibility();
    let motion_enabled = use_memo(move || stage().enabled);

    let inherited_dir = use_direction();
    let explicit_dir = attr_text(&attributes, "dir").and_then(|d| TextDirection::parse(&d));
    let direction = resolve_direction(explicit_dir, inherited_dir);
    let physical = resolve_physical_side(side, direction);

    let panel_width = bounded(width, variant.default_width(), 200.0, 960.0);
    let threshold = bounded(Some(drag_threshold), 0.3, 0.1, 0.9);
    let stagger = bounded(Some(stack_stagger), 0.09, 0.0, 0.25);

    let mut mounted = use_signal(|| *is_open.peek());
    let mut trigger_el = use_signal(|| None::<HtmlElement>);
    let mut opener_focus = use_signal(|| None::<HtmlElement>);
    let mut launcher_el = use_signal(|| None::<HtmlElement>);
    let mut launcher_anim = use_hook(|| CopyValue::new(None::<Rc<PanelAnim>>));

    use_effect(move || {
        if is_open() && !*mounted.peek() {
            mounted.set(true);
        }
    });

    // Return focus to opener/trigger when closing unless prevented by on_close_auto_focus.
    // Owned by MotionDrawer (not MotionDrawerLayer) so the deferred restore survives unmount.
    let mut was_open = use_hook(|| CopyValue::new(false));
    let mut close_focus_timer = use_hook(|| CopyValue::new(None::<Timer>));
    use_effect(move || {
        let open_now = is_open();
        let prev = was_open.replace(open_now);
        if open_now {
            close_focus_timer.set(None);
            return;
        }
        if prev && !open_now && BROWSER {
            let event = MotionDrawerEvent::default();
            if let Some(handler) = on_close_auto_focus {
                handler.call(event.clone());
            }
            if !event.is_default_prevented() {
                let target = opener_focus
                    .peek()
                    .clone()
                    .or_else(|| trigger_el.peek().clone());
                opener_focus.set(None);
                if let Some(el) = target {
                    // Defer past trailing backdrop pointerup/click so focus stays on the trigger.
                    close_focus_timer.set(Some(timer::after(0.0, move || {
                        restore_focus(&el);
                    })));
                }
            }
        }
    });

    // Mount & drive the launcher spring animation.
    let on_launcher_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el_ref) = el.clone() {
            let anim = Rc::new(PanelAnim::new(
                el_ref,
                CardPose {
                    x: 0.0,
                    y: 0.0,
                    rotate: 0.0,
                    scale: 1.0,
                    opacity: 1.0,
                },
            ));
            launcher_anim.set(Some(anim));
        }
        launcher_el.set(el);
    });

    use_effect(move || {
        let open_now = is_open();
        let enabled = motion_enabled();
        let Some(launcher) = launcher_el() else {
            return;
        };
        let Some(anim) = (*launcher_anim.peek()).clone() else {
            return;
        };
        if !BROWSER {
            return;
        }
        let transition = spring_transition(animation_config, enabled);
        if open_now {
            let (ox, oy) = if enabled {
                compute_launcher_offset(
                    &launcher,
                    variant,
                    physical,
                    panel_width,
                    button_opening_variants,
                )
            } else {
                (0.0, 0.0)
            };
            let target_scale = if enabled && button_opening_variants == ButtonOpeningVariant::Merge
            {
                0.7
            } else {
                1.0
            };
            anim.to(
                CardPose {
                    x: ox,
                    y: oy,
                    rotate: 0.0,
                    scale: target_scale,
                    opacity: 0.0,
                },
                transition,
                None,
            );
        } else {
            anim.to(
                CardPose {
                    x: 0.0,
                    y: 0.0,
                    rotate: 0.0,
                    scale: 1.0,
                    opacity: 1.0,
                },
                transition,
                None,
            );
        }
    });

    let on_trigger_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        trigger_el.set(el);
    });
    let on_trigger_click = use_callback(move |_: MouseEvent| {
        if !*is_open.peek() && BROWSER {
            opener_focus.set(capture_active_element());
        }
        let next = !*is_open.peek();
        set_open.call(next);
    });

    let controls = is_open().then(&*content_id);
    let trigger_base = attributes!(button {
        r#type: "button",
        aria_haspopup: "dialog",
        aria_expanded: if is_open() { "true" } else { "false" },
        aria_controls: controls,
        "data-state": state_str(is_open()),
        onmounted: on_trigger_mount,
        onclick: on_trigger_click,
    });

    let root_base = attributes!(div {
        class: "v-motion-drawer",
        "data-slot": "motion-drawer",
        "data-variant": variant.as_str(),
        onmounted: visibility_mount,
    });

    let trigger_node = match trigger {
        Some(render) => render.call(Slot {
            attributes: trigger_base,
            children: rsx! {},
        }),
        None => {
            let default_attrs = merge(vec![
                trigger_base,
                attributes!(button {
                    class: "v-motion-drawer__trigger",
                }),
            ]);
            rsx! {
                Button {
                    attributes: default_attrs,
                    Icon {
                        icon: icons::MENU,
                        size: IconSize::Sm,
                        "aria-hidden": "true",
                    }
                    "{trigger_label}"
                }
            }
        }
    };

    let has_stack_panels =
        variant == MotionDrawerVariant::Stack && panels.as_ref().is_some_and(|p| !p.is_empty());

    let on_exit_complete = use_callback(move |()| {
        if !*is_open.peek() {
            mounted.set(false);
        }
    });
    let dismiss = use_callback(move |()| {
        set_open.call(false);
    });

    rsx! {
        div { ..merge(vec![root_base, attributes]),
            span {
                class: "v-motion-drawer__launcher",
                onmounted: on_launcher_mount,
                {trigger_node}
            }
            if mounted() {
                MotionDrawerLayer {
                    content_id,
                    title_id,
                    description_id,
                    title,
                    description,
                    open: is_open,
                    motion_enabled,
                    variant,
                    side: physical,
                    direction,
                    width: panel_width,
                    enable_drag,
                    threshold,
                    animation_config,
                    stagger,
                    has_stack_panels,
                    panels,
                    panel_value: value,
                    default_panel_value: default_value,
                    on_panel_value_change: on_value_change,
                    close_label,
                    trigger_el,
                    opener_focus,
                    dismiss,
                    on_exit_complete,
                    on_interact_outside,
                    {children}
                }
            }
        }
    }
}

#[component]
fn MotionDrawerLayer(
    content_id: Memo<String>,
    title_id: Memo<String>,
    description_id: Memo<String>,
    title: String,
    description: Option<String>,
    open: ReadSignal<bool>,
    motion_enabled: ReadSignal<bool>,
    variant: MotionDrawerVariant,
    side: MotionDrawerPhysicalSide,
    direction: TextDirection,
    width: f64,
    enable_drag: bool,
    threshold: f64,
    animation_config: Option<MotionDrawerAnimationConfig>,
    stagger: f64,
    has_stack_panels: bool,
    panels: Option<Vec<MotionDrawerPanel>>,
    panel_value: ReadSignal<Option<String>>,
    default_panel_value: Option<String>,
    on_panel_value_change: Callback<String>,
    close_label: String,
    trigger_el: Signal<Option<HtmlElement>>,
    opener_focus: Signal<Option<HtmlElement>>,
    dismiss: Callback<()>,
    on_exit_complete: Callback<()>,
    on_interact_outside: Option<EventHandler<MotionDrawerEvent>>,
    children: Element,
) -> Element {
    let is_open = open();
    let enabled = motion_enabled();
    let bottom = variant == MotionDrawerVariant::Bottom;

    let mut overlay_el = use_signal(|| None::<HtmlElement>);
    let mut content_el = use_signal(|| None::<HtmlElement>);
    let mut extent = use_signal(|| width);

    // Keep body[data-motion-drawer-open] set while any drawer panel is mounted.
    let _open_panel_guard = use_hook(|| CopyValue::new(BROWSER.then(acquire_open_panel)));

    // Show overlay in the top layer strictly before content so content always stacks above scrim.
    let overlay_top_active = use_memo(move || overlay_el().is_some());
    let content_top_active = use_memo(move || overlay_el().is_some() && content_el().is_some());
    use_top_layer(overlay_el.into(), overlay_top_active.into());
    use_top_layer(content_el.into(), content_top_active.into());

    // Lock body scroll and block pointer events outside the top layer while open.
    use_scroll_lock(open);
    use_body_pointer_events_none(open);

    // Overlay fade animation.
    let mut overlay_lane = use_hook(|| CopyValue::new(None::<Rc<LiveLane>>));
    let on_overlay_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref node) = el {
            let initial = if BROWSER && *motion_enabled.peek() && *open.peek() {
                0.0
            } else if *open.peek() {
                1.0
            } else {
                0.0
            };
            node.style_to("opacity", &fmt_num_precise(initial));
            let node_clone = node.clone();
            let lane = Rc::new(LiveLane::new(initial, move |v| {
                node_clone.style_to("opacity", &fmt_num_precise(v));
            }));
            overlay_lane.set(Some(lane));
        }
        overlay_el.set(el);
    });

    use_effect(move || {
        let open_now = open();
        let enabled_now = motion_enabled();
        let Some(lane) = (*overlay_lane.peek()).clone() else {
            return;
        };
        if !BROWSER {
            return;
        }
        let transition = if enabled_now {
            Transition::tween(0.22, OVERLAY_FADE_EASE)
        } else {
            Transition::INSTANT
        };
        if open_now {
            lane.to(1.0, transition, || {});
        } else {
            lane.to(0.0, transition, || {});
        }
    });

    // Panel spring animation + hidden offset calculation.
    let mut panel_anim = use_hook(|| CopyValue::new(None::<Rc<PanelAnim>>));
    let exit_gen = use_hook(|| Rc::new(Cell::new(0u64)));
    let mut panel_entered_once = use_hook(|| CopyValue::new(false));
    let mut resize_guard = use_hook(|| CopyValue::new(None::<dom::Resizes>));

    let hidden_pose = move |cur_extent: f64| -> CardPose {
        let base_w = cur_extent.max(1.0);
        match variant {
            MotionDrawerVariant::Bottom => CardPose {
                x: 0.0,
                y: base_w + 24.0,
                rotate: 0.0,
                scale: 1.0,
                opacity: 1.0,
            },
            MotionDrawerVariant::Default => CardPose {
                x: if side == MotionDrawerPhysicalSide::Left {
                    -base_w
                } else {
                    base_w
                },
                y: 0.0,
                rotate: 0.0,
                scale: 1.0,
                opacity: 1.0,
            },
            MotionDrawerVariant::Floating => CardPose {
                x: if side == MotionDrawerPhysicalSide::Left {
                    -(base_w + 48.0)
                } else {
                    base_w + 48.0
                },
                y: 0.0,
                rotate: 0.0,
                scale: 0.96,
                opacity: 0.0,
            },
            MotionDrawerVariant::Stack => CardPose {
                x: if side == MotionDrawerPhysicalSide::Left {
                    -(base_w + 48.0)
                } else {
                    base_w + 48.0
                },
                y: 0.0,
                rotate: if side == MotionDrawerPhysicalSide::Left {
                    -2.0
                } else {
                    2.0
                },
                scale: 1.0,
                opacity: 1.0,
            },
        }
    };
    let rest_pose = CardPose {
        x: 0.0,
        y: 0.0,
        rotate: 0.0,
        scale: 1.0,
        opacity: 1.0,
    };

    let on_content_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(ref node) = el {
            let measured = if bottom {
                node.client_height() as f64
            } else {
                node.client_width() as f64
            };
            let initial_extent = if measured > 0.0 { measured } else { width };
            extent.set(initial_extent);

            let obs = dom::Resizes::new({
                let node = node.clone();
                move |_entries| {
                    let size = if bottom {
                        node.client_height() as f64
                    } else {
                        node.client_width() as f64
                    };
                    if size > 0.0 && (*extent.peek() - size).abs() > 0.5 {
                        extent.set(size);
                    }
                }
            });
            if let Some(ref obs) = obs {
                obs.observe(node);
            }
            resize_guard.set(obs);

            let initial = if BROWSER && *motion_enabled.peek() && !has_stack_panels {
                hidden_pose(initial_extent)
            } else {
                rest_pose
            };
            let anim = Rc::new(PanelAnim::new(node.clone(), initial));
            panel_anim.set(Some(anim));
        }
        content_el.set(el);
    });

    // Trigger panel open/exit spring transitions.
    let exit_gen_effect = exit_gen.clone();
    use_effect(move || {
        let open_now = open();
        let enabled_now = motion_enabled();
        let cur_extent = *extent.peek();
        let Some(anim) = (*panel_anim.peek()).clone() else {
            return;
        };
        if !BROWSER {
            return;
        }
        let generation = exit_gen_effect.get().wrapping_add(1);
        exit_gen_effect.set(generation);
        let transition = spring_transition(animation_config, enabled_now);
        if open_now {
            panel_entered_once.set(true);
            anim.to(rest_pose, transition, None);
        } else {
            let target = if enabled_now {
                hidden_pose(cur_extent)
            } else {
                rest_pose
            };
            let exit_gen_cb = exit_gen_effect.clone();
            let on_done: Rc<dyn Fn()> = Rc::new(move || {
                if exit_gen_cb.get() == generation {
                    on_exit_complete.call(());
                }
            });
            if !enabled_now || !*panel_entered_once.peek() {
                anim.jump(rest_pose);
                on_exit_complete.call(());
            } else {
                anim.to(target, transition, Some(on_done));
            }
        }
    });

    use_drop(move || {
        if let Some(anim) = panel_anim.try_write().ok().and_then(|mut slot| slot.take()) {
            anim.stop();
        }
    });

    // Attach pointer drag-to-dismiss listeners directly to the mounted panel ref.
    let mut drag_guard = use_hook(|| CopyValue::new(None::<DragListeners>));
    use_effect(move || {
        drag_guard.set(None);
        let Some(panel) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        let Some(anim) = (*panel_anim.peek()).clone() else {
            return;
        };
        let state = Rc::new(RefCell::new(DragState {
            active: false,
            pointer_id: 0,
            start_x: 0.0,
            start_y: 0.0,
            last_dx: 0.0,
            last_dy: 0.0,
        }));

        let panel_down = panel.clone();
        let state_down = state.clone();
        let down = dom::listen(&panel, "pointerdown", move |event: PointerEvent| {
            if !enable_drag || event.button() != 0 {
                return;
            }
            let Some(target) = event
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            else {
                return;
            };
            if target.within(INTERACTIVE_SELECTOR).is_some() {
                return;
            }
            if bottom && target.within(".v-motion-drawer__top").is_none() {
                return;
            }
            let (sx, sy) = dom::position(&event);
            let pid = event.pointer_id();
            let mut s = state_down.borrow_mut();
            s.active = true;
            s.pointer_id = pid;
            s.start_x = sx;
            s.start_y = sy;
            s.last_dx = 0.0;
            s.last_dy = 0.0;
            let _ = panel_down.set_pointer_capture(pid);
        });

        let state_move = state.clone();
        let anim_move = anim.clone();
        let on_move = dom::listen(&panel, "pointermove", move |event: PointerEvent| {
            let (px, py) = dom::position(&event);
            let pid = event.pointer_id();
            let (dx, dy) = {
                let mut s = state_move.borrow_mut();
                if !s.active || s.pointer_id != pid {
                    return;
                }
                let dx = px - s.start_x;
                let dy = py - s.start_y;
                s.last_dx = dx;
                s.last_dy = dy;
                (dx, dy)
            };
            let cur_extent = (*extent.peek()).max(1.0);
            let offset = if bottom {
                drag_elastic(dy, 0.0, cur_extent, 0.1)
            } else if side == MotionDrawerPhysicalSide::Left {
                drag_elastic(dx, -cur_extent, 0.0, 0.1)
            } else {
                drag_elastic(dx, 0.0, cur_extent, 0.1)
            };
            anim_move.set_axis(bottom, offset);
        });

        let finish_drag = {
            let state_up = state.clone();
            let anim_up = anim.clone();
            let panel_up = panel.clone();
            Rc::new(move |event: PointerEvent, allow_dismiss: bool| {
                let pid = event.pointer_id();
                let (dx, dy) = {
                    let mut s = state_up.borrow_mut();
                    if !s.active || s.pointer_id != pid {
                        return;
                    }
                    s.active = false;
                    (s.last_dx, s.last_dy)
                };
                let _ = panel_up.release_pointer_capture(pid);
                let cur_extent = (*extent.peek()).max(1.0);
                if allow_dismiss {
                    let travel = if bottom {
                        dy
                    } else if side == MotionDrawerPhysicalSide::Left {
                        -dx
                    } else {
                        dx
                    };
                    if travel > cur_extent * threshold {
                        dismiss.call(());
                    }
                }
                let transition = spring_transition(animation_config, *motion_enabled.peek());
                anim_up.to(rest_pose, transition, None);
            })
        };

        let on_up = {
            let finish = finish_drag.clone();
            dom::listen(&panel, "pointerup", move |event: PointerEvent| {
                finish(event, true);
            })
        };
        let on_cancel = dom::listen(&panel, "pointercancel", move |event: PointerEvent| {
            finish_drag(event, false);
        });

        drag_guard.set(Some(DragListeners {
            _down: down,
            _move: on_move,
            _up: on_up,
            _cancel: on_cancel,
        }));
    });

    // Legacy decorative sheets staggered entrance.
    let mut sheet1_el = use_signal(|| None::<HtmlElement>);
    let mut sheet2_el = use_signal(|| None::<HtmlElement>);
    let mut sheet_anims = use_hook(|| CopyValue::new(Vec::<SheetAnim>::new()));
    use_effect(move || {
        sheet_anims.set(Vec::new());
        if variant != MotionDrawerVariant::Stack || has_stack_panels || !BROWSER {
            return;
        }
        let enabled_now = motion_enabled();
        let edge = if side == MotionDrawerPhysicalSide::Left {
            -1.0
        } else {
            1.0
        };
        let transition = spring_transition(animation_config, enabled_now);
        let mut anims = Vec::new();
        for (idx, sig) in [sheet1_el, sheet2_el].into_iter().enumerate() {
            let Some(el) = sig() else { continue };
            let start_x = edge * (32.0 + idx as f64 * 12.0);
            if !enabled_now {
                el.style_to("transform", "none");
                el.style_to("opacity", "1");
                continue;
            }
            el.style_to("transform", &transform_css(start_x, 0.0, 1.0, 0.0));
            el.style_to("opacity", "0");
            let el_x = el.clone();
            let el_o = el.clone();
            let x_lane = Rc::new(LiveLane::new(start_x, move |v| {
                el_x.style_to("transform", &transform_css(v, 0.0, 1.0, 0.0));
            }));
            let o_lane = Rc::new(LiveLane::new(0.0, move |v| {
                el_o.style_to("opacity", &fmt_num(v));
            }));
            let delay_ms = idx as f64 * stagger * 1000.0;
            let x_go = x_lane.clone();
            let o_go = o_lane.clone();
            let timer = timer::after(delay_ms, move || {
                x_go.to(0.0, transition, || {});
                o_go.to(1.0, transition, || {});
            });
            anims.push(SheetAnim {
                _x: x_lane,
                _opacity: o_lane,
                _timer: timer,
            });
        }
        sheet_anims.set(anims);
    });

    // Focus panel on open (matching upstream requestAnimationFrame + preventScroll).
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    let mut focus_timer = use_hook(|| CopyValue::new(None::<Timer>));
    use_effect(move || {
        let open_now = open();
        let Some(panel) = content_el() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open_now && !*auto_focused.peek() {
            auto_focused.set(true);
            if opener_focus.peek().is_none()
                && let Some(active) = capture_active_element()
                && !panel.contains(Some(&active))
            {
                opener_focus.set(Some(active));
            }
            let panel_focus = panel.clone();
            focus_timer.set(Some(timer::after(0.0, move || {
                let _ = panel_focus.focus();
                if dom::document()
                    .and_then(|d| d.active_element())
                    .is_none_or(|a| !panel_focus.contains(Some(&a)))
                {
                    focus_first_or_self(&panel_focus);
                }
            })));
        } else if !open_now {
            auto_focused.set(false);
            focus_timer.set(None);
        }
    });

    use_drop(move || {
        let _ = opener_focus.try_write().map(|mut s| {
            let _ = s.take();
        });
    });

    // Register on shared LIFO overlay stack so nested drawers close strictly one layer at a time.
    let on_escape = use_callback(move |()| {
        dismiss.call(());
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        let event = MotionDrawerEvent::default();
        if let Some(handler) = on_interact_outside {
            handler.call(event.clone());
        }
        if !event.is_default_prevented() {
            dismiss.call(());
        }
    });
    use_overlay_layer(
        open,
        content_el.into(),
        Some(trigger_el.into()),
        OverlayLayerConfig {
            modal: true,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let panel_style = format!("--drawer-width:{}px;pointer-events:auto", fmt_num(width));
    let desc_text = description.as_deref().unwrap_or(if has_stack_panels {
        "Choose a card and use its controls."
    } else {
        "Use the controls in this panel, or close it to return to the page."
    });
    let desc_class = if description.is_some() {
        "v-motion-drawer__description"
    } else {
        "sr-only"
    };

    rsx! {
        div {
            "data-slot": "motion-drawer-overlay",
            "data-state": state_str(is_open),
            "data-aria-hidden": "true",
            "aria-hidden": "true",
            popover: "manual",
            class: "v-motion-drawer__overlay",
            style: "pointer-events:auto",
            onmounted: on_overlay_mount,
        }
        div {
            id: content_id(),
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: title_id(),
            aria_describedby: description_id(),
            popover: "manual",
            tabindex: "-1",
            dir: direction.as_str(),
            "data-slot": "motion-drawer-content",
            "data-state": state_str(is_open),
            "data-variant": variant.as_str(),
            "data-side": side.as_str(),
            "data-motion": if enabled { "on" } else { "off" },
            "data-stack-panels": has_stack_panels.then_some("true"),
            class: "v-motion-drawer__panel",
            style: panel_style,
            onmounted: on_content_mount,
            if variant == MotionDrawerVariant::Stack && !has_stack_panels {
                div {
                    "aria-hidden": "true",
                    class: "v-motion-drawer__stack-sheet",
                    "data-sheet": "1",
                    onmounted: move |event: MountedEvent| {
                        sheet1_el.set(
                            event
                                .data()
                                .downcast::<web_sys::Element>()
                                .map(|el| el.clone().unchecked_into::<HtmlElement>()),
                        );
                    },
                }
                div {
                    "aria-hidden": "true",
                    class: "v-motion-drawer__stack-sheet",
                    "data-sheet": "2",
                    onmounted: move |event: MountedEvent| {
                        sheet2_el.set(
                            event
                                .data()
                                .downcast::<web_sys::Element>()
                                .map(|el| el.clone().unchecked_into::<HtmlElement>()),
                        );
                    },
                }
            }
            div { class: "v-motion-drawer__surface",
                if has_stack_panels {
                    h2 { id: title_id(), class: "sr-only", "{title}" }
                    p { id: description_id(), class: "sr-only", "{desc_text}" }
                } else {
                    div { class: "v-motion-drawer__top",
                        if bottom {
                            span { class: "v-motion-drawer__grip", "aria-hidden": "true" }
                        }
                        h2 { id: title_id(), class: "v-motion-drawer__title", "{title}" }
                        DrawerCloseButton { close_label: close_label.clone(), dismiss }
                        p { id: description_id(), class: desc_class, "{desc_text}" }
                    }
                }
                if has_stack_panels {
                    div { class: "v-motion-drawer__body", "data-lenis-prevent": "true",
                        StackPanels {
                            group_id: content_id(),
                            panels: panels.unwrap_or_default(),
                            value: panel_value,
                            default_value: default_panel_value,
                            on_value_change: on_panel_value_change,
                            motion_enabled,
                            animation_config,
                            stagger,
                            direction,
                            physical: side,
                            close_label,
                            dismiss,
                        }
                    }
                } else {
                    DrawerBody { {children} }
                }
            }
        }
    }
}

#[component]
fn DrawerCloseButton(close_label: String, dismiss: Callback<()>) -> Element {
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            class: "v-motion-drawer__close",
            "aria-label": close_label,
            onclick: move |_: MouseEvent| dismiss.call(()),
            Icon {
                icon: icons::X,
                size: IconSize::Sm,
                "aria-hidden": "true",
            }
        }
    }
}

#[component]
fn DrawerBody(children: Element) -> Element {
    let mut body_el = use_signal(|| None::<HtmlElement>);
    let mut content_rev = use_signal(|| 0u64);
    let mut resize_guard = use_hook(|| CopyValue::new(None::<dom::Resizes>));

    let on_content_mount = use_callback(move |event: MountedEvent| {
        resize_guard.set(None);
        if !BROWSER {
            return;
        }
        let Some(node) = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>())
        else {
            return;
        };
        let observer = dom::Resizes::new(move |_| {
            let next = content_rev.peek().wrapping_add(1);
            content_rev.set(next);
        });
        if let Some(ref obs) = observer {
            obs.observe(&node);
        }
        resize_guard.set(observer);
    });

    rsx! {
        div { class: "v-motion-drawer__body-region",
            div {
                class: "v-motion-drawer__body",
                "data-lenis-prevent": "true",
                onmounted: move |event: MountedEvent| {
                    body_el.set(
                        event
                            .data()
                            .downcast::<web_sys::Element>()
                            .map(|el| el.clone().unchecked_into::<HtmlElement>()),
                    );
                },
                div { onmounted: on_content_mount, {children} }
            }
            ElementScrollBar {
                scroll_element: body_el,
                refresh_key: content_rev,
                "aria-label": "Drawer scroll position",
                "data-no-drawer-drag": "true",
            }
        }
    }
}

#[component]
fn StackPanels(
    group_id: String,
    panels: Vec<MotionDrawerPanel>,
    value: ReadSignal<Option<String>>,
    default_value: Option<String>,
    on_value_change: Callback<String>,
    motion_enabled: ReadSignal<bool>,
    animation_config: Option<MotionDrawerAnimationConfig>,
    stagger: f64,
    direction: TextDirection,
    physical: MotionDrawerPhysicalSide,
    close_label: String,
    dismiss: Callback<()>,
) -> Element {
    let panel_meta: Vec<(String, bool)> = panels
        .iter()
        .map(|p| (p.value.clone(), p.disabled))
        .collect();
    let fallback = panel_meta.iter().find(|(_, d)| !*d).map(|(v, _)| v.clone());
    let initial_local = match &default_value {
        Some(v) if panel_meta.iter().any(|(pv, d)| !*d && pv == v) => Some(v.clone()),
        _ => fallback.clone(),
    };
    let mut local_value = use_signal(move || initial_local);

    let panel_values_memo: Vec<String> = panel_meta.iter().map(|(v, _)| v.clone()).collect();
    let fallback_memo = fallback.clone();
    let active_value_memo = use_memo(move || {
        let controlled = value();
        match controlled {
            Some(ref v) if panel_values_memo.iter().any(|pv| pv == v) => Some(v.clone()),
            _ => {
                let local = local_value();
                match local {
                    Some(ref v) if panel_values_memo.iter().any(|pv| pv == v) => Some(v.clone()),
                    _ => fallback_memo.clone(),
                }
            }
        }
    });
    let panel_values_idx: Vec<String> = panel_meta.iter().map(|(v, _)| v.clone()).collect();
    let active_index_memo = use_memo(move || {
        active_value_memo()
            .as_ref()
            .and_then(|v| panel_values_idx.iter().position(|pv| pv == v))
            .unwrap_or(0)
    });
    let active_value = active_value_memo();
    let active_index = active_index_memo();
    let active_panel_disabled = panels.get(active_index).is_some_and(|p| p.disabled);
    let focus_value = if active_panel_disabled {
        fallback.clone()
    } else {
        active_value.clone()
    };

    let mut deck_el = use_signal(|| None::<HtmlElement>);
    let mut deck_size = use_signal(|| (0.0_f64, 0.0_f64, 48.0_f64));
    let mut deck_resize = use_hook(|| CopyValue::new(None::<dom::Resizes>));
    let mut tab_els = use_signal(|| vec![None::<HtmlElement>; panels.len()]);
    let mut card_els = use_signal(|| vec![None::<HtmlElement>; panels.len()]);
    let mut revealed_count = use_signal(|| {
        if BROWSER && *motion_enabled.peek() {
            0usize
        } else {
            panels.len()
        }
    });
    let mut reveal_timers = use_hook(|| CopyValue::new(Vec::<Timer>::new()));
    let mut card_anims = use_hook(|| CopyValue::new(Vec::<Option<Rc<PanelAnim>>>::new()));

    let panel_count = panels.len();
    use_effect(move || {
        reveal_timers.set(Vec::new());
        if !BROWSER || !motion_enabled() {
            revealed_count.set(panel_count);
            return;
        }
        let mut timers = Vec::with_capacity(panel_count + 1);
        timers.push(timer::after(0.0, move || {
            revealed_count.set(0);
        }));
        for idx in 0..panel_count {
            let delay_ms = idx as f64 * stagger * 1000.0;
            timers.push(timer::after(delay_ms, move || {
                let next = (*revealed_count.peek()).max(idx + 1);
                revealed_count.set(next);
            }));
        }
        reveal_timers.set(timers);
    });

    let on_deck_mount = use_callback(move |event: MountedEvent| {
        deck_resize.set(None);
        let Some(node) = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>())
        else {
            return;
        };
        if BROWSER {
            let mut measure = {
                let node = node.clone();
                move || {
                    let rect = node.get_bounding_client_rect();
                    let tab_h = if dom::media("(max-width: 480px)").is_some_and(|m| m.matches()) {
                        64.0
                    } else {
                        48.0
                    };
                    let next = (rect.width(), rect.height(), tab_h);
                    if *deck_size.peek() != next {
                        deck_size.set(next);
                    }
                }
            };
            measure();
            let obs = dom::Resizes::new(move |_| measure());
            if let Some(ref obs) = obs {
                obs.observe(&node);
            }
            deck_resize.set(obs);
        }
        deck_el.set(Some(node));
    });

    // Drive card entrance and active-switch spring animations directly on DOM.
    use_effect(move || {
        if !BROWSER {
            return;
        }
        let enabled_now = motion_enabled();
        let revealed = revealed_count();
        let cur_active_index = active_index_memo();
        let (dw, dh, _) = deck_size();
        let transition = spring_transition(animation_config, enabled_now);
        let edge = match physical {
            MotionDrawerPhysicalSide::Left => -1.0,
            MotionDrawerPhysicalSide::Right => 1.0,
        };
        let cards = card_els();
        let mut anims = card_anims.peek().clone();
        anims.resize(cards.len(), None);
        for (idx, el_opt) in cards.into_iter().enumerate() {
            let Some(el) = el_opt else {
                continue;
            };
            let is_active = idx == cur_active_index;
            let entered = stack_card_pose(
                idx,
                cur_active_index,
                panel_count,
                dw,
                dh,
                physical,
                is_active,
            );
            let concealed = CardPose {
                x: edge * (48.0 + idx as f64 * 10.0),
                opacity: 0.0,
                ..entered
            };
            let target = if !enabled_now || revealed > idx {
                entered
            } else {
                concealed
            };
            let anim = match anims[idx].clone() {
                Some(existing) => existing,
                None => {
                    let initial = if enabled_now { concealed } else { entered };
                    let created = Rc::new(PanelAnim::new(el, initial));
                    anims[idx] = Some(created.clone());
                    created
                }
            };
            anim.to(target, transition, None);
        }
        card_anims.set(anims);
    });

    let panel_values_and_disabled: Vec<(String, bool)> = panels
        .iter()
        .map(|p| (p.value.clone(), p.disabled))
        .collect();
    let select_panel = use_callback(move |(idx, target_val): (usize, String)| {
        let Some((v, disabled)) = panel_values_and_disabled.get(idx) else {
            return;
        };
        if *disabled || v != &target_val {
            return;
        }
        if value.peek().is_none() {
            local_value.set(Some(target_val.clone()));
        }
        on_value_change.call(target_val);
    });

    let (deck_w, deck_h, tab_h) = deck_size();
    let outline_w = if deck_w > 0.0 { deck_w } else { 540.0 };
    let outline_h = if deck_h > 0.0 { deck_h } else { 720.0 };
    let view_box = format!("0 0 {} {}", fmt_num(outline_w), fmt_num(outline_h));

    let disabled_flags: Vec<bool> = panels.iter().map(|p| p.disabled).collect();
    let values_for_keys: Vec<String> = panels.iter().map(|p| p.value.clone()).collect();

    rsx! {
        div { class: "v-motion-drawer__stack",
            div {
                class: "v-motion-drawer__stack-deck",
                role: "tablist",
                aria_orientation: "horizontal",
                onmounted: on_deck_mount,
                for (index, item) in panels.into_iter().enumerate() {
                    {
                        let active = active_value.as_deref() == Some(item.value.as_str());
                        let tab_id = format!("{group_id}-tab-{index}");
                        let pane_id = format!("{group_id}-pane-{index}");
                        let raw_depth = (index + panel_count - active_index) % panel_count;
                        let depth = if active {
                            0
                        } else if raw_depth == 0 {
                            panel_count
                        } else {
                            raw_depth
                        };
                        let z_index = if active {
                            panel_count + 1
                        } else {
                            panel_count.saturating_sub(depth)
                        };
                        let card_style = format!(
                            "z-index:{z_index};--stack-tab-index:{index};--stack-tab-count:{panel_count}"
                        );
                        let outline_index = if direction == TextDirection::Rtl {
                            panel_count - 1 - index
                        } else {
                            index
                        };
                        let path_d = stack_outline(outline_w, outline_h, outline_index, panel_count, tab_h);
                        let tab_index = if !item.disabled && focus_value.as_deref() == Some(item.value.as_str()) {
                            "0"
                        } else {
                            "-1"
                        };
                        let item_value_click = item.value.clone();
                        let disabled_flags_key = disabled_flags.clone();
                        let values_key = values_for_keys.clone();
                        let mut pane_attrs = vec![
                            Attribute::new("id", pane_id.clone(), None, false),
                            Attribute::new("role", "tabpanel", None, false),
                            Attribute::new("aria-labelledby", tab_id.clone(), None, false),
                            Attribute::new(
                                "aria-hidden",
                                if !active { "true" } else { "false" },
                                None,
                                false,
                            ),
                            Attribute::new(
                                "class",
                                "v-motion-drawer__stack-pane-scroll",
                                None,
                                false,
                            ),
                            Attribute::new("data-lenis-prevent", "true", None, false),
                        ];
                        if !active {
                            pane_attrs.push(Attribute::new("inert", true, None, false));
                            pane_attrs.push(Attribute::new("hidden", true, None, false));
                        }
                        let vp_attrs = vec![Attribute::new(
                            "aria-label",
                            format!("{} content", item.label),
                            None,
                            false,
                        )];
                        rsx! {
                            section {
                                key: "{item.value}",
                                "data-stack-card": "",
                                "data-active": if active { "true" } else { "false" },
                                role: "presentation",
                                class: "v-motion-drawer__stack-card",
                                style: card_style,
                                onmounted: move |event: MountedEvent| {
                                    let el = event
                                        .data()
                                        .downcast::<web_sys::Element>()
                                        .map(|el| el.clone().unchecked_into::<HtmlElement>());
                                    let mut list = card_els.write();
                                    if index < list.len() {
                                        list[index] = el;
                                    }
                                },
                                svg {
                                    class: "v-motion-drawer__stack-outline",
                                    view_box: "{view_box}",
                                    preserve_aspect_ratio: "none",
                                    "aria-hidden": "true",
                                    "focusable": "false",
                                    path {
                                        d: "{path_d}",
                                        "vector-effect": "non-scaling-stroke",
                                    }
                                }
                                button {
                                    id: "{tab_id}",
                                    r#type: "button",
                                    role: "tab",
                                    class: "v-motion-drawer__stack-tab",
                                    aria_selected: if active { "true" } else { "false" },
                                    aria_controls: "{pane_id}",
                                    tabindex: tab_index,
                                    disabled: item.disabled,
                                    onmounted: move |event: MountedEvent| {
                                        let el = event
                                            .data()
                                            .downcast::<web_sys::Element>()
                                            .map(|el| el.clone().unchecked_into::<HtmlElement>());
                                        let mut list = tab_els.write();
                                        if index < list.len() {
                                            list[index] = el;
                                        }
                                    },
                                    onclick: move |_: MouseEvent| {
                                        select_panel.call((index, item_value_click.clone()));
                                    },
                                    onkeydown: move |event: KeyboardEvent| {
                                        let rtl_step: isize = if direction == TextDirection::Rtl { -1 } else { 1 };
                                        let target_idx = match event.key() {
                                            Key::ArrowDown => next_enabled_index(&disabled_flags_key, index, 1),
                                            Key::ArrowUp => next_enabled_index(&disabled_flags_key, index, -1),
                                            Key::ArrowRight => next_enabled_index(&disabled_flags_key, index, rtl_step),
                                            Key::ArrowLeft => next_enabled_index(&disabled_flags_key, index, -rtl_step),
                                            Key::Home => disabled_flags_key.iter().position(|d| !*d),
                                            Key::End => disabled_flags_key.iter().rposition(|d| !*d),
                                            _ => None,
                                        };
                                        if let Some(next_idx) = target_idx {
                                            event.prevent_default();
                                            if let Some(el) = tab_els.peek().get(next_idx).and_then(Clone::clone) {
                                                let _ = el.focus();
                                            }
                                            if let Some(next_val) = values_key.get(next_idx).cloned() {
                                                select_panel.call((next_idx, next_val));
                                            }
                                        }
                                    },
                                    span { "{item.label}" }
                                }
                                div { class: "v-motion-drawer__stack-card-surface",
                                    if active {
                                        div { class: "v-motion-drawer__stack-card-header",
                                            h2 { class: "v-motion-drawer__stack-card-title",
                                                if let Some(icon) = item.icon {
                                                    span {
                                                        class: "v-motion-drawer__stack-icon",
                                                        "aria-hidden": "true",
                                                        {icon}
                                                    }
                                                }
                                                span { "{item.label}" }
                                            }
                                            DrawerCloseButton { close_label: close_label.clone(), dismiss }
                                        }
                                    }
                                    ScrollArea {
                                        variant: ScrollAreaVariant::Plain,
                                        viewport_attributes: vp_attrs,
                                        attributes: pane_attrs,
                                        {item.children}
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn next_enabled_index(disabled: &[bool], from: usize, step: isize) -> Option<usize> {
    let len = disabled.len();
    if len == 0 {
        return None;
    }
    for distance in 1..=len {
        let raw = from as isize + step * distance as isize;
        let idx = raw.rem_euclid(len as isize) as usize;
        if !disabled[idx] {
            return Some(idx);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ported from `upstream/tests/reference-layouts.test.ts`.
    #[test]
    fn drawer_dismiss_requires_movement_toward_its_physical_edge() {
        assert!(should_dismiss_drawer(
            -110.0,
            300.0,
            MotionDrawerPhysicalSide::Left
        ));
        assert!(!should_dismiss_drawer(
            110.0,
            300.0,
            MotionDrawerPhysicalSide::Left
        ));
        assert!(should_dismiss_drawer(
            110.0,
            300.0,
            MotionDrawerPhysicalSide::Right
        ));
        assert!(!should_dismiss_drawer(
            20.0,
            300.0,
            MotionDrawerPhysicalSide::Right
        ));
        assert!(!should_dismiss_drawer(
            f64::NAN,
            300.0,
            MotionDrawerPhysicalSide::Left
        ));
    }

    #[test]
    fn stack_outline_matches_upstream_folder_geometry() {
        let first = stack_outline(540.0, 720.0, 0, 3, 48.0);
        assert!(first.starts_with("M 12 0 H 168 Q 180 0 180 12"));
        assert!(first.contains("V 40 Q 180 48 188 48 H 520 Q 540 48 540 68"));
        assert!(first.ends_with("V 12 Q 0 0 12 0 Z"));

        let middle = stack_outline(540.0, 720.0, 1, 3, 48.0);
        assert!(middle.starts_with("M 192 0 H 348 Q 360 0 360 12"));
        assert!(middle.contains("V 68 Q 0 48 20 48 H 172 Q 180 48 180 40"));

        let last = stack_outline(540.0, 720.0, 2, 3, 48.0);
        assert!(last.starts_with("M 372 0 H 528 Q 540 0 540 12"));
        assert!(!last.contains("H 520 Q 540 48"));
        assert!(last.contains("V 68 Q 0 48 20 48 H 352 Q 360 48 360 40"));
    }

    #[test]
    fn physical_side_resolves_logical_edge_against_direction() {
        assert_eq!(
            resolve_physical_side(MotionDrawerSide::Start, TextDirection::Ltr),
            MotionDrawerPhysicalSide::Left
        );
        assert_eq!(
            resolve_physical_side(MotionDrawerSide::End, TextDirection::Ltr),
            MotionDrawerPhysicalSide::Right
        );
        assert_eq!(
            resolve_physical_side(MotionDrawerSide::Start, TextDirection::Rtl),
            MotionDrawerPhysicalSide::Right
        );
        assert_eq!(
            resolve_physical_side(MotionDrawerSide::End, TextDirection::Rtl),
            MotionDrawerPhysicalSide::Left
        );
    }

    #[test]
    fn bounded_and_next_enabled_index_handle_edge_cases() {
        assert_eq!(bounded(None, 300.0, 200.0, 960.0), 300.0);
        assert_eq!(bounded(Some(f64::NAN), 300.0, 200.0, 960.0), 300.0);
        assert_eq!(bounded(Some(100.0), 300.0, 200.0, 960.0), 200.0);
        assert_eq!(bounded(Some(1200.0), 300.0, 200.0, 960.0), 960.0);

        let flags = [false, true, false, true];
        assert_eq!(next_enabled_index(&flags, 0, 1), Some(2));
        assert_eq!(next_enabled_index(&flags, 2, 1), Some(0));
        assert_eq!(next_enabled_index(&flags, 0, -1), Some(2));
        assert_eq!(next_enabled_index(&[true, true], 0, 1), None);
    }

    #[test]
    fn parse_matrix_translation_handles_2d_3d_and_none() {
        assert_eq!(parse_matrix_translation("none"), (0.0, 0.0));
        assert_eq!(
            parse_matrix_translation("matrix(1, 0, 0, 1, -142.5, 88)"),
            (-142.5, 88.0)
        );
        assert_eq!(
            parse_matrix_translation(
                "matrix3d(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 24.25, -16, 0, 1)"
            ),
            (24.25, -16.0)
        );
    }
}
