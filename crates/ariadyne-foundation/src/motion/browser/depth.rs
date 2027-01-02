//! Pointer-relative tilt, lift, and specular light for opt-in surfaces.

use super::{
    dom::{self, Listener, StyleExt},
    frame,
    lane::LiveLane,
};
use crate::motion::{animation::Transition, choreography::spring};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::{FocusEvent, HtmlElement, Node, PointerEvent};

/// Normalizes a pointer coordinate within an element's bounds to `[-1, 1]`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn normalize_pointer(client: f64, origin: f64, size: f64) -> f64 {
    ((client - origin) / size.max(1.0) * 2.0 - 1.0).clamp(-1.0, 1.0)
}

/// Converts `-0.0` to `0.0` so serialized CSS strings match JavaScript's `String(-0) === "0"`.
fn nonzero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

/// Computes the nine depth CSS custom properties from spring values `(px, py, lift)`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn paint_values(px: f64, py: f64, lift: f64) -> [(&'static str, String); 9] {
    let axis_y = if px == 0.0 || px.is_nan() { 0.001 } else { px };
    [
        ("--depth-x", format!("{}px", nonzero(px * 4.0))),
        ("--depth-y", format!("{}px", nonzero(py * 4.0))),
        ("--depth-axis-x", format!("{}", nonzero(-py))),
        ("--depth-axis-y", format!("{axis_y}")),
        ("--depth-angle", format!("{}deg", px.hypot(py) * 2.5)),
        ("--depth-lift", format!("{}px", nonzero(lift * -3.0))),
        ("--depth-light-x", format!("{}%", 50.0 + px * 30.0)),
        ("--depth-light-y", format!("{}%", 50.0 + py * 30.0)),
        ("--depth-light", format!("{}", nonzero(lift * 0.3))),
    ]
}

struct State {
    el: HtmlElement,
    x: Cell<f64>,
    y: Cell<f64>,
    lift: Cell<f64>,
    focused: Cell<bool>,
    enabled: Cell<bool>,
    quiet: Cell<bool>,
    painted: Cell<bool>,
    dirty: Cell<bool>,
    pending_paint: Cell<bool>,
    once_handle: RefCell<Option<frame::OnceHandle>>,
    pending_pointer: Cell<Option<(f64, f64)>>,
    pointer_handle: RefCell<Option<frame::OnceHandle>>,
    style_cache: RefCell<dom::CachedStyle>,
    lanes: RefCell<Option<Rc<Lanes>>>,
}

struct Lanes {
    x: LiveLane,
    y: LiveLane,
    lift: LiveLane,
}

fn paint(state: &State) {
    state.painted.set(true);
    let style = state.el.style();
    let mut cache = state.style_cache.borrow_mut();
    for (name, value) in paint_values(state.x.get(), state.y.get(), state.lift.get()) {
        cache.set(&style, name, &value);
    }
}

fn schedule_paint(state: &Rc<State>) {
    state.dirty.set(true);
    if state.pending_paint.replace(true) {
        return;
    }
    let weak = Rc::downgrade(state);
    let handle = frame::once(move |_| {
        if let Some(state) = weak.upgrade() {
            state.pending_paint.set(false);
            if state.dirty.replace(false) {
                paint(&state);
            }
        }
    });
    state.once_handle.replace(Some(handle));
}

fn ensure_lanes(state: &Rc<State>) -> Rc<Lanes> {
    if let Some(lanes) = state.lanes.borrow().as_ref() {
        return lanes.clone();
    }
    let lanes = Rc::new(Lanes {
        x: LiveLane::new(0.0, {
            let state = state.clone();
            move |value| {
                state.x.set(value);
                schedule_paint(&state);
            }
        }),
        y: LiveLane::new(0.0, {
            let state = state.clone();
            move |value| {
                state.y.set(value);
                schedule_paint(&state);
            }
        }),
        lift: LiveLane::new(0.0, {
            let state = state.clone();
            move |value| {
                state.lift.set(value);
                schedule_paint(&state);
            }
        }),
    });
    state.lanes.replace(Some(lanes.clone()));
    lanes
}

fn gentle() -> Transition {
    let (stiffness, damping, mass) = spring::GENTLE;
    Transition::spring(stiffness, damping, mass)
}

fn responsive() -> Transition {
    let (stiffness, damping, mass) = spring::RESPONSIVE;
    Transition::spring(stiffness, damping, mass)
}

/// Active pointer-depth driver for one element. Dropping it removes listeners and stops lanes.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Depth {
    state: Rc<State>,
    _listeners: Vec<Listener>,
}

impl Depth {
    /// Updates `enabled` and `quiet`, immediately jumping back to rest when inactive.
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn sync(&self, enabled: bool, quiet: bool) {
        self.state.enabled.set(enabled);
        self.state.quiet.set(quiet);
        if !enabled || quiet {
            self.state.pending_pointer.set(None);
            self.state.pointer_handle.borrow_mut().take();
            if let Some(lanes) = self.state.lanes.borrow().as_ref() {
                lanes.x.jump(0.0);
                lanes.y.jump(0.0);
                lanes.lift.jump(0.0);
            }
        }
    }
}

const DEPTH_VARS: [&str; 9] = [
    "--depth-x",
    "--depth-y",
    "--depth-axis-x",
    "--depth-axis-y",
    "--depth-angle",
    "--depth-lift",
    "--depth-light-x",
    "--depth-light-y",
    "--depth-light",
];

impl Drop for Depth {
    fn drop(&mut self) {
        self.state.once_handle.borrow_mut().take();
        self.state.pointer_handle.borrow_mut().take();
        self.state.lanes.take();
        if self.state.painted.get() {
            for name in DEPTH_VARS {
                self.state.el.style_to(name, "");
            }
        }
    }
}

fn reset(state: &State) {
    state.pending_pointer.set(None);
    state.pointer_handle.borrow_mut().take();
    let Some(lanes) = state.lanes.borrow().clone() else {
        return;
    };
    if !state.enabled.get() || state.quiet.get() {
        lanes.x.jump(0.0);
        lanes.y.jump(0.0);
        lanes.lift.jump(0.0);
        return;
    }
    let target_lift = if state.focused.get() { 0.6 } else { 0.0 };
    lanes.x.follow(0.0, gentle());
    lanes.y.follow(0.0, gentle());
    lanes.lift.follow(target_lift, responsive());
}

/// Attaches pointer-relative depth listeners to `el` with lazy spring lanes allocated on first use.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn mount(el: HtmlElement, enabled: bool, quiet: bool) -> Depth {
    let state = Rc::new(State {
        el: el.clone(),
        x: Cell::new(0.0),
        y: Cell::new(0.0),
        lift: Cell::new(0.0),
        focused: Cell::new(false),
        enabled: Cell::new(enabled),
        quiet: Cell::new(quiet),
        painted: Cell::new(false),
        dirty: Cell::new(false),
        pending_paint: Cell::new(false),
        once_handle: RefCell::new(None),
        pending_pointer: Cell::new(None),
        pointer_handle: RefCell::new(None),
        style_cache: RefCell::new(dom::CachedStyle::new()),
        lanes: RefCell::new(None),
    });

    let listeners = vec![
        dom::listen(&el, "pointermove", {
            let state = state.clone();
            move |event: PointerEvent| {
                if !state.enabled.get() || state.quiet.get() || event.pointer_type() == "touch" {
                    return;
                }
                state.pending_pointer.set(Some(dom::position(&event)));
                if state.pointer_handle.borrow().is_some() {
                    return;
                }
                let weak = Rc::downgrade(&state);
                let handle = frame::once(move |_| {
                    let Some(state) = weak.upgrade() else { return };
                    state.pointer_handle.borrow_mut().take();
                    if !state.enabled.get() || state.quiet.get() {
                        return;
                    }
                    let Some((client_x, client_y)) = state.pending_pointer.take() else {
                        return;
                    };
                    let lanes = ensure_lanes(&state);
                    let rect = state.el.get_bounding_client_rect();
                    lanes.x.follow(
                        normalize_pointer(client_x, rect.left(), rect.width()),
                        gentle(),
                    );
                    lanes.y.follow(
                        normalize_pointer(client_y, rect.top(), rect.height()),
                        gentle(),
                    );
                    lanes.lift.follow(1.0, responsive());
                });
                state.pointer_handle.replace(Some(handle));
            }
        }),
        dom::listen(&el, "pointerleave", {
            let state = state.clone();
            move |_: PointerEvent| reset(&state)
        }),
        dom::listen(&el, "focusin", {
            let state = state.clone();
            move |_: FocusEvent| {
                state.focused.set(true);
                if state.enabled.get() && !state.quiet.get() {
                    let lanes = ensure_lanes(&state);
                    lanes.lift.follow(0.6, responsive());
                }
            }
        }),
        dom::listen(&el, "focusout", {
            let state = state.clone();
            move |event: FocusEvent| {
                let related = event
                    .related_target()
                    .and_then(|target| target.dyn_into::<Node>().ok());
                if !state.el.contains(related.as_ref()) {
                    state.focused.set(false);
                    reset(&state);
                }
            }
        }),
    ];

    Depth {
        state,
        _listeners: listeners,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find<'a>(vars: &'a [(&'static str, String); 9], key: &str) -> &'a str {
        vars.iter()
            .find(|(name, _)| *name == key)
            .map(|(_, val)| val.as_str())
            .unwrap_or("")
    }

    #[test]
    fn rest_values_match_upstream_without_negative_zero() {
        let vars = paint_values(0.0, 0.0, 0.0);
        assert_eq!(find(&vars, "--depth-x"), "0px");
        assert_eq!(find(&vars, "--depth-y"), "0px");
        assert_eq!(find(&vars, "--depth-axis-x"), "0");
        assert_eq!(find(&vars, "--depth-axis-y"), "0.001");
        assert_eq!(find(&vars, "--depth-angle"), "0deg");
        assert_eq!(find(&vars, "--depth-lift"), "0px");
        assert_eq!(find(&vars, "--depth-light-x"), "50%");
        assert_eq!(find(&vars, "--depth-light-y"), "50%");
        assert_eq!(find(&vars, "--depth-light"), "0");
    }

    #[test]
    fn corner_and_focus_values_match_upstream_formulas() {
        let corner = paint_values(1.0, -1.0, 1.0);
        assert_eq!(find(&corner, "--depth-x"), "4px");
        assert_eq!(find(&corner, "--depth-y"), "-4px");
        assert_eq!(find(&corner, "--depth-axis-x"), "1");
        assert_eq!(find(&corner, "--depth-axis-y"), "1");
        assert_eq!(
            find(&corner, "--depth-angle"),
            format!("{}deg", 1.0_f64.hypot(-1.0) * 2.5)
        );
        assert_eq!(find(&corner, "--depth-lift"), "-3px");
        assert_eq!(find(&corner, "--depth-light-x"), "80%");
        assert_eq!(find(&corner, "--depth-light-y"), "20%");
        assert_eq!(find(&corner, "--depth-light"), "0.3");

        let focus = paint_values(0.0, 0.0, 0.6);
        assert_eq!(find(&focus, "--depth-lift"), format!("{}px", 0.6 * -3.0));
        assert_eq!(find(&focus, "--depth-light"), format!("{}", 0.6 * 0.3));
    }

    #[test]
    fn normalize_pointer_clamps_and_avoids_zero_division() {
        assert_eq!(normalize_pointer(10.0, 10.0, 100.0), -1.0);
        assert_eq!(normalize_pointer(60.0, 10.0, 100.0), 0.0);
        assert_eq!(normalize_pointer(110.0, 10.0, 100.0), 1.0);
        assert_eq!(normalize_pointer(-50.0, 10.0, 100.0), -1.0);
        assert_eq!(normalize_pointer(500.0, 10.0, 100.0), 1.0);
        assert_eq!(normalize_pointer(10.0, 10.0, 0.0), -1.0);
    }
}
