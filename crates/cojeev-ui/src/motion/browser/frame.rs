//! `requestAnimationFrame` loops that stop when nothing moves.

use super::dom;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::{Rc, Weak},
    thread::LocalKey,
};
use wasm_bindgen::{JsCast, closure::Closure};

/// Calls `tick` with the frame's time for as long as it returns true.
pub(crate) struct FrameLoop {
    tick: fn(f64) -> bool,
    request: Cell<Option<i32>>,
    callback: OnceCell<Closure<dyn FnMut(f64)>>,
}

impl FrameLoop {
    pub const fn new(tick: fn(f64) -> bool) -> Self {
        Self {
            tick,
            request: Cell::new(None),
            callback: OnceCell::new(),
        }
    }
}

/// Makes sure a frame is coming. A hidden tab gets none.
pub(crate) fn wake(this: &'static LocalKey<FrameLoop>) {
    this.with(|frames| {
        if frames.request.get().is_some() || dom::hidden() {
            return;
        }
        let callback = frames.callback.get_or_init(|| {
            Closure::new(move |time| {
                let tick = this.with(|frames| {
                    frames.request.set(None);
                    frames.tick
                });
                if tick(time) {
                    wake(this);
                }
            })
        });
        let request = dom::window().and_then(|w| {
            w.request_animation_frame(callback.as_ref().unchecked_ref())
                .ok()
        });
        frames.request.set(request);
    });
}

/// Drops the coming frame.
pub(crate) fn sleep(this: &'static LocalKey<FrameLoop>) {
    this.with(|frames| {
        if let (Some(request), Some(window)) = (frames.request.take(), dom::window()) {
            let _ = window.cancel_animation_frame(request);
        }
    });
}

type Paint = Rc<dyn Fn(f64)>;
type Tickers = Vec<Weak<dyn Fn(f64)>>;

thread_local! {
    static REPEATS: FrameLoop = const { FrameLoop::new(repeat_all) };
    static TICKERS: RefCell<Tickers> = const { RefCell::new(Vec::new()) };
}

/// Something that repeats. Dropping it stops it.
pub(crate) struct Ticker(#[expect(dead_code, reason = "holds the closure alive")] Paint);

/// Calls `paint` on every frame from the next, with the milliseconds since now.
pub(crate) fn repeat(paint: impl Fn(f64) + 'static) -> Ticker {
    let start = dom::now();
    let paint: Paint = Rc::new(move |time| paint((time - start).max(0.0)));
    TICKERS.with_borrow_mut(|tickers| tickers.push(Rc::downgrade(&paint)));
    wake(&REPEATS);
    Ticker(paint)
}

fn repeat_all(time: f64) -> bool {
    let tickers: Vec<_> = TICKERS.with_borrow_mut(|tickers| {
        tickers.retain(|ticker| ticker.strong_count() > 0);
        tickers.iter().filter_map(Weak::upgrade).collect()
    });
    tickers.iter().for_each(|paint| paint(time));
    !tickers.is_empty()
}
