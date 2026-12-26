//! One `requestAnimationFrame` loop, which stops when nothing moves.

use super::{dom, lane, morph};
use std::{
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
    request: Cell<Option<i32>>,
    callback: OnceCell<Closure<dyn FnMut(f64)>>,
}

thread_local! {
    static FRAMES: Frames = Frames::default();
    static TICKERS: RefCell<Tickers> = const { RefCell::new(Vec::new()) };
}

fn run(time: f64) {
    // Whatever this frame wakes waits for the next one.
    let (motion, outlines) = FRAMES.with(|frames| {
        frames.request.set(None);
        (frames.motion.take(), frames.outlines.take())
    });
    if motion && (repeat_all(time) | lane::tick(time)) {
        wake_motion();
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

type Paint = Rc<dyn Fn(f64)>;
type Tickers = Vec<Weak<dyn Fn(f64)>>;

/// Something that repeats. Dropping it stops it.
pub(crate) struct Ticker(#[expect(dead_code, reason = "holds the closure alive")] Paint);

/// Calls `paint` on every frame from the next, with the milliseconds since now.
pub(crate) fn repeat(paint: impl Fn(f64) + 'static) -> Ticker {
    repeat_rc(Rc::new(paint))
}

fn repeat_rc(paint: Paint) -> Ticker {
    let start = dom::now();
    let paint: Paint = Rc::new(move |time| paint((time - start).max(0.0)));
    TICKERS.with_borrow_mut(|tickers| tickers.push(Rc::downgrade(&paint)));
    wake_motion();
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
