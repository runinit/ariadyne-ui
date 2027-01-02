//! One `requestAnimationFrame` loop, which stops when nothing moves.

use super::{dom, lane, morph, priority};
use std::{
    any::Any,
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::{JsCast, closure::Closure};

/// What a frame has to do.
#[derive(Default)]
struct Frames {
    /// Move lanes and repeating paints. This comes first, so that an outline is measured where its
    /// host has just been moved to.
    motion: Cell<bool>,
    outlines: Cell<bool>,
    in_motion: Cell<bool>,
    request: Cell<Option<i32>>,
    callback: OnceCell<Closure<dyn FnMut(f64)>>,
}

type OnceSlot = Cell<Option<Box<dyn FnOnce(f64)>>>;

thread_local! {
    static FRAMES: Frames = Frames::default();
    static TICKERS: RefCell<Tickers> = const { RefCell::new(Vec::new()) };
    static LATE_TICKERS: RefCell<Tickers> = const { RefCell::new(Vec::new()) };
    static ONCE: RefCell<Vec<Weak<OnceSlot>>> = const { RefCell::new(Vec::new()) };
}

fn run(time: f64) {
    // Whatever this frame wakes waits for the next one.
    let (motion, outlines) = FRAMES.with(|frames| {
        frames.request.set(None);
        (frames.motion.take(), frames.outlines.take())
    });
    if motion {
        FRAMES.with(|frames| frames.in_motion.set(true));
        let keep_motion =
            lane::tick(time) | tick_list(&TICKERS, time) | tick_list(&LATE_TICKERS, time);
        FRAMES.with(|frames| frames.in_motion.set(false));
        run_once(time);
        if keep_motion {
            wake_motion();
        }
    }
    if outlines && morph::tick(time) {
        wake_outlines();
    }
}

/// Makes sure a frame is coming. In a hidden tab it comes once the tab shows again.
fn request(frames: &Frames) {
    if frames.request.get().is_some() {
        return;
    }
    let callback = frames.callback.get_or_init(|| Closure::new(run));
    frames.request.set(dom::window().and_then(|w| {
        w.request_animation_frame(callback.as_ref().unchecked_ref())
            .ok()
    }));
}

/// Moves lanes and repeating paints in the next frame.
pub(super) fn wake_motion() {
    FRAMES.with(|frames| {
        frames.motion.set(true);
        request(frames);
    });
}

/// Draws outlines in the next frame.
pub(super) fn wake_outlines() {
    FRAMES.with(|frames| {
        frames.outlines.set(true);
        request(frames);
    });
}

/// Handle for a coalesced one-shot next-frame callback; dropping it cancels execution.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct OnceHandle(#[expect(dead_code, reason = "holds the callback alive")] Rc<OnceSlot>);

/// Schedules `paint` to run once on the shared animation frame loop (or at the end of the current
/// motion phase when called from a running lane/ticker). Dropping the handle cancels it.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn once(paint: impl FnOnce(f64) + 'static) -> OnceHandle {
    let slot = Rc::new(Cell::new(Some(Box::new(paint) as Box<dyn FnOnce(f64)>)));
    ONCE.with_borrow_mut(|queue| queue.push(Rc::downgrade(&slot)));
    let in_motion = FRAMES.with(|frames| frames.in_motion.get());
    if !in_motion {
        wake_motion();
    }
    OnceHandle(slot)
}

fn run_once(time: f64) {
    let queued = ONCE.with_borrow_mut(std::mem::take);
    for weak in queued {
        if let Some(slot) = weak.upgrade()
            && let Some(paint) = slot.take()
        {
            paint(time);
        }
    }
}

type Paint = Rc<dyn Fn(f64)>;
type Tickers = Vec<Weak<dyn Fn(f64)>>;

/// Something that repeats. Dropping it stops it.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Ticker(#[expect(dead_code, reason = "holds the ticker and guards alive")] Rc<dyn Any>);

/// Calls `paint` on every frame from the next, with the milliseconds since now.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn repeat(paint: impl Fn(f64) + 'static) -> Ticker {
    repeat_rc(Rc::new(paint))
}

fn repeat_rc(paint: Paint) -> Ticker {
    let start = dom::now();
    let paint: Paint = Rc::new(move |time| paint((time - start).max(0.0)));
    TICKERS.with_borrow_mut(|tickers| tickers.push(Rc::downgrade(&paint)));
    wake_motion();
    Ticker(Rc::new(paint))
}

/// Calls `paint` on every frame while neither foreground-yielded nor hidden in a background tab.
///
/// Sleeps completely off the rAF loop while paused and wakes automatically when foreground yield
/// releases or the tab becomes visible again.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn repeat_decorative(paint: impl Fn(f64) + 'static) -> Ticker {
    struct DecorativeState {
        start: f64,
        paint: Rc<dyn Fn(f64)>,
        active: RefCell<Option<Paint>>,
    }

    struct DecorativeOwner {
        _state: Rc<DecorativeState>,
        _resume: priority::DecorativeResumeGuard,
        _visibility: dom::VisibilityChangeGuard,
    }

    fn sync_decorative(state: &Rc<DecorativeState>) {
        if priority::decorative_yielded() || dom::hidden() {
            state.active.borrow_mut().take();
            return;
        }
        if state.active.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(state);
        let tick_paint: Paint = Rc::new(move |time| {
            let Some(state) = weak.upgrade() else { return };
            if priority::decorative_yielded() || dom::hidden() {
                state.active.borrow_mut().take();
                return;
            }
            (state.paint)((time - state.start).max(0.0));
        });
        TICKERS.with_borrow_mut(|tickers| tickers.push(Rc::downgrade(&tick_paint)));
        *state.active.borrow_mut() = Some(tick_paint);
        wake_motion();
    }

    let state = Rc::new(DecorativeState {
        start: dom::now(),
        paint: Rc::new(paint),
        active: RefCell::new(None),
    });
    let resume_state = Rc::downgrade(&state);
    let resume = priority::on_decorative_resume(move || {
        if let Some(state) = resume_state.upgrade() {
            sync_decorative(&state);
        }
    });
    let vis_state = Rc::downgrade(&state);
    let visibility = dom::on_visibility_change(move || {
        if let Some(state) = vis_state.upgrade() {
            sync_decorative(&state);
        }
    });
    sync_decorative(&state);
    Ticker(Rc::new(DecorativeOwner {
        _state: state,
        _resume: resume,
        _visibility: visibility,
    }))
}

/// Calls `paint` on every frame with the raw `requestAnimationFrame` clock timestamp.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn repeat_clock(paint: impl Fn(f64) + 'static) -> Ticker {
    let paint: Paint = Rc::new(paint);
    TICKERS.with_borrow_mut(|tickers| tickers.push(Rc::downgrade(&paint)));
    wake_motion();
    Ticker(Rc::new(paint))
}

/// Calls `paint` after `lane::tick` and standard `repeat` tickers in the same animation frame.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn repeat_late(paint: impl Fn(f64) + 'static) -> Ticker {
    let paint: Paint = Rc::new(paint);
    LATE_TICKERS.with_borrow_mut(|tickers| tickers.push(Rc::downgrade(&paint)));
    wake_motion();
    Ticker(Rc::new(paint))
}

fn tick_list(list: &'static std::thread::LocalKey<RefCell<Tickers>>, time: f64) -> bool {
    let tickers: Vec<_> = list.with_borrow_mut(|tickers| {
        tickers.retain(|ticker| ticker.strong_count() > 0);
        tickers.iter().filter_map(Weak::upgrade).collect()
    });
    tickers.iter().for_each(|paint| paint(time));
    drop(tickers);
    list.with_borrow_mut(|tickers| {
        tickers.retain(|ticker| ticker.strong_count() > 0);
        !tickers.is_empty()
    })
}
