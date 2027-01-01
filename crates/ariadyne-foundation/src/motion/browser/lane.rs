//! Lanes that render themselves on the shared frame loop.

use super::{dom, frame};
use crate::motion::animation::{Lane, Transition};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

thread_local! {
    static RUNNING: RefCell<Vec<Weak<Shared>>> = const { RefCell::new(Vec::new()) };
}

struct Shared {
    lane: RefCell<Lane>,
    render: Box<dyn Fn(f64)>,
    complete: RefCell<Option<Box<dyn FnOnce()>>>,
}

/// One animated number. Dropping it stops it where it is.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct LiveLane(Rc<Shared>);

impl LiveLane {
    /// `render` gets every new value. It is not called for `initial`.
    pub fn new(initial: f64, render: impl Fn(f64) + 'static) -> Self {
        Self(Rc::new(Shared {
            lane: RefCell::new(Lane::new(initial)),
            render: Box::new(render),
            complete: RefCell::default(),
        }))
    }

    pub fn get(&self) -> f64 {
        self.0.lane.borrow().get()
    }

    pub fn is_running(&self) -> bool {
        self.0.lane.borrow().is_running()
    }

    /// Shows `value` at once.
    pub fn jump(&self, value: f64) {
        self.0.complete.take();
        self.0.lane.borrow_mut().jump(value);
        (self.0.render)(value);
    }

    /// Moves to `value` at once while preserving its velocity for the next `to`.
    pub fn set(&self, value: f64) {
        self.0.complete.take();
        self.0.lane.borrow_mut().set(value, dom::now());
        (self.0.render)(value);
    }

    /// Stops where it is.
    pub fn stop(&self) {
        self.0.complete.take();
        self.0.lane.borrow_mut().stop();
    }

    /// Follows `target` with `FollowAnimation` semantics: starts immediately when idle, and
    /// steers on the next tick with analytical spring velocity when already running.
    pub fn follow(&self, target: f64, transition: Transition) {
        self.0.complete.take();
        if transition.is_instant() && transition.delay == 0.0 {
            return self.jump(target);
        }
        self.0
            .lane
            .borrow_mut()
            .follow(target, transition, dom::now());
        if self.0.lane.borrow().is_running() {
            RUNNING.with_borrow_mut(|running| {
                if !running
                    .iter()
                    .any(|lane| std::ptr::eq(lane.as_ptr(), Rc::as_ptr(&self.0)))
                {
                    running.push(Rc::downgrade(&self.0));
                }
            });
            frame::wake_motion();
        }
    }

    /// Travels to `target`, keeping its present speed. `complete` runs on arrival, and never if
    /// something else takes over first.
    pub fn to(&self, target: f64, transition: Transition, complete: impl FnOnce() + 'static) {
        if transition.is_instant() && transition.delay == 0.0 {
            self.jump(target);
            return complete();
        }
        let before = self.get();
        self.0.lane.borrow_mut().to(target, transition, dom::now());
        *self.0.complete.borrow_mut() = Some(Box::new(complete));
        if self.get() != before {
            (self.0.render)(self.get());
        }
        RUNNING.with_borrow_mut(|running| {
            if !running
                .iter()
                .any(|lane| std::ptr::eq(lane.as_ptr(), Rc::as_ptr(&self.0)))
            {
                running.push(Rc::downgrade(&self.0));
            }
        });
        frame::wake_motion();
    }
}

pub(super) fn tick(time: f64) -> bool {
    // Rendering and completion may start or drop lanes, so work on a copy.
    let lanes: Vec<_> =
        RUNNING.with_borrow(|running| running.iter().filter_map(Weak::upgrade).collect());
    for shared in &lanes {
        let (before, done, after) = {
            let mut lane = shared.lane.borrow_mut();
            let before = lane.get();
            let done = lane.tick(time);
            (before, done, lane.get())
        };
        if after != before {
            (shared.render)(after);
        }
        if done && let Some(complete) = shared.complete.take() {
            complete();
        }
    }
    drop(lanes);
    RUNNING.with_borrow_mut(|running| {
        running.retain(|lane| {
            lane.upgrade()
                .is_some_and(|shared| shared.lane.borrow().is_running())
        });
        !running.is_empty()
    })
}
