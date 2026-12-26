//! Card-to-detail shared-surface modal overlay.
//!
//! Adapted from UI Layout Linear Modal (`linear-modal`, MIT License — Copyright (c) 2024 UI LAYOUT).
//!
//! Exports [`LinearModal`], plus [`LinearModalVariant`].
//!
//! Reuses [`Button`], [`Icon`] and [`ScrollArea`]. Per D5 and D6, this module uses
//! `dioxus_primitives::use_controlled` directly (because `dialog.rs`'s `DialogContext` is private
//! and `LinearModal` mounts its own `.v-linear-modal__overlay` and `.v-linear-modal__detail`
//! surfaces without `data-slot="dialog-overlay"` or `data-slot="dialog-content"`). Both surfaces
//! present in the browser top layer (`popover="manual"`) with the overlay strictly before the
//! detail panel, sharing the LIFO overlay stack (`use_overlay_layer`) for single-layer `Escape`
//! dismissal and modal `Tab` trapping, ref-counted scroll locking (`use_scroll_lock`), body
//! `pointer-events: none` while open, `aria-modal="true"`, and focus capture/return.
//!
//! Shared-layout surface, image and title FLIP geometry runs on [`LiveLane`] using the shared
//! choreography timing, and snaps immediately with `transform: none` under reduced motion, Motion
//! Off, hidden tabs, or when the card is offscreen.

use super::{Button, ButtonVariant, Icon, ScrollArea, ScrollAreaType, ScrollAreaVariant, icons};
use crate::{
    attributes::merge,
    motion::{
        BROWSER, OverlayLayerConfig,
        animation::Transition,
        browser::{
            dom::{self, StyleExt},
            lane::LiveLane,
            overlay::call_popover_method,
            timer::{self, Timer},
        },
        capture_active_element,
        choreography::ease,
        focus_first_or_self, restore_focus, use_choreography, use_overlay_layer, use_scroll_lock,
        use_top_layer,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::{
    cell::RefCell,
    rc::Rc,
    sync::atomic::{AtomicUsize, Ordering},
};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

static NEXT_LINEAR_MODAL_ID: AtomicUsize = AtomicUsize::new(1);

const CARD_RADIUS: f64 = 24.0;
const DETAIL_RADIUS: f64 = 28.0;
const OVERLAY_DURATION_S: f64 = 0.2;
const CONTENT_DURATION_S: f64 = 0.25;
const CONTENT_ENTER_DELAY_S: f64 = 0.1;
const CONTENT_ENTER_Y: f64 = 16.0;
const CONTENT_EXIT_Y: f64 = 8.0;

struct BodyPointerEventsState {
    count: usize,
    previous: String,
}

thread_local! {
    static BODY_POINTER_EVENTS: RefCell<BodyPointerEventsState> = const {
        RefCell::new(BodyPointerEventsState {
            count: 0,
            previous: String::new(),
        })
    };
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

/// Layout variant for [`LinearModal`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinearModalVariant {
    /// Full-width preview card opening an edge-to-edge hero detail.
    #[default]
    Card,
    /// Horizontal compact trigger card with a thumbnail alongside the summary.
    Compact,
    /// Wider detail dialog with an inset visual framed above centred copy.
    Centered,
}

impl LinearModalVariant {
    /// Returns the `data-variant` attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Compact => "compact",
            Self::Centered => "centered",
        }
    }
}

/// Viewport rectangle used by pure shared-surface FLIP calculations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FlipRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl FlipRect {
    pub(crate) fn cx(self) -> f64 {
        self.x + self.width * 0.5
    }

    pub(crate) fn cy(self) -> f64 {
        self.y + self.height * 0.5
    }

    pub(crate) fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    pub(crate) fn lerp(self, to: Self, progress: f64) -> Self {
        Self {
            x: self.x + (to.x - self.x) * progress,
            y: self.y + (to.y - self.y) * progress,
            width: self.width + (to.width - self.width) * progress,
            height: self.height + (to.height - self.height) * progress,
        }
    }
}

/// Captured geometry for the shared surface, image and title.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LayoutSnapshot {
    surface: FlipRect,
    image: Option<FlipRect>,
    title: Option<FlipRect>,
}

/// Interpolated surface transform and scale-corrected border radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SurfaceTransform {
    pub tx: f64,
    pub ty: f64,
    pub sx: f64,
    pub sy: f64,
    pub radius_x: f64,
    pub radius_y: f64,
}

/// Counter-scaled transform keeping a child element aligned with its interpolated visual rect
/// inside a scaled parent surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ChildTransform {
    pub tx: f64,
    pub ty: f64,
    pub sx: f64,
    pub sy: f64,
}

/// Returns `true` when any portion of `rect` overlaps the visible viewport.
pub(crate) fn rect_in_viewport(rect: FlipRect, viewport_width: f64, viewport_height: f64) -> bool {
    rect.is_valid()
        && viewport_width > 0.0
        && viewport_height > 0.0
        && rect.x + rect.width > 0.0
        && rect.x < viewport_width
        && rect.y + rect.height > 0.0
        && rect.y < viewport_height
}

/// Computes the transform that projects `target` from `source` (`progress = 0`) to rest
/// (`progress = 1`), preserving a visually uniform corner radius.
pub(crate) fn surface_flip(
    source: FlipRect,
    target: FlipRect,
    source_radius: f64,
    target_radius: f64,
    progress: f64,
) -> Option<SurfaceTransform> {
    if !source.is_valid() || !target.is_valid() || !progress.is_finite() {
        return None;
    }
    let current = source.lerp(target, progress);
    let sx = (current.width / target.width).max(0.001);
    let sy = (current.height / target.height).max(0.001);
    let tx = current.cx() - target.cx();
    let ty = current.cy() - target.cy();
    let radius = (source_radius + (target_radius - source_radius) * progress).max(0.0);
    Some(SurfaceTransform {
        tx,
        ty,
        sx,
        sy,
        radius_x: radius / sx,
        radius_y: radius / sy,
    })
}

/// Computes the local transform for a child element (`image` or `title`) so its visual box matches
/// `source.lerp(target, progress)` while its parent carries `parent_transform`.
pub(crate) fn child_flip(
    child_source: FlipRect,
    child_target: FlipRect,
    parent_target: FlipRect,
    parent_transform: SurfaceTransform,
    progress: f64,
) -> Option<ChildTransform> {
    if !child_source.is_valid()
        || !child_target.is_valid()
        || !parent_target.is_valid()
        || !progress.is_finite()
    {
        return None;
    }
    let parent_cur_cx = parent_target.cx() + parent_transform.tx;
    let parent_cur_cy = parent_target.cy() + parent_transform.ty;
    let rel_x = child_target.cx() - parent_target.cx();
    let rel_y = child_target.cy() - parent_target.cy();
    let moved_cx = parent_cur_cx + rel_x * parent_transform.sx;
    let moved_cy = parent_cur_cy + rel_y * parent_transform.sy;
    let moved_w = (child_target.width * parent_transform.sx).max(0.001);
    let moved_h = (child_target.height * parent_transform.sy).max(0.001);
    let child_cur = child_source.lerp(child_target, progress);
    Some(ChildTransform {
        tx: (child_cur.cx() - moved_cx) / parent_transform.sx,
        ty: (child_cur.cy() - moved_cy) / parent_transform.sy,
        sx: (child_cur.width / moved_w).max(0.001),
        sy: (child_cur.height / moved_h).max(0.001),
    })
}

fn state_str(open: bool) -> &'static str {
    if open { "open" } else { "closed" }
}

fn fmt_num(value: f64) -> String {
    let rounded = if value.abs() < 1e-4 { 0.0 } else { value };
    let text = format!("{rounded:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

fn measure_rect(el: &HtmlElement) -> Option<FlipRect> {
    if !BROWSER {
        return None;
    }
    let r = el.get_bounding_client_rect();
    let rect = FlipRect {
        x: r.x(),
        y: r.y(),
        width: r.width(),
        height: r.height(),
    };
    rect.is_valid().then_some(rect)
}

fn viewport_size() -> (f64, f64) {
    if !BROWSER {
        return (0.0, 0.0);
    }
    let Some(window) = dom::window() else {
        return (0.0, 0.0);
    };
    let w = window
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let h = window
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    (w, h)
}

fn clear_transform(el: &HtmlElement) {
    let style = el.style();
    let _ = style.remove_property("transform");
    let _ = style.remove_property("transform-origin");
    let _ = style.remove_property("will-change");
}

fn apply_surface_transform(el: &HtmlElement, st: SurfaceTransform, target: FlipRect) {
    let style = el.style();
    let _ = style.set_property("transform-origin", "50% 50%");
    el.style_to(
        "transform",
        &format!(
            "translate3d({}px, {}px, 0) scale({}, {})",
            fmt_num(st.tx),
            fmt_num(st.ty),
            fmt_num(st.sx),
            fmt_num(st.sy),
        ),
    );
    let rx_pct = (st.radius_x / target.width) * 100.0;
    let ry_pct = (st.radius_y / target.height) * 100.0;
    el.style_to(
        "border-radius",
        &format!("{}% / {}%", fmt_num(rx_pct), fmt_num(ry_pct)),
    );
}

fn apply_child_transform(el: &HtmlElement, ct: ChildTransform) {
    let style = el.style();
    let _ = style.set_property("transform-origin", "50% 50%");
    el.style_to(
        "transform",
        &format!(
            "translate3d({}px, {}px, 0) scale({}, {})",
            fmt_num(ct.tx),
            fmt_num(ct.ty),
            fmt_num(ct.sx),
            fmt_num(ct.sy),
        ),
    );
}

fn clear_surface_rest(
    surface: &HtmlElement,
    image: Option<&HtmlElement>,
    title: Option<&HtmlElement>,
    radius: f64,
) {
    clear_transform(surface);
    surface.style_to("border-radius", &format!("{}px", fmt_num(radius)));
    if let Some(img) = image {
        clear_transform(img);
    }
    if let Some(title) = title {
        clear_transform(title);
    }
}

fn apply_body_reveal(body: &HtmlElement, progress: f64, start_y: f64) {
    let p = progress.clamp(0.0, 1.0);
    body.style_to("opacity", &fmt_num(p));
    let y = start_y * (1.0 - p);
    if y.abs() < 0.01 {
        let _ = body.style().remove_property("transform");
    } else {
        body.style_to("transform", &format!("translate3d(0, {}px, 0)", fmt_num(y)));
    }
}

#[derive(Default)]
struct MotionState {
    generation: u64,
    surface_lane: Option<LiveLane>,
    overlay_lane: Option<LiveLane>,
    body_lane: Option<LiveLane>,
    exit_timer: Option<Timer>,
    pending_open_source: Option<LayoutSnapshot>,
    pending_close_source: Option<LayoutSnapshot>,
    opened_initially: bool,
    exit_overlay_done: bool,
    exit_surface_done: bool,
}

impl MotionState {
    fn stop_all(&mut self) {
        self.surface_lane = None;
        self.overlay_lane = None;
        self.body_lane = None;
        self.exit_timer = None;
    }

    fn next_generation(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.stop_all();
        self.generation
    }
}

fn capture_snapshot(
    surface: Option<&HtmlElement>,
    image: Option<&HtmlElement>,
    title: Option<&HtmlElement>,
) -> Option<LayoutSnapshot> {
    let surface_rect = measure_rect(surface?)?;
    Some(LayoutSnapshot {
        surface: surface_rect,
        image: image.and_then(measure_rect),
        title: title.and_then(measure_rect),
    })
}

fn try_finish_exit(
    state: &Rc<RefCell<MotionState>>,
    generation: u64,
    on_exit_complete: Callback<()>,
) {
    let should_complete = {
        let st = state.borrow();
        st.generation == generation && st.exit_overlay_done && st.exit_surface_done
    };
    if should_complete {
        on_exit_complete.call(());
    }
}

#[allow(clippy::too_many_arguments)]
fn start_open_animation(
    state: Rc<RefCell<MotionState>>,
    detail: HtmlElement,
    hero: Option<HtmlElement>,
    detail_title: Option<HtmlElement>,
    overlay: Option<HtmlElement>,
    body: Option<HtmlElement>,
    transition: Transition,
    quiet: bool,
) {
    let (generation, source, initial) = {
        let mut st = state.borrow_mut();
        let source = st.pending_open_source.take();
        let initial = st.opened_initially;
        st.opened_initially = false;
        let generation = st.next_generation();
        (generation, source, initial)
    };

    // Ensure overlay is promoted strictly before detail so `:popover-open` applies and
    // `getBoundingClientRect()` returns the real viewport box instead of 0×0.
    if let Some(ov) = overlay.as_ref() {
        call_popover_method(ov, "showPopover");
    }
    call_popover_method(&detail, "showPopover");

    let detail_style = detail.style();
    let _ = detail_style.remove_property("visibility");
    detail.style_to("opacity", "1");
    detail.style_to("pointer-events", "auto");

    if initial || quiet || dom::hidden() {
        clear_surface_rest(&detail, hero.as_ref(), detail_title.as_ref(), DETAIL_RADIUS);
        if let Some(ov) = overlay {
            ov.style_to("opacity", "1");
        }
        if let Some(b) = body {
            b.style_to("opacity", "1");
            clear_transform(&b);
        }
        return;
    }

    // Overlay fade-in (0 -> 1, 0.2s).
    if let Some(ov) = overlay {
        ov.style_to("opacity", "0");
        let ov_ref = ov.clone();
        let lane = LiveLane::new(0.0, move |v| {
            ov_ref.style_to("opacity", &fmt_num(v.clamp(0.0, 1.0)));
        });
        let ov_done = ov.clone();
        lane.to(
            1.0,
            Transition::tween(OVERLAY_DURATION_S, ease::OUT),
            move || {
                ov_done.style_to("opacity", "1");
            },
        );
        state.borrow_mut().overlay_lane = Some(lane);
    }

    // Body copy reveal (opacity 0 -> 1, y 16 -> 0, delay 0.1s, duration 0.25s).
    if let Some(b) = body {
        apply_body_reveal(&b, 0.0, CONTENT_ENTER_Y);
        let b_ref = b.clone();
        let lane = LiveLane::new(0.0, move |v| {
            apply_body_reveal(&b_ref, v, CONTENT_ENTER_Y);
        });
        let b_done = b.clone();
        lane.to(
            1.0,
            Transition::tween(CONTENT_DURATION_S, ease::OUT).after(CONTENT_ENTER_DELAY_S),
            move || {
                b_done.style_to("opacity", "1");
                clear_transform(&b_done);
            },
        );
        state.borrow_mut().body_lane = Some(lane);
    }

    // Shared surface / image / title FLIP from card snapshot to detail resting box.
    let (vw, vh) = viewport_size();
    let Some(source) = source.filter(|s| rect_in_viewport(s.surface, vw, vh)) else {
        clear_surface_rest(&detail, hero.as_ref(), detail_title.as_ref(), DETAIL_RADIUS);
        return;
    };

    clear_surface_rest(&detail, hero.as_ref(), detail_title.as_ref(), DETAIL_RADIUS);
    let Some(target) = capture_snapshot(Some(&detail), hero.as_ref(), detail_title.as_ref()) else {
        return;
    };

    let paint = {
        let detail = detail.clone();
        let hero = hero.clone();
        let detail_title = detail_title.clone();
        move |v: f64| {
            let p = v / 1000.0;
            if let Some(st) = surface_flip(
                source.surface,
                target.surface,
                CARD_RADIUS,
                DETAIL_RADIUS,
                p,
            ) {
                apply_surface_transform(&detail, st, target.surface);
                if let (Some(img_el), Some(img_src), Some(img_dst)) =
                    (hero.as_ref(), source.image, target.image)
                    && let Some(ct) = child_flip(img_src, img_dst, target.surface, st, p)
                {
                    apply_child_transform(img_el, ct);
                }
                if let (Some(title_el), Some(title_src), Some(title_dst)) =
                    (detail_title.as_ref(), source.title, target.title)
                    && let Some(ct) = child_flip(title_src, title_dst, target.surface, st, p)
                {
                    apply_child_transform(title_el, ct);
                }
            }
        }
    };

    paint(0.0);
    let lane = LiveLane::new(0.0, paint);
    let detail_done = detail.clone();
    let hero_done = hero.clone();
    let title_done = detail_title.clone();
    let state_done = state.clone();
    lane.to(1000.0, transition, move || {
        if state_done.borrow().generation == generation {
            clear_surface_rest(
                &detail_done,
                hero_done.as_ref(),
                title_done.as_ref(),
                DETAIL_RADIUS,
            );
        }
    });
    state.borrow_mut().surface_lane = Some(lane);
}

#[allow(clippy::too_many_arguments)]
fn start_close_animation(
    state: Rc<RefCell<MotionState>>,
    card: Option<HtmlElement>,
    card_img: Option<HtmlElement>,
    card_title: Option<HtmlElement>,
    detail: Option<HtmlElement>,
    overlay: Option<HtmlElement>,
    body: Option<HtmlElement>,
    transition: Transition,
    quiet: bool,
    on_exit_complete: Callback<()>,
) {
    let (generation, source) = {
        let mut st = state.borrow_mut();
        let source = st.pending_close_source.take();
        let generation = st.next_generation();
        st.exit_overlay_done = false;
        st.exit_surface_done = false;
        (generation, source)
    };

    if quiet || dom::hidden() {
        if let Some(c) = card.as_ref() {
            clear_surface_rest(c, card_img.as_ref(), card_title.as_ref(), CARD_RADIUS);
            c.style_to("opacity", "1");
        }
        if let Some(d) = detail.as_ref() {
            d.style_to("opacity", "0");
            d.style_to("pointer-events", "none");
        }
        if let Some(o) = overlay.as_ref() {
            o.style_to("opacity", "0");
        }
        state.borrow_mut().exit_overlay_done = true;
        state.borrow_mut().exit_surface_done = true;
        // Defer unmount by one macrotask so a backdrop click's trailing mousedown still hits the
        // overlay's prevent_default() and does not blur the restored trigger focus to <body>.
        let state_done = state.clone();
        let exit_timer = timer::after(0.0, move || {
            try_finish_exit(&state_done, generation, on_exit_complete);
        });
        state.borrow_mut().exit_timer = Some(exit_timer);
        return;
    }

    // Hide the exiting dialog surface immediately while the card flies back into place so
    // the returning card geometry is tracked and visible without a duplicate snapshot on top.
    if let Some(b) = body.as_ref() {
        apply_body_reveal(b, 0.0, CONTENT_EXIT_Y);
    }
    if let Some(d) = detail.as_ref() {
        d.style_to("opacity", "0");
        d.style_to("pointer-events", "none");
    }

    // Overlay fade-out from its current opacity to 0 (0.2s).
    if let Some(ov) = overlay {
        let start_opacity = ov
            .style()
            .get_property_value("opacity")
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(1.0)
            .clamp(0.0, 1.0);
        let ov_ref = ov.clone();
        let lane = LiveLane::new(start_opacity, move |v| {
            ov_ref.style_to("opacity", &fmt_num(v.clamp(0.0, 1.0)));
        });
        let ov_done = ov.clone();
        let state_done = state.clone();
        lane.to(
            0.0,
            Transition::tween(OVERLAY_DURATION_S, ease::OUT),
            move || {
                ov_done.style_to("opacity", "0");
                state_done.borrow_mut().exit_overlay_done = true;
                try_finish_exit(&state_done, generation, on_exit_complete);
            },
        );
        state.borrow_mut().overlay_lane = Some(lane);
    } else {
        state.borrow_mut().exit_overlay_done = true;
    }

    // Reverse FLIP on the trigger card from the detail's live visual rect back to rest.
    let (vw, vh) = viewport_size();
    let Some(card) = card else {
        state.borrow_mut().exit_surface_done = true;
        try_finish_exit(&state, generation, on_exit_complete);
        return;
    };
    card.style_to("opacity", "1");
    clear_surface_rest(&card, card_img.as_ref(), card_title.as_ref(), CARD_RADIUS);

    let target = capture_snapshot(Some(&card), card_img.as_ref(), card_title.as_ref());
    let Some((source, target)) = source
        .zip(target)
        .filter(|(_, dst)| rect_in_viewport(dst.surface, vw, vh))
    else {
        state.borrow_mut().exit_surface_done = true;
        try_finish_exit(&state, generation, on_exit_complete);
        return;
    };

    let paint = {
        let card = card.clone();
        let card_img = card_img.clone();
        let card_title = card_title.clone();
        move |v: f64| {
            let p = v / 1000.0;
            if let Some(st) = surface_flip(
                source.surface,
                target.surface,
                DETAIL_RADIUS,
                CARD_RADIUS,
                p,
            ) {
                apply_surface_transform(&card, st, target.surface);
                if let (Some(img_el), Some(img_src), Some(img_dst)) =
                    (card_img.as_ref(), source.image, target.image)
                    && let Some(ct) = child_flip(img_src, img_dst, target.surface, st, p)
                {
                    apply_child_transform(img_el, ct);
                }
                if let (Some(title_el), Some(title_src), Some(title_dst)) =
                    (card_title.as_ref(), source.title, target.title)
                    && let Some(ct) = child_flip(title_src, title_dst, target.surface, st, p)
                {
                    apply_child_transform(title_el, ct);
                }
            }
        }
    };

    paint(0.0);
    let lane = LiveLane::new(0.0, paint);
    let card_done = card.clone();
    let img_done = card_img.clone();
    let title_done = card_title.clone();
    let state_done = state.clone();
    lane.to(1000.0, transition, move || {
        if state_done.borrow().generation == generation {
            clear_surface_rest(
                &card_done,
                img_done.as_ref(),
                title_done.as_ref(),
                CARD_RADIUS,
            );
            state_done.borrow_mut().exit_surface_done = true;
            try_finish_exit(&state_done, generation, on_exit_complete);
        }
    });
    state.borrow_mut().surface_lane = Some(lane);
}

#[derive(Clone, Copy)]
struct LinearModalContext {
    content_id: Memo<String>,
    title_id: Memo<String>,
    description_id: Memo<String>,
    open: Memo<bool>,
    set_open: Callback<bool>,
    card_el: Signal<Option<HtmlElement>>,
    overlay_el: Signal<Option<HtmlElement>>,
    detail_el: Signal<Option<HtmlElement>>,
    hero_img_el: Signal<Option<HtmlElement>>,
    detail_title_el: Signal<Option<HtmlElement>>,
    body_el: Signal<Option<HtmlElement>>,
    opener_focus: Signal<Option<HtmlElement>>,
}

fn return_focus(mut ctx: LinearModalContext) {
    let opener = ctx
        .opener_focus
        .write()
        .take()
        .or_else(|| ctx.card_el.peek().clone());
    if let Some(el) = opener {
        restore_focus(&el);
    }
}

fn return_focus_on_drop(mut ctx: LinearModalContext) {
    let opener = ctx
        .opener_focus
        .try_write()
        .ok()
        .and_then(|mut slot| slot.take())
        .or_else(|| ctx.card_el.try_read().ok().and_then(|c| c.clone()));
    if let Some(el) = opener {
        restore_focus(&el);
    }
}

/// Interactive preview card that expands through a shared-surface modal transition into a
/// scrollable detail dialog.
#[component]
pub fn LinearModal(
    /// Heading shown on both the trigger card and the expanded modal.
    title: String,
    /// Summary shown on both the trigger card and the expanded modal.
    description: String,
    /// Image URL shared between the card thumbnail and modal hero.
    src: String,
    /// Alternative text describing the shared image.
    alt: String,
    /// Optional uppercase edition or study label shown above the card title.
    eyebrow: Option<String>,
    /// Controlled open state.
    open: ReadSignal<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the modal requests to open or close.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Layout preset (`card`, `compact` or `centered`).
    #[props(default)]
    variant: LinearModalVariant,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base_id = use_hook(|| NEXT_LINEAR_MODAL_ID.fetch_add(1, Ordering::Relaxed));
    let content_id = use_memo(move || format!("cojeev-linear-modal-{base_id}"));
    let title_id = use_memo(move || format!("cojeev-linear-modal-{base_id}-title"));
    let description_id = use_memo(move || format!("cojeev-linear-modal-{base_id}-description"));

    let (is_open, set_open) = use_controlled(open, default_open, on_open_change);
    let mut mounted = use_signal(|| *is_open.peek());
    let timing = use_choreography();
    let quiet = timing().quiet;

    let mut card_el = use_signal(|| None::<HtmlElement>);
    let mut card_img_el = use_signal(|| None::<HtmlElement>);
    let mut card_title_el = use_signal(|| None::<HtmlElement>);
    let overlay_el = use_signal(|| None::<HtmlElement>);
    let detail_el = use_signal(|| None::<HtmlElement>);
    let hero_img_el = use_signal(|| None::<HtmlElement>);
    let detail_title_el = use_signal(|| None::<HtmlElement>);
    let body_el = use_signal(|| None::<HtmlElement>);
    let mut opener_focus = use_signal(|| None::<HtmlElement>);
    let motion = use_hook(|| {
        CopyValue::new(Rc::new(RefCell::new(MotionState {
            opened_initially: *is_open.peek(),
            ..MotionState::default()
        })))
    });

    let ctx = LinearModalContext {
        content_id,
        title_id,
        description_id,
        open: is_open,
        set_open,
        card_el,
        overlay_el,
        detail_el,
        hero_img_el,
        detail_title_el,
        body_el,
        opener_focus,
    };
    use_context_provider(|| ctx);

    let on_exit_complete = use_callback(move |()| {
        if !*is_open.peek() {
            mounted.set(false);
        }
    });

    // Keep detail mounted while open and drive open/close transitions when `is_open` flips.
    let mut was_open = use_hook(|| CopyValue::new(*is_open.peek()));
    use_effect(move || {
        let now_open = is_open();
        let prev_open = was_open.replace(now_open);

        if now_open {
            if !prev_open {
                // Capture card geometry when transitioning closed -> open (covers controlled opens).
                if BROWSER && motion.peek().borrow().pending_open_source.is_none() {
                    let snap = capture_snapshot(
                        card_el.peek().as_ref(),
                        card_img_el.peek().as_ref(),
                        card_title_el.peek().as_ref(),
                    );
                    motion.peek().borrow_mut().pending_open_source = snap;
                }
                if let Some(card) = card_el.peek().as_ref() {
                    clear_surface_rest(
                        card,
                        card_img_el.peek().as_ref(),
                        card_title_el.peek().as_ref(),
                        CARD_RADIUS,
                    );
                    card.style_to("opacity", "0");
                }
            }
            if !*mounted.peek() {
                mounted.set(true);
            }
        } else if prev_open {
            if BROWSER {
                let snap = capture_snapshot(
                    detail_el.peek().as_ref(),
                    hero_img_el.peek().as_ref(),
                    detail_title_el.peek().as_ref(),
                );
                let state = motion.peek().clone();
                state.borrow_mut().pending_close_source = snap;
                let chor = *timing.peek();
                start_close_animation(
                    state,
                    card_el.peek().clone(),
                    card_img_el.peek().clone(),
                    card_title_el.peek().clone(),
                    detail_el.peek().clone(),
                    overlay_el.peek().clone(),
                    body_el.peek().clone(),
                    chor.transition,
                    chor.quiet,
                    on_exit_complete,
                );
                return_focus(ctx);
            } else {
                mounted.set(false);
            }
        }
    });

    // Trigger open animation once the portal content elements mount (or on rapid reopen while mounted).
    let mut animated_for_open = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let now_open = is_open();
        let (Some(detail), Some(overlay), Some(hero), Some(detail_title), Some(body)) = (
            detail_el(),
            overlay_el(),
            hero_img_el(),
            detail_title_el(),
            body_el(),
        ) else {
            if !now_open {
                animated_for_open.set(false);
            }
            return;
        };
        if !now_open {
            animated_for_open.set(false);
            return;
        }
        if !BROWSER || *animated_for_open.peek() {
            return;
        }
        animated_for_open.set(true);
        let chor = *timing.peek();
        start_open_animation(
            motion.peek().clone(),
            detail,
            Some(hero),
            Some(detail_title),
            Some(overlay),
            Some(body),
            chor.transition,
            chor.quiet,
        );
    });

    use_drop(move || {
        if *was_open.peek() && BROWSER {
            return_focus_on_drop(ctx);
        }
    });

    let on_card_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        card_el.set(el);
    });
    let on_card_img_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        card_img_el.set(el);
    });
    let on_card_title_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        card_title_el.set(el);
    });
    let on_card_click = use_callback(move |_: MouseEvent| {
        if !*is_open.peek() {
            if BROWSER {
                opener_focus.set(capture_active_element());
                let snap = capture_snapshot(
                    card_el.peek().as_ref(),
                    card_img_el.peek().as_ref(),
                    card_title_el.peek().as_ref(),
                );
                let state = motion.peek().clone();
                let mut st = state.borrow_mut();
                st.opened_initially = false;
                st.pending_open_source = snap;
            }
            set_open.call(true);
        } else {
            set_open.call(false);
        }
    });

    let root_base = attributes!(div {
        class: "v-linear-modal",
        "data-slot": "linear-modal",
        "data-variant": variant.as_str(),
        "data-quiet": quiet.then_some("true"),
    });

    let open_now = is_open();
    let controls = open_now.then(|| content_id.read().clone());
    let trigger_style = if open_now {
        "border-radius: 24px; opacity: 0;"
    } else {
        "border-radius: 24px; opacity: 1;"
    };
    let trigger_base = attributes!(button {
        r#type: "button",
        class: "v-linear-modal__card",
        aria_haspopup: "dialog",
        aria_expanded: if open_now { "true" } else { "false" },
        aria_controls: controls,
        aria_label: format!("Read {title}"),
        "data-state": state_str(open_now),
        "data-slot": "dialog-trigger",
        "data-part": "trigger",
        "data-dialog-open": "",
        "data-morph": "none",
        "data-flow": "off",
        style: trigger_style,
        onmounted: on_card_mount,
        onclick: on_card_click,
    });

    let show_portal = mounted() || open_now;

    let trigger_src = src.clone();
    let trigger_alt = alt.clone();
    rsx! {
        div {
            ..merge(vec![root_base, attributes]),
            button {
                ..trigger_base,
                img {
                    class: "v-linear-modal__image",
                    src: trigger_src,
                    alt: trigger_alt,
                    onmounted: on_card_img_mount,
                }
                span {
                    class: "v-linear-modal__summary",
                    if let Some(eyebrow) = eyebrow {
                        span { class: "v-linear-modal__edition", "{eyebrow}" }
                    }
                    strong {
                        onmounted: on_card_title_mount,
                        "{title}"
                    }
                    span { "{description}" }
                    span {
                        class: "v-linear-modal__read",
                        "aria-hidden": "true",
                        "Take a closer look "
                        Icon { icon: icons::PLUS }
                    }
                }
            }
            if show_portal {
                LinearModalPortal {
                    title,
                    description,
                    src,
                    alt,
                    variant,
                    children,
                }
            }
        }
    }
}

#[component]
fn LinearModalPortal(
    title: String,
    description: String,
    src: String,
    alt: String,
    variant: LinearModalVariant,
    children: Element,
) -> Element {
    let mut ctx = use_context::<LinearModalContext>();
    let is_open = (ctx.open)();
    let open_signal: ReadSignal<bool> = ctx.open.into();

    // Show overlay strictly before detail content in the browser top layer.
    let overlay_top_active = use_memo(move || (ctx.overlay_el)().is_some());
    let detail_top_active =
        use_memo(move || (ctx.overlay_el)().is_some() && (ctx.detail_el)().is_some());
    use_top_layer(ctx.overlay_el.into(), overlay_top_active.into());
    use_top_layer(ctx.detail_el.into(), detail_top_active.into());

    // Lock body scroll and disable pointer events behind the open modal.
    use_scroll_lock(open_signal);
    use_body_pointer_events_none(open_signal);

    // Auto-focus first tabbable descendant (or detail section) when opening.
    let mut auto_focused = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let open = (ctx.open)();
        let Some(detail) = (ctx.detail_el)() else {
            return;
        };
        if !BROWSER {
            return;
        }
        if open && !*auto_focused.peek() {
            auto_focused.set(true);
            if ctx.opener_focus.peek().is_none()
                && let Some(active) = capture_active_element()
                && !detail.contains(Some(&active))
            {
                ctx.opener_focus.set(Some(active));
            }
            focus_first_or_self(&detail);
        } else if !open {
            auto_focused.set(false);
        }
    });

    // Shared LIFO overlay stack: single-layer Escape dismissal, modal Tab trap, outside dismiss.
    let on_escape = use_callback(move |()| {
        ctx.set_open.call(false);
    });
    let on_outside_pointer = use_callback(move |_is_right_click: bool| {
        ctx.set_open.call(false);
    });
    use_overlay_layer(
        open_signal,
        ctx.detail_el.into(),
        Some(ctx.card_el.into()),
        OverlayLayerConfig {
            modal: true,
            close_on_escape: true,
            close_on_outside_pointer: true,
            ignore_toast_viewport: true,
        },
        on_escape,
        on_outside_pointer,
    );

    let on_overlay_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.overlay_el.set(el);
    });
    let on_detail_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.detail_el.set(el);
    });
    let on_hero_img_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.hero_img_el.set(el);
    });
    let on_detail_title_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.detail_title_el.set(el);
    });
    let on_body_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        ctx.body_el.set(el);
    });
    let on_close_click = use_callback(move |_: MouseEvent| {
        ctx.set_open.call(false);
    });

    use_drop(move || {
        let _ = ctx.overlay_el.try_write().map(|mut s| *s = None);
        let _ = ctx.detail_el.try_write().map(|mut s| *s = None);
        let _ = ctx.hero_img_el.try_write().map(|mut s| *s = None);
        let _ = ctx.detail_title_el.try_write().map(|mut s| *s = None);
        let _ = ctx.body_el.try_write().map(|mut s| *s = None);
    });

    let title_id = (ctx.title_id)();
    let description_id = (ctx.description_id)();
    let labelledby = title_id.clone();
    let describedby = description_id.clone();
    let detail_style = if is_open {
        "border-radius: 28px; pointer-events: auto;"
    } else {
        "border-radius: 28px; pointer-events: none; opacity: 0;"
    };
    let overlay_style = if is_open {
        "pointer-events: auto; opacity: 1;"
    } else {
        "pointer-events: auto; opacity: 0;"
    };

    rsx! {
        div {
            class: "v-linear-modal__overlay",
            "data-state": state_str(is_open),
            "data-aria-hidden": "true",
            "aria-hidden": "true",
            popover: "manual",
            style: overlay_style,
            onmounted: on_overlay_mount,
            // Keep focus on the restored trigger when clicking the scrim to dismiss.
            onmousedown: move |event: MouseEvent| event.prevent_default(),
        }
        section {
            id: (ctx.content_id)(),
            class: "v-linear-modal__detail",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: labelledby,
            aria_describedby: describedby,
            tabindex: "-1",
            "data-variant": variant.as_str(),
            "data-morph": "none",
            "data-flow": "off",
            "data-state": state_str(is_open),
            popover: "manual",
            style: detail_style,
            onmounted: on_detail_mount,
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                r#type: ScrollAreaType::Always,
                attributes: attributes!(div {
                    class: "v-linear-modal__scroll",
                    "aria-label": "Study detail",
                }),
                viewport_attributes: attributes!(div {
                    tabindex: "-1",
                }),
                img {
                    class: "v-linear-modal__hero",
                    src: src,
                    alt: alt,
                    onmounted: on_hero_img_mount,
                }
                div {
                    class: "v-linear-modal__content",
                    h2 {
                        id: title_id,
                        class: "v-section",
                        "data-slot": "dialog-title",
                        "data-part": "title",
                        onmounted: on_detail_title_mount,
                        "{title}"
                    }
                    div {
                        style: if is_open { "opacity: 1;" } else { "opacity: 0;" },
                        onmounted: on_body_mount,
                        p {
                            id: description_id,
                            class: "v-body-2",
                            "data-slot": "dialog-description",
                            "data-part": "description",
                            "{description}"
                        }
                        div {
                            class: "v-linear-modal__story",
                            {children}
                        }
                    }
                }
            }
            Button {
                variant: ButtonVariant::Secondary,
                attributes: attributes!(button {
                    r#type: "button",
                    class: "v-linear-modal__close",
                    "aria-label": "Close detail",
                    "data-slot": "dialog-close",
                    "data-part": "close",
                    "data-close": "",
                    onclick: on_close_click,
                }),
                Icon { icon: icons::X }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f64, y: f64, width: f64, height: f64) -> FlipRect {
        FlipRect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn surface_flip_matches_source_at_zero_and_target_at_one() {
        let src = rect(20.0, 40.0, 400.0, 300.0);
        let dst = rect(100.0, 80.0, 760.0, 620.0);

        let start = surface_flip(src, dst, CARD_RADIUS, DETAIL_RADIUS, 0.0).unwrap();
        assert!((start.tx - (src.cx() - dst.cx())).abs() < 1e-9);
        assert!((start.ty - (src.cy() - dst.cy())).abs() < 1e-9);
        assert!((start.sx - src.width / dst.width).abs() < 1e-9);
        assert!((start.sy - src.height / dst.height).abs() < 1e-9);
        assert!((start.radius_x * start.sx - CARD_RADIUS).abs() < 1e-9);
        assert!((start.radius_y * start.sy - CARD_RADIUS).abs() < 1e-9);

        let end = surface_flip(src, dst, CARD_RADIUS, DETAIL_RADIUS, 1.0).unwrap();
        assert!(end.tx.abs() < 1e-9);
        assert!(end.ty.abs() < 1e-9);
        assert!((end.sx - 1.0).abs() < 1e-9);
        assert!((end.sy - 1.0).abs() < 1e-9);
        assert!((end.radius_x - DETAIL_RADIUS).abs() < 1e-9);
        assert!((end.radius_y - DETAIL_RADIUS).abs() < 1e-9);
    }

    #[test]
    fn child_flip_preserves_visual_box_under_scaled_parent() {
        let parent_src = rect(40.0, 60.0, 440.0, 380.0);
        let parent_dst = rect(260.0, 80.0, 760.0, 640.0);
        let child_src = rect(40.0, 60.0, 440.0, 240.0);
        let child_dst = rect(260.0, 80.0, 760.0, 320.0);

        for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let st =
                surface_flip(parent_src, parent_dst, CARD_RADIUS, DETAIL_RADIUS, progress).unwrap();
            let ct = child_flip(child_src, child_dst, parent_dst, st, progress).unwrap();
            let expected = child_src.lerp(child_dst, progress);

            let parent_cur_cx = parent_dst.cx() + st.tx;
            let parent_cur_cy = parent_dst.cy() + st.ty;
            let rel_x = child_dst.cx() - parent_dst.cx();
            let rel_y = child_dst.cy() - parent_dst.cy();
            let visual_cx = parent_cur_cx + (rel_x + ct.tx) * st.sx;
            let visual_cy = parent_cur_cy + (rel_y + ct.ty) * st.sy;
            let visual_w = child_dst.width * ct.sx * st.sx;
            let visual_h = child_dst.height * ct.sy * st.sy;

            assert!((visual_cx - expected.cx()).abs() < 1e-9);
            assert!((visual_cy - expected.cy()).abs() < 1e-9);
            assert!((visual_w - expected.width).abs() < 1e-9);
            assert!((visual_h - expected.height).abs() < 1e-9);
        }
    }

    #[test]
    fn offscreen_or_degenerate_rects_snap_without_animation() {
        assert!(!rect_in_viewport(
            rect(-500.0, 20.0, 400.0, 300.0),
            1280.0,
            800.0
        ));
        assert!(!rect_in_viewport(
            rect(20.0, 900.0, 400.0, 300.0),
            1280.0,
            800.0
        ));
        assert!(rect_in_viewport(
            rect(20.0, 40.0, 400.0, 300.0),
            1280.0,
            800.0
        ));
        assert!(
            surface_flip(
                rect(0.0, 0.0, 0.0, 100.0),
                rect(0.0, 0.0, 200.0, 200.0),
                24.0,
                28.0,
                0.5
            )
            .is_none()
        );
        assert!(
            surface_flip(
                rect(0.0, 0.0, 100.0, 100.0),
                rect(0.0, 0.0, 200.0, 200.0),
                24.0,
                28.0,
                f64::NAN
            )
            .is_none()
        );
    }
}
