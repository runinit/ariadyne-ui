//! Cancellable delays on one native timeout.

use super::dom;
use crate::motion::clock::{Queue, TimerId};
use std::cell::{Cell, OnceCell, RefCell};
use wasm_bindgen::{JsCast, closure::Closure};

struct Timers {
    queue: RefCell<Queue<Box<dyn FnOnce()>>>,
    native: Cell<Option<i32>>,
    callback: OnceCell<Closure<dyn FnMut()>>,
}

thread_local! {
    static TIMERS: Timers = const { Timers { queue: RefCell::new(Queue::new()), native: Cell::new(None), callback: OnceCell::new() } };
}

/// A pending call. Dropping it cancels the call.
#[must_use]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Timer(TimerId);

/// Calls `run` after `delay` whole milliseconds, as `setTimeout` counts.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn after(delay: f64, run: impl FnOnce() + 'static) -> Timer {
    let id = TIMERS.with(|timers| {
        timers
            .queue
            .borrow_mut()
            .schedule(dom::now() + delay.max(0.0).floor(), Box::new(run))
    });
    arm();
    Timer(id)
}

impl Drop for Timer {
    fn drop(&mut self) {
        // The thread's storage may already be gone when the page closes.
        let _ = TIMERS.try_with(|timers| timers.queue.borrow_mut().cancel(self.0));
    }
}

/// Points the native timeout at the earliest call.
fn arm() {
    let Some(window) = dom::window() else { return };
    TIMERS.with(|timers| {
        if let Some(native) = timers.native.take() {
            window.clear_timeout_with_handle(native);
        }
        let Some(at) = timers.queue.borrow().next_at() else {
            return;
        };
        let callback = timers.callback.get_or_init(|| Closure::new(run_due));
        let delay = (at - dom::now()).max(0.0).ceil() as i32;
        timers.native.set(
            window
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    callback.as_ref().unchecked_ref(),
                    delay,
                )
                .ok(),
        );
    });
}

fn run_due() {
    let now = dom::now();
    // Take one at a time and release the queue: a call may cancel or add others.
    while let Some(run) = TIMERS.with(|timers| timers.queue.borrow_mut().take_due(now)) {
        run();
    }
    arm();
}
