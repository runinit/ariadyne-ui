//! Public reactive browser and interaction hooks with SSR-safe fallbacks and drop cleanup.
//!
//! Exports [`use_media_query`], [`use_clipboard`], [`use_press_hold`], their handle and state
//! types, and the pure [`PressHoldCore`] state machine.

use crate::motion::{
    BROWSER, Mount,
    browser::{clipboard, dom, timer},
    use_behaviour,
};
use dioxus::prelude::*;
use web_sys::HtmlElement;

const PRESS_HOLD_TICK_MS: f64 = 32.0;

/// Writes `next` into `signal` only when it differs from the current value without subscribing
/// the caller to `signal`, returning `true` if the signal was updated.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn try_set_if_changed<T: PartialEq + 'static>(mut signal: Signal<T>, next: T) -> bool {
    if signal.try_peek().is_ok_and(|cur| *cur != next)
        && let Ok(mut cur) = signal.try_write()
    {
        *cur = next;
        return true;
    }
    false
}

/// Writes `next` into `signal` only when it differs from the current value, returning `true` if
/// the signal was updated.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn set_if_changed<T: PartialEq + 'static>(signal: Signal<T>, next: T) -> bool {
    try_set_if_changed(signal, next)
}

/// Tracks whether a CSS media query matches, returning `false` outside a browser.
///
/// Re-subscribes cleanly when `query` changes and removes the previous `MediaQueryList` listener
/// before attaching a new one or when the calling component drops.
#[must_use]
pub fn use_media_query(query: impl Into<String>) -> ReadSignal<bool> {
    let query = query.into();
    let mut current_query = use_signal(|| query.clone());
    if *current_query.peek() != query {
        current_query.set(query);
    }
    let mut matches = use_signal(|| false);
    let mut listener = use_hook(|| CopyValue::new(None::<dom::Listener>));

    use_effect(move || {
        let q = current_query();
        // Drop the previous listener first so query changes never leave doubled callbacks behind.
        listener.set(None);
        if !BROWSER {
            if *matches.peek() {
                let _ = matches.try_write().map(|mut cur| *cur = false);
            }
            return;
        }
        let Some(mql) = dom::media(&q) else {
            if *matches.peek() {
                let _ = matches.try_write().map(|mut cur| *cur = false);
            }
            return;
        };
        let initial = mql.matches();
        if *matches.peek() != initial {
            let _ = matches.try_write().map(|mut cur| *cur = initial);
        }
        let q_for_cb = q.clone();
        let attached = dom::listen(&mql, "change", move |_: web_sys::Event| {
            let next = dom::media(&q_for_cb).is_some_and(|m| m.matches());
            set_if_changed(matches, next);
        });
        listener.set(Some(attached));
    });

    use_drop(move || {
        let _ = listener.try_write().map(|mut slot| *slot = None);
    });

    matches.into()
}

/// Lifecycle state reported by [`use_clipboard`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ClipboardStatus {
    /// Ready to copy, or reset after a previous copy completed.
    #[default]
    Idle,
    /// An asynchronous clipboard write is in progress.
    Copying,
    /// The latest copy succeeded.
    Copied,
    /// The copy failed or ran outside a browser environment.
    Error,
}

/// State and controls returned by [`use_clipboard`].
#[derive(Clone, Copy)]
pub struct ClipboardHandle {
    /// Current copy status.
    pub status: ReadSignal<ClipboardStatus>,
    /// Copies the supplied text using the optional mounted trigger's document context.
    pub copy: Callback<String>,
    /// Cancels any pending reset timer and returns [`Self::status`] to [`ClipboardStatus::Idle`].
    pub reset: Callback<()>,
    /// Optional `onmounted` callback binding the trigger element for focus-safe fallback copying.
    pub mount: Mount,
}

/// Copies text to the clipboard with fallback selection handling and optional auto-reset.
///
/// Outside `wasm32`, invoking [`ClipboardHandle::copy`] immediately sets
/// [`ClipboardStatus::Error`] without spawning async work. Stale async writes are discarded via a
/// generation counter so newer copies or resets always win.
#[must_use]
pub fn use_clipboard(reset_after_ms: Option<u32>) -> ClipboardHandle {
    let status = use_signal(|| ClipboardStatus::Idle);
    let mut trigger = use_hook(|| CopyValue::new(None::<HtmlElement>));
    let mut reset_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));
    let mut generation = use_hook(|| CopyValue::new(0u64));
    let mut reset_delay = use_hook(|| CopyValue::new(reset_after_ms));
    reset_delay.set(reset_after_ms);

    let mount = use_behaviour(move |el| {
        let _ = trigger.try_write().map(|mut slot| *slot = Some(el));
        struct ClearTrigger(CopyValue<Option<HtmlElement>>);
        impl Drop for ClearTrigger {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut slot| *slot = None);
            }
        }
        ClearTrigger(trigger)
    });

    let reset = use_callback(move |()| {
        if let Ok(mut current) = generation.try_write() {
            *current = current.wrapping_add(1);
        }
        let _ = reset_timer.try_write().map(|mut slot| *slot = None);
        set_if_changed(status, ClipboardStatus::Idle);
    });

    let copy = use_callback(move |text: String| {
        let Ok(mut token_guard) = generation.try_write() else {
            return;
        };
        *token_guard = token_guard.wrapping_add(1);
        let token = *token_guard;
        drop(token_guard);

        let _ = reset_timer.try_write().map(|mut slot| *slot = None);
        if !BROWSER {
            set_if_changed(status, ClipboardStatus::Error);
            return;
        }
        set_if_changed(status, ClipboardStatus::Copying);
        let el = trigger.try_read().ok().and_then(|slot| slot.clone());
        let delay_ms = reset_delay.try_read().ok().and_then(|slot| *slot);
        spawn(async move {
            let ok = clipboard::copy_text(el.as_ref(), &text).await;
            if !generation.try_read().is_ok_and(|g| *g == token) {
                return;
            }
            if ok {
                set_if_changed(status, ClipboardStatus::Copied);
                if let Some(ms) = delay_ms {
                    let pending = timer::after(f64::from(ms), move || {
                        if generation.try_read().is_ok_and(|g| *g == token) {
                            set_if_changed(status, ClipboardStatus::Idle);
                        }
                    });
                    let _ = reset_timer
                        .try_write()
                        .map(|mut slot| *slot = Some(pending));
                }
            } else {
                set_if_changed(status, ClipboardStatus::Error);
            }
        });
    });

    use_drop(move || {
        if let Ok(mut current) = generation.try_write() {
            *current = current.wrapping_add(1);
        }
        let _ = reset_timer.try_write().map(|mut slot| *slot = None);
        let _ = trigger.try_write().map(|mut slot| *slot = None);
    });

    ClipboardHandle {
        status: status.into(),
        copy,
        reset,
        mount,
    }
}

/// Lifecycle state reported by [`PressHoldCore`] and [`use_press_hold`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PressHoldState {
    /// Waiting for a hold gesture to begin.
    #[default]
    Idle,
    /// Actively holding toward completion.
    Holding,
    /// Hold reached its full duration and completed.
    Completed,
    /// Hold was released or cancelled before completing.
    Cancelled,
}

/// Pure, clock-injected state machine backing [`use_press_hold`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressHoldCore {
    duration_ms: u32,
    state: PressHoldState,
    progress: f64,
    started_at_ms: Option<f64>,
}

impl PressHoldCore {
    /// Creates an idle press-and-hold state machine configured for `duration_ms`.
    #[must_use]
    pub const fn new(duration_ms: u32) -> Self {
        Self {
            duration_ms,
            state: PressHoldState::Idle,
            progress: 0.0,
            started_at_ms: None,
        }
    }

    /// Returns the current [`PressHoldState`].
    #[must_use]
    pub const fn state(self) -> PressHoldState {
        self.state
    }

    /// Returns normalized progress in `0.0..=1.0`.
    #[must_use]
    pub const fn progress(self) -> f64 {
        self.progress
    }

    /// Returns the configured hold duration in milliseconds.
    #[must_use]
    pub const fn duration_ms(self) -> u32 {
        self.duration_ms
    }

    /// Starts a new hold at `now_ms`.
    ///
    /// Transitions `Idle`, `Cancelled`, or `Completed` to [`PressHoldState::Holding`] and returns
    /// `true`. Returns `false` if already holding.
    pub fn start(&mut self, now_ms: f64) -> bool {
        if self.state == PressHoldState::Holding {
            return false;
        }
        self.state = PressHoldState::Holding;
        self.progress = 0.0;
        self.started_at_ms = Some(if now_ms.is_finite() { now_ms } else { 0.0 });
        true
    }

    /// Advances an active hold to `now_ms`.
    ///
    /// Clamps [`Self::progress`] to `0.0..=1.0`. Returns `true` exactly once when the elapsed time
    /// reaches [`Self::duration_ms`] and transitions to [`PressHoldState::Completed`].
    pub fn tick(&mut self, now_ms: f64) -> bool {
        if self.state != PressHoldState::Holding {
            return false;
        }
        let started = self.started_at_ms.unwrap_or(0.0);
        let elapsed = if now_ms.is_finite() {
            (now_ms - started).max(0.0)
        } else {
            0.0
        };
        let duration = f64::from(self.duration_ms);
        if duration <= 0.0 || elapsed >= duration {
            self.state = PressHoldState::Completed;
            self.progress = 1.0;
            self.started_at_ms = None;
            return true;
        }
        self.progress = (elapsed / duration).clamp(0.0, 1.0);
        false
    }

    /// Cancels an active hold, returning `true` only when transitioning out of
    /// [`PressHoldState::Holding`].
    pub fn cancel(&mut self) -> bool {
        if self.state != PressHoldState::Holding {
            return false;
        }
        self.state = PressHoldState::Cancelled;
        self.progress = 0.0;
        self.started_at_ms = None;
        true
    }

    /// Resets the state machine back to [`PressHoldState::Idle`] with zero progress.
    pub fn reset(&mut self) {
        self.state = PressHoldState::Idle;
        self.progress = 0.0;
        self.started_at_ms = None;
    }
}

/// State and controls returned by [`use_press_hold`].
#[derive(Clone, Copy)]
pub struct PressHoldHandle {
    /// Current hold state.
    pub state: ReadSignal<PressHoldState>,
    /// Normalized hold progress in `0.0..=1.0`.
    pub progress: ReadSignal<f64>,
    /// Begins a hold if one is not already active.
    pub start: Callback<()>,
    /// Cancels an active hold without firing completion.
    pub cancel: Callback<()>,
    /// Cancels timers and returns the handle to [`PressHoldState::Idle`].
    pub reset: Callback<()>,
}

fn schedule_press_tick(
    token: u64,
    generation: CopyValue<u64>,
    mut core: CopyValue<PressHoldCore>,
    progress: Signal<f64>,
    mut tick_timer: CopyValue<Option<timer::Timer>>,
) {
    let next = timer::after(PRESS_HOLD_TICK_MS, move || {
        if !generation.try_read().is_ok_and(|g| *g == token) {
            return;
        }
        let (holding, pct) = match core.try_write() {
            Ok(mut c) if c.state() == PressHoldState::Holding => {
                let now = dom::now();
                let started = c.started_at_ms.unwrap_or(now);
                let duration = f64::from(c.duration_ms());
                // Reserve the final transition to 1.0 and Completed for the single completion timer.
                let pct = if duration > 0.0 {
                    ((now - started).max(0.0) / duration).clamp(0.0, 0.99)
                } else {
                    0.99
                };
                c.progress = pct;
                (true, pct)
            }
            _ => (false, 0.0),
        };
        if holding {
            set_if_changed(progress, pct);
            schedule_press_tick(token, generation, core, progress, tick_timer);
        }
    });
    let _ = tick_timer.try_write().map(|mut slot| *slot = Some(next));
}

/// Manages a cancellable timed confirmation gesture with reduced-motion support.
///
/// When `prefers-reduced-motion: reduce` is active, intermediate progress ticks are skipped (so
/// progress stays at `0.0` while holding and jumps to `1.0` on completion) while preserving the
/// timed confirmation. `on_complete` fires at most once per hold and never after cancellation or
/// unmount.
#[must_use]
pub fn use_press_hold(duration_ms: u32, on_complete: Callback<()>) -> PressHoldHandle {
    let mut core = use_hook(|| CopyValue::new(PressHoldCore::new(duration_ms)));
    let mut configured_duration = use_hook(|| CopyValue::new(duration_ms));
    configured_duration.set(duration_ms);
    let state = use_signal(|| PressHoldState::Idle);
    let progress = use_signal(|| 0.0f64);
    let mut complete_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));
    let mut tick_timer = use_hook(|| CopyValue::new(None::<timer::Timer>));
    let mut generation = use_hook(|| CopyValue::new(0u64));

    let start = use_callback(move |()| {
        let now = if BROWSER { dom::now() } else { 0.0 };
        let ms = configured_duration.try_read().ok().map_or(0, |d| *d);
        let started = match core.try_write() {
            Ok(mut c) => {
                if c.state() == PressHoldState::Holding {
                    false
                } else {
                    if c.duration_ms() != ms {
                        *c = PressHoldCore::new(ms);
                    }
                    c.start(now)
                }
            }
            Err(_) => return,
        };
        if !started {
            return;
        }
        let Ok(mut token_guard) = generation.try_write() else {
            return;
        };
        *token_guard = token_guard.wrapping_add(1);
        let token = *token_guard;
        drop(token_guard);

        let _ = complete_timer.try_write().map(|mut slot| *slot = None);
        let _ = tick_timer.try_write().map(|mut slot| *slot = None);
        set_if_changed(state, PressHoldState::Holding);
        set_if_changed(progress, 0.0);

        if !BROWSER {
            return;
        }

        let done_timer = timer::after(f64::from(ms), move || {
            if !generation.try_read().is_ok_and(|g| *g == token) {
                return;
            }
            let _ = tick_timer.try_write().map(|mut slot| *slot = None);
            let _ = complete_timer.try_write().map(|mut slot| *slot = None);
            let target_now = dom::now().max(now + f64::from(ms));
            let completed = core
                .try_write()
                .ok()
                .is_some_and(|mut c| c.tick(target_now));
            if completed {
                set_if_changed(state, PressHoldState::Completed);
                set_if_changed(progress, 1.0);
                on_complete.call(());
            }
        });
        let _ = complete_timer
            .try_write()
            .map(|mut slot| *slot = Some(done_timer));

        if !dom::reduced() && ms > 0 {
            schedule_press_tick(token, generation, core, progress, tick_timer);
        }
    });

    let cancel = use_callback(move |()| {
        let cancelled = core.try_write().ok().is_some_and(|mut c| c.cancel());
        if !cancelled {
            return;
        }
        if let Ok(mut current) = generation.try_write() {
            *current = current.wrapping_add(1);
        }
        let _ = complete_timer.try_write().map(|mut slot| *slot = None);
        let _ = tick_timer.try_write().map(|mut slot| *slot = None);
        set_if_changed(state, PressHoldState::Cancelled);
        set_if_changed(progress, 0.0);
    });

    let reset = use_callback(move |()| {
        if let Ok(mut current) = generation.try_write() {
            *current = current.wrapping_add(1);
        }
        let _ = complete_timer.try_write().map(|mut slot| *slot = None);
        let _ = tick_timer.try_write().map(|mut slot| *slot = None);
        let _ = core.try_write().map(|mut c| c.reset());
        set_if_changed(state, PressHoldState::Idle);
        set_if_changed(progress, 0.0);
    });

    use_drop(move || {
        if let Ok(mut current) = generation.try_write() {
            *current = current.wrapping_add(1);
        }
        let _ = complete_timer.try_write().map(|mut slot| *slot = None);
        let _ = tick_timer.try_write().map(|mut slot| *slot = None);
        let _ = core.try_write().map(|mut c| c.reset());
    });

    PressHoldHandle {
        state: state.into(),
        progress: progress.into(),
        start,
        cancel,
        reset,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_hold_core_transitions_and_completes_once() {
        let mut core = PressHoldCore::new(900);
        assert_eq!(core.state(), PressHoldState::Idle);
        assert_eq!(core.progress(), 0.0);
        assert_eq!(core.duration_ms(), 900);

        assert!(!core.tick(100.0));
        assert!(!core.cancel());

        assert!(core.start(100.0));
        assert_eq!(core.state(), PressHoldState::Holding);
        assert_eq!(core.progress(), 0.0);
        assert!(!core.start(200.0));

        assert!(!core.tick(550.0));
        assert!((core.progress() - 0.5).abs() < f64::EPSILON);
        assert_eq!(core.state(), PressHoldState::Holding);

        assert!(core.tick(1000.0));
        assert_eq!(core.state(), PressHoldState::Completed);
        assert_eq!(core.progress(), 1.0);
        assert!(!core.tick(1500.0));
        assert!(!core.cancel());

        assert!(core.start(2000.0));
        assert_eq!(core.state(), PressHoldState::Holding);
        assert_eq!(core.progress(), 0.0);
    }

    #[test]
    fn press_hold_core_handles_cancel_reset_and_edge_values() {
        let mut core = PressHoldCore::new(400);
        assert!(core.start(f64::NAN));
        assert!(!core.tick(f64::NAN));
        assert_eq!(core.progress(), 0.0);
        assert!(!core.tick(-50.0));
        assert_eq!(core.progress(), 0.0);
        assert!(core.cancel());
        assert_eq!(core.state(), PressHoldState::Cancelled);
        assert_eq!(core.progress(), 0.0);
        assert!(!core.cancel());

        assert!(core.start(10.0));
        core.reset();
        assert_eq!(core.state(), PressHoldState::Idle);
        assert_eq!(core.progress(), 0.0);

        let mut zero = PressHoldCore::new(0);
        assert!(zero.start(50.0));
        assert!(zero.tick(50.0));
        assert_eq!(zero.state(), PressHoldState::Completed);
        assert_eq!(zero.progress(), 1.0);
    }

    #[test]
    fn use_media_query_returns_false_outside_browser() {
        let mut dom = VirtualDom::new(|| {
            let query = use_signal(|| "(max-width: 768px)".to_string());
            let matches = use_media_query(query());
            use_context_provider(|| (query, matches));
            let is_match = matches();
            rsx! { span { "{is_match}" } }
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("false"));

        let (mut query, matches) = dom.in_scope(
            ScopeId::APP,
            consume_context::<(Signal<String>, ReadSignal<bool>)>,
        );
        dom.in_runtime(|| {
            assert!(!matches());
            query.set("(min-width: 1px)".to_string());
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.in_runtime(|| assert!(!matches()));
    }

    #[test]
    fn use_clipboard_reports_error_outside_browser_and_resets_to_idle() {
        let mut dom = VirtualDom::new(|| {
            let handle = use_clipboard(Some(1500));
            use_context_provider(|| handle);
            let status = (handle.status)();
            rsx! { span { "{status:?}" } }
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("Idle"));

        let handle = dom.in_scope(ScopeId::APP, consume_context::<ClipboardHandle>);
        dom.in_runtime(|| {
            assert_eq!((handle.status)(), ClipboardStatus::Idle);
            handle.copy.call("ariadyne".to_string());
            assert_eq!((handle.status)(), ClipboardStatus::Error);
            handle.reset.call(());
            assert_eq!((handle.status)(), ClipboardStatus::Idle);
        });
    }

    #[test]
    fn use_press_hold_handles_start_cancel_and_reset_outside_browser() {
        let mut dom = VirtualDom::new(|| {
            let mut completed = use_signal(|| 0u32);
            let on_complete = use_callback(move |()| completed += 1);
            let handle = use_press_hold(900, on_complete);
            use_context_provider(|| (handle, completed));
            let state = (handle.state)();
            rsx! { span { "{state:?}" } }
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("Idle"));

        let (handle, completed) = dom.in_scope(
            ScopeId::APP,
            consume_context::<(PressHoldHandle, Signal<u32>)>,
        );
        dom.in_runtime(|| {
            assert_eq!((handle.state)(), PressHoldState::Idle);
            assert_eq!((handle.progress)(), 0.0);

            handle.start.call(());
            assert_eq!((handle.state)(), PressHoldState::Holding);
            assert_eq!((handle.progress)(), 0.0);

            handle.start.call(());
            assert_eq!((handle.state)(), PressHoldState::Holding);

            handle.cancel.call(());
            assert_eq!((handle.state)(), PressHoldState::Cancelled);
            assert_eq!((handle.progress)(), 0.0);

            handle.cancel.call(());
            assert_eq!((handle.state)(), PressHoldState::Cancelled);

            handle.start.call(());
            assert_eq!((handle.state)(), PressHoldState::Holding);

            handle.reset.call(());
            assert_eq!((handle.state)(), PressHoldState::Idle);
            assert_eq!((handle.progress)(), 0.0);
            assert_eq!(completed(), 0);
        });
    }
}
