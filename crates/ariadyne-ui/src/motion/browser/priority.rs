//! Lightweight ref-counted foreground priority coordinator for pausing decorative renderers
//! while modal overlays hold focus, without destroying or losing WebGL2 contexts.

use std::{cell::RefCell, rc::Rc};

struct PriorityCoordinator {
    active_yields: usize,
    next_id: usize,
    resume_listeners: Vec<(usize, Rc<dyn Fn()>)>,
}

impl PriorityCoordinator {
    const fn new() -> Self {
        Self {
            active_yields: 0,
            next_id: 1,
            resume_listeners: Vec::new(),
        }
    }
}

thread_local! {
    static COORDINATOR: RefCell<PriorityCoordinator> = const {
        RefCell::new(PriorityCoordinator::new())
    };
}

/// RAII guard keeping decorative animation loops yielded until dropped.
pub struct ForegroundYieldGuard {
    released: bool,
}

impl Drop for ForegroundYieldGuard {
    fn drop(&mut self) {
        if self.released {
            return;
        }
        self.released = true;
        let to_notify: Vec<Rc<dyn Fn()>> = COORDINATOR
            .try_with(|coord| {
                let mut coord = coord.borrow_mut();
                if coord.active_yields == 0 {
                    return Vec::new();
                }
                coord.active_yields -= 1;
                if coord.active_yields == 0 {
                    coord
                        .resume_listeners
                        .iter()
                        .map(|(_, cb)| Rc::clone(cb))
                        .collect()
                } else {
                    Vec::new()
                }
            })
            .unwrap_or_default();
        // Invoke callbacks strictly after releasing the RefCell borrow so listeners may safely
        // re-query `decorative_yielded()` or re-acquire a yield guard.
        for cb in to_notify {
            cb();
        }
    }
}

/// RAII guard removing a decorative resume listener when dropped.
pub struct DecorativeResumeGuard {
    id: usize,
}

impl Drop for DecorativeResumeGuard {
    fn drop(&mut self) {
        let id = self.id;
        let _ = COORDINATOR.try_with(|coord| {
            let mut coord = coord.borrow_mut();
            coord
                .resume_listeners
                .retain(|(entry_id, _)| *entry_id != id);
        });
    }
}

/// Marks foreground work (such as an open modal overlay) as active so decorative renderers pause
/// drawing until the returned guard is dropped.
#[must_use]
pub fn acquire_foreground_yield() -> ForegroundYieldGuard {
    let _ = COORDINATOR.try_with(|coord| {
        let mut coord = coord.borrow_mut();
        coord.active_yields = coord.active_yields.saturating_add(1);
    });
    ForegroundYieldGuard { released: false }
}

/// Returns `true` while at least one [`ForegroundYieldGuard`] is currently held.
#[must_use]
pub fn decorative_yielded() -> bool {
    COORDINATOR
        .try_with(|coord| coord.borrow().active_yields > 0)
        .unwrap_or(false)
}

/// Registers a callback invoked once whenever the last active [`ForegroundYieldGuard`] drops.
#[must_use]
pub fn on_decorative_resume(callback: impl Fn() + 'static) -> DecorativeResumeGuard {
    let id = COORDINATOR
        .try_with(|coord| {
            let mut coord = coord.borrow_mut();
            let id = coord.next_id;
            coord.next_id = coord.next_id.wrapping_add(1).max(1);
            coord.resume_listeners.push((id, Rc::new(callback)));
            id
        })
        .unwrap_or(0);
    DecorativeResumeGuard { id }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn reset_coordinator_for_test() {
        COORDINATOR.with(|coord| {
            let mut coord = coord.borrow_mut();
            coord.active_yields = 0;
            coord.resume_listeners.clear();
        });
    }

    #[test]
    fn ref_counts_nested_guards_and_resumes_once_when_outermost_drops() {
        reset_coordinator_for_test();
        let resumed = Rc::new(Cell::new(0usize));
        let resumed_cb = Rc::clone(&resumed);
        let _listener = on_decorative_resume(move || {
            resumed_cb.set(resumed_cb.get() + 1);
        });

        assert!(!decorative_yielded());
        let outer = acquire_foreground_yield();
        assert!(decorative_yielded());
        let inner = acquire_foreground_yield();
        assert!(decorative_yielded());

        drop(inner);
        assert!(decorative_yielded());
        assert_eq!(resumed.get(), 0);

        drop(outer);
        assert!(!decorative_yielded());
        assert_eq!(resumed.get(), 1);
    }

    #[test]
    fn dropped_resume_guard_stops_receiving_notifications() {
        reset_coordinator_for_test();
        let active_hits = Rc::new(Cell::new(0usize));
        let dropped_hits = Rc::new(Cell::new(0usize));

        let active_cb = Rc::clone(&active_hits);
        let _active = on_decorative_resume(move || active_cb.set(active_cb.get() + 1));

        let dropped_cb = Rc::clone(&dropped_hits);
        let dropped = on_decorative_resume(move || dropped_cb.set(dropped_cb.get() + 1));
        drop(dropped);

        let guard = acquire_foreground_yield();
        drop(guard);

        assert_eq!(active_hits.get(), 1);
        assert_eq!(dropped_hits.get(), 0);
    }

    #[test]
    fn resume_callback_can_reacquire_without_borrow_panic() {
        reset_coordinator_for_test();
        let reacquired = Rc::new(RefCell::new(None::<ForegroundYieldGuard>));
        let seen_yielded_inside = Rc::new(Cell::new(true));

        let reacquired_cb = Rc::clone(&reacquired);
        let seen_cb = Rc::clone(&seen_yielded_inside);
        let listener = on_decorative_resume(move || {
            seen_cb.set(decorative_yielded());
            if reacquired_cb.borrow().is_none() {
                *reacquired_cb.borrow_mut() = Some(acquire_foreground_yield());
            }
        });

        let guard = acquire_foreground_yield();
        drop(guard);

        assert!(!seen_yielded_inside.get());
        assert!(decorative_yielded());
        drop(listener);
        let taken = reacquired.borrow_mut().take();
        drop(taken);
        assert!(!decorative_yielded());
    }
}
