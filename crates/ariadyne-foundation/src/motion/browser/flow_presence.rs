//! Browser driver for `use_flow_appearance`, ported from `createFlowPresence` and
//! `useFlowAppearance` in upstream `motion/flow.ts` and `motion/use-flow.ts`.

use super::{
    dom::{self, ElementExt, Mutations, StyleExt},
    flow::{self, Shared},
    lane::LiveLane,
    store::{self, Subscription},
    timer::{self, Timer},
};
use crate::motion::{
    animation::Transition,
    choreography::{Choreography, duration, ease},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use web_sys::HtmlElement;

/// How an arriving/departing surface moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlowAppearanceKind {
    /// Subtle scale and 4px vertical lift from the trigger or popper transform origin.
    #[default]
    Grow,
    /// Subtle scale and 10px vertical lift.
    Enter,
    /// Opacity only.
    Fade,
    /// Slides in from outside the inline viewport edge.
    SlideInline,
    /// Slides in from outside the block viewport edge.
    SlideBlock,
}

impl FlowAppearanceKind {
    fn is_slide(self) -> bool {
        matches!(self, Self::SlideInline | Self::SlideBlock)
    }

    fn is_fade(self) -> bool {
        matches!(self, Self::Fade)
    }

    fn is_grow(self) -> bool {
        matches!(self, Self::Grow)
    }
}

const STYLE_NAMES: [&str; 6] = [
    "opacity",
    "scale",
    "translate",
    "transform-origin",
    "animation",
    "--flow-exit-duration",
];
const PAINT_NAMES: [&str; 3] = ["opacity", "scale", "translate"];

/// Computes viewport-crossing travel distances for sliding drawers/sheets.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn slide_travel(
    rect: crate::position::Rect,
    viewport: crate::position::Rect,
    kind: FlowAppearanceKind,
    side_start: bool,
    rtl: bool,
) -> (f64, f64) {
    if kind == FlowAppearanceKind::SlideBlock {
        return (0.0, (viewport.y + viewport.height - rect.y).max(0.0));
    }
    let from_left = side_start != rtl;
    if from_left {
        (-(rect.x + rect.width - viewport.x).max(0.0), 0.0)
    } else {
        ((viewport.x + viewport.width - rect.x).max(0.0), 0.0)
    }
}

/// Splits a computed CSS `translate` value on whitespace outside parentheses so `calc(...)`
/// expressions stay intact.
fn split_translate(value: &str) -> Vec<String> {
    if value.is_empty() || value == "none" {
        return vec!["0px".to_owned()];
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut depth = 0usize;
    for ch in value.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth = depth.saturating_sub(1);
                current.push(ch);
            }
            c if c.is_whitespace() && depth == 0 => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    if parts.is_empty() {
        vec!["0px".to_owned()]
    } else {
        parts
    }
}

struct SlideMetrics {
    travel: (f64, f64),
    base_translate: Vec<String>,
    base_opacity: f64,
}

impl Default for SlideMetrics {
    fn default() -> Self {
        Self {
            travel: (0.0, 0.0),
            base_translate: vec!["0px".to_owned()],
            base_opacity: 1.0,
        }
    }
}

struct PresenceInner {
    el: HtmlElement,
    kind: FlowAppearanceKind,
    original_styles: Vec<(&'static str, String)>,
    original_attr: Option<String>,
    opened: Cell<bool>,
    disposed: Cell<bool>,
    default_on_exit: Option<Rc<dyn Fn()>>,
    slide_metrics: RefCell<SlideMetrics>,
    last_exit_var: RefCell<Option<String>>,
    last_opacity: RefCell<Option<String>>,
    last_scale: RefCell<Option<String>>,
    last_translate: RefCell<Option<String>>,
    exit_timer: RefCell<Option<Timer>>,
    lane: RefCell<Option<Rc<LiveLane>>>,
}

impl PresenceInner {
    fn write_cached(&self, slot: &RefCell<Option<String>>, property: &'static str, value: &str) {
        let mut guard = slot.borrow_mut();
        if guard.as_deref() == Some(value) {
            return;
        }
        let style = self.el.style();
        let _ = if value.is_empty() {
            style.remove_property(property).map(|_| ())
        } else {
            style.set_property(property, value)
        };
        match guard.as_mut() {
            Some(buf) => {
                buf.clear();
                buf.push_str(value);
            }
            None => *guard = Some(value.to_owned()),
        }
    }

    fn reset_paint_cache(&self) {
        *self.last_opacity.borrow_mut() = None;
        *self.last_scale.borrow_mut() = None;
        *self.last_translate.borrow_mut() = None;
    }

    fn restore_paint(&self) {
        for name in PAINT_NAMES {
            if let Some((_, value)) = self.original_styles.iter().find(|(n, _)| *n == name) {
                self.el.style_to(name, value);
            }
        }
        self.reset_paint_cache();
    }

    fn measure_slide(&self) {
        if !self.kind.is_slide() {
            return;
        }
        self.restore_paint();
        let rect = self.el.get_bounding_client_rect();
        let (vp_left, vp_top, vp_width, vp_height) = dom::window()
            .map(|w| {
                let vw = w.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
                let vh = w
                    .inner_height()
                    .ok()
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                (0.0, 0.0, vw, vh)
            })
            .unwrap_or((0.0, 0.0, 0.0, 0.0));
        let side_start = self.el.get_attribute("data-side").as_deref() == Some("start");
        let style = dom::computed_style(self.el.as_ref());
        let prop = |name: &str| {
            style
                .as_ref()
                .and_then(|s| s.get_property_value(name).ok())
                .unwrap_or_default()
        };
        let rtl = prop("direction") == "rtl";
        let travel = slide_travel(
            crate::position::Rect::new(rect.left(), rect.top(), rect.width(), rect.height()),
            crate::position::Rect::new(vp_left, vp_top, vp_width, vp_height),
            self.kind,
            side_start,
            rtl,
        );
        let base_translate = split_translate(&prop("translate"));
        let base_opacity = prop("opacity").parse::<f64>().unwrap_or(1.0);
        *self.slide_metrics.borrow_mut() = SlideMetrics {
            travel,
            base_translate,
            base_opacity,
        };
    }

    fn set(self: &Rc<Self>, open: bool, animate: bool, on_exit: Option<Rc<dyn Fn()>>) {
        if self.disposed.get() {
            return;
        }
        self.opened.set(open);
        self.exit_timer.borrow_mut().take();

        let quiet = flow::is_quiet(Some(&self.el)) || dom::hidden();
        let settings = store::settings();
        let choreography = Choreography::new(&settings, quiet);
        let slide = self.kind.is_slide();

        if slide && let Some(lane) = self.lane.borrow().as_ref() {
            let current = lane.get();
            if current == 0.0 || current == 1.0 {
                self.measure_slide();
                lane.jump(current);
            }
        }

        let exit_secs = if slide { 0.38 } else { duration::EXIT };
        let exit_var = if quiet {
            "0s".to_owned()
        } else {
            format!("{}s", (exit_secs + 0.04) / settings.flow.speed)
        };
        self.write_cached(&self.last_exit_var, "--flow-exit-duration", &exit_var);

        let exit_callback =
            on_exit.or_else(|| (!open).then(|| self.default_on_exit.clone()).flatten());
        let Some(lane) = self.lane.borrow().clone() else {
            return;
        };
        if quiet || !animate {
            lane.jump(if open { 1.0 } else { 0.0 });
            if open {
                self.restore_paint();
            } else if let Some(exit_callback) = exit_callback {
                let inner = Rc::downgrade(self);
                *self.exit_timer.borrow_mut() = Some(timer::after(0.0, move || {
                    if let Some(inner) = inner.upgrade()
                        && !inner.disposed.get()
                        && !inner.opened.get()
                    {
                        exit_callback();
                    }
                }));
            }
            return;
        }

        let transition = if slide {
            let (dur, curve) = if open {
                (0.45, ease::ENTER)
            } else {
                (exit_secs, ease::SETTLE)
            };
            Transition::tween(dur / settings.flow.speed, curve)
        } else if open {
            choreography.transition
        } else {
            Transition::tween(exit_secs / settings.flow.speed, ease::EXIT)
        };

        let inner = Rc::downgrade(self);
        lane.to(if open { 1.0 } else { 0.0 }, transition, move || {
            let Some(inner) = inner.upgrade() else { return };
            if inner.disposed.get() {
                return;
            }
            if inner.opened.get() && open {
                inner.restore_paint();
                flow::replace(Some(&inner.el));
            } else if !inner.opened.get()
                && !open
                && let Some(exit_callback) = exit_callback
            {
                exit_callback();
            }
        });
    }

    fn enter(self: &Rc<Self>) {
        if let Some(lane) = self.lane.borrow().clone() {
            lane.jump(0.0);
        }
        self.set(true, true, None);
    }

    fn quiet(self: &Rc<Self>) {
        let open = self.opened.get();
        self.set(open, false, None);
    }

    fn dispose(&self) {
        if self.disposed.replace(true) {
            return;
        }
        self.exit_timer.borrow_mut().take();
        if let Some(lane) = self.lane.borrow_mut().take() {
            lane.stop();
        }
        match &self.original_attr {
            None => {
                let _ = self.el.remove_attribute("data-flow-presence");
            }
            Some(val) => self.el.attr("data-flow-presence", val),
        }
        for (name, value) in &self.original_styles {
            self.el.style_to(name, value);
        }
    }
}

/// Owned handle to a mounted flow-appearance controller.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct FlowPresence {
    inner: Rc<PresenceInner>,
    _shared: Shared,
    _state_observer: Option<Mutations>,
    _quiet_observer: Option<Mutations>,
    _reduced: dom::ReducedGuard,
    _visibility: dom::VisibilityChangeGuard,
    _settings: Subscription,
}

impl FlowPresence {
    pub fn set(&self, open: bool, animate: bool, on_exit: Option<Rc<dyn Fn()>>) {
        self.inner.set(open, animate, on_exit);
    }
}

impl Drop for FlowPresence {
    fn drop(&mut self) {
        self.inner.dispose();
    }
}

/// Mounts `createFlowPresence` on `el` and watches `data-state`, quiet attributes, reduced motion,
/// visibility, and settings until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(
    el: HtmlElement,
    open: bool,
    was_open: Option<bool>,
    kind: FlowAppearanceKind,
    on_exit: Option<Rc<dyn Fn()>>,
) -> FlowPresence {
    let shared = flow::acquire();
    let original_styles: Vec<(&'static str, String)> = STYLE_NAMES
        .iter()
        .map(|&name| (name, el.inline(name)))
        .collect();
    let original_attr = el.get_attribute("data-flow-presence");
    el.attr("data-flow-presence", "");

    let slide = kind.is_slide();
    let fade = kind.is_fade();
    let grow = kind.is_grow();
    let fresh = grow
        .then(flow::last_trigger)
        .flatten()
        .filter(|(_, _, t)| dom::now() - t < 1500.0);
    let anchored = el.within("[data-radix-popper-content-wrapper]").is_some();

    if !slide {
        let origin = if anchored {
            "var(--radix-popper-transform-origin, 50% 50%)".to_owned()
        } else if let Some((tx, ty, _)) = fresh {
            let rect = el.get_bounding_client_rect();
            let ox = (tx - rect.left()).clamp(0.0, rect.width().max(0.0));
            let oy = (ty - rect.top()).clamp(0.0, rect.height().max(0.0));
            format!("{ox}px {oy}px")
        } else {
            el.computed("transform-origin")
        };
        el.style_to("transform-origin", &origin);
    }

    let inner = Rc::new(PresenceInner {
        el: el.clone(),
        kind,
        original_styles,
        original_attr,
        opened: Cell::new(open),
        disposed: Cell::new(false),
        default_on_exit: on_exit.clone(),
        slide_metrics: RefCell::new(SlideMetrics::default()),
        last_exit_var: RefCell::new(None),
        last_opacity: RefCell::new(None),
        last_scale: RefCell::new(None),
        last_translate: RefCell::new(None),
        exit_timer: RefCell::new(None),
        lane: RefCell::new(None),
    });

    let paint_inner = Rc::downgrade(&inner);
    let lane = LiveLane::new(1.0, move |value| {
        let Some(inner) = paint_inner.upgrade() else {
            return;
        };
        if inner.disposed.get() {
            return;
        }
        let progress = value.clamp(0.0, 1.0);
        if slide {
            let metrics = inner.slide_metrics.borrow();
            inner.write_cached(
                &inner.last_opacity,
                "opacity",
                &(progress * metrics.base_opacity).to_string(),
            );
            let base_x = metrics.base_translate.first().map_or("0px", String::as_str);
            let base_y = metrics.base_translate.get(1).map_or("0px", String::as_str);
            let z_suffix = metrics
                .base_translate
                .get(2)
                .map(|z| format!(" {z}"))
                .unwrap_or_default();
            let dx = metrics.travel.0 * (1.0 - progress);
            let dy = metrics.travel.1 * (1.0 - progress);
            inner.write_cached(
                &inner.last_translate,
                "translate",
                &format!("calc({base_x} + {dx}px) calc({base_y} + {dy}px){z_suffix}"),
            );
        } else {
            inner.write_cached(&inner.last_opacity, "opacity", &progress.to_string());
            if !fade {
                let scale = 0.975 + 0.025 * value;
                let y = (if grow { 4.0 } else { 10.0 }) * (1.0 - value);
                inner.write_cached(&inner.last_scale, "scale", &scale.to_string());
                inner.write_cached(&inner.last_translate, "translate", &format!("0 {y}px"));
            }
        }
    });
    *inner.lane.borrow_mut() = Some(Rc::new(lane));

    let should_enter =
        open && (slide || was_open == Some(false) || (was_open.is_none() && dom::now() > 1500.0));
    if should_enter {
        inner.enter();
    } else {
        inner.set(open, false, on_exit);
    }
    if open {
        flow::replace(Some(&el));
    }

    let state_observer = {
        let inner = Rc::downgrade(&inner);
        Mutations::new(move |_| {
            if let Some(inner) = inner.upgrade() {
                let is_open = inner.el.get_attribute("data-state").as_deref() != Some("closed");
                if is_open != inner.opened.get() {
                    inner.set(is_open, true, None);
                }
            }
        })
        .inspect(|mo| {
            mo.attributes(&el, &["data-state"]);
        })
    };

    let quiet = {
        let inner = Rc::downgrade(&inner);
        Rc::new(move || {
            if let Some(inner) = inner.upgrade()
                && (flow::is_quiet(Some(&inner.el)) || dom::hidden())
            {
                inner.quiet();
                flow::replace(Some(&inner.el));
            }
        })
    };

    let quiet_observer = if slide {
        let quiet = quiet.clone();
        Mutations::new(move |_| quiet()).inspect(|mo| {
            mo.attributes(&el, &["data-flow", "data-no-glide"]);
            for ancestor in el.ancestors() {
                mo.attributes(&ancestor, &["data-flow", "data-no-glide"]);
            }
        })
    } else {
        None
    };

    let reduced = {
        let quiet = quiet.clone();
        dom::on_reduced_shared(move || quiet())
    };
    let visibility = {
        let quiet = quiet.clone();
        dom::on_visibility_change(move || quiet())
    };
    let settings = store::subscribe({
        let quiet = quiet.clone();
        move || quiet()
    });

    FlowPresence {
        inner,
        _shared: shared,
        _state_observer: state_observer,
        _quiet_observer: quiet_observer,
        _reduced: reduced,
        _visibility: visibility,
        _settings: settings,
    }
}
