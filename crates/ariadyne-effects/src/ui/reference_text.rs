//! Shared text-effect maths, zero-dependency grapheme segmentation, and bounded animation clock
//! ported from `upstream/registry/cojeev/lib/reference-text-math.ts` and
//! `upstream/registry/cojeev/lib/reference-text-motion.ts`.

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::frame;
use crate::motion::{Mount, Stage, use_motion_visibility};

/// Shared typographic scale for reference text effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ReferenceTextSize {
    /// Small compact text size.
    Sm,
    /// Default text size.
    #[default]
    Default,
    /// Large display text size.
    Lg,
}

impl ReferenceTextSize {
    /// Upstream `data-size` / modifier token.
    #[allow(dead_code)]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Shared accent tone for reference text effects.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ReferenceTextTone {
    /// Primary ink tone.
    #[default]
    Ink,
    /// Accent pink tone.
    Pink,
    /// Accent olive tone.
    Olive,
    /// Accent blue tone.
    Blue,
    /// Accent yellow tone.
    Yellow,
}

impl ReferenceTextTone {
    /// Upstream `data-tone` / CSS color token suffix.
    #[allow(dead_code)]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Pink => "pink",
            Self::Olive => "olive",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
        }
    }
}

/// Clamps finite `value` into `[min, max]`, returning `fallback` for non-finite inputs.
#[allow(dead_code)]
pub(crate) fn bounded(value: f64, min: f64, max: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        fallback
    }
}

fn is_regional_indicator(c: char) -> bool {
    matches!(c as u32, 0x1F1E6..=0x1F1FF)
}

fn is_extend_or_zwj_glue(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x0300..=0x036F // Combining Diacritical Marks
            | 0x0483..=0x0489 // Cyrillic combining
            | 0x0591..=0x05BD | 0x05BF | 0x05C1..=0x05C2 | 0x05C4..=0x05C5 | 0x05C7 // Hebrew
            | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x06DF..=0x06E4 | 0x06E7..=0x06E8 | 0x06EA..=0x06ED // Arabic
            | 0x0730..=0x074A // Syriac
            | 0x0900..=0x0903 | 0x093A..=0x094F | 0x0951..=0x0957 | 0x0962..=0x0963 // Devanagari
            | 0x0E31 | 0x0E34..=0x0E3A | 0x0E47..=0x0E4E // Thai
            | 0x1AB0..=0x1AFF // Combining Diacritical Marks Extended
            | 0x1DC0..=0x1DFF // Combining Diacritical Marks Supplement
            | 0x200C // ZWNJ
            | 0x20D0..=0x20FF // Combining Diacritical Marks for Symbols
            | 0xFE00..=0xFE0F // Variation Selectors (incl. VS15/VS16)
            | 0xFE20..=0xFE2F // Combining Half Marks
            | 0x1F3FB..=0x1F3FF // Emoji skin-tone modifiers
            | 0xE0020..=0xE007F // Tag characters
            | 0xE0100..=0xE01EF // Variation Selectors Supplement
    )
}

fn is_extended_pictographic(c: char) -> bool {
    let cp = c as u32;
    matches!(
        cp,
        0x203C | 0x2049 | 0x2122 | 0x2139 | 0x2194..=0x2199 | 0x21A9..=0x21AA
            | 0x231A..=0x231B | 0x2328 | 0x23CF | 0x23E9..=0x23F3 | 0x23F8..=0x23FA
            | 0x24C2 | 0x25AA..=0x25AB | 0x25B6 | 0x25C0 | 0x25FB..=0x25FE
            | 0x2600..=0x27BF | 0x2934..=0x2935 | 0x2B05..=0x2B07 | 0x2B1B..=0x2B1C
            | 0x2B50 | 0x2B55 | 0x3030 | 0x303D | 0x3297 | 0x3299
            | 0x1F000..=0x1FAFF
    )
}

/// Zero-dependency UAX #29 extended grapheme cluster splitter covering CRLF, combining marks,
/// variation selectors, skin-tone modifiers, ZWJ emoji sequences, and paired Regional Indicators.
#[allow(dead_code)]
pub(crate) fn graphemes(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut iter = text.char_indices().peekable();
    while let Some((start, first)) = iter.next() {
        let mut end = start + first.len_utf8();
        if first == '\r' {
            if matches!(iter.peek(), Some(&(_, '\n')))
                && let Some((idx, ch)) = iter.next()
            {
                end = idx + ch.len_utf8();
            }
            out.push(&text[start..end]);
            continue;
        }
        if first == '\n' || first.is_control() {
            out.push(&text[start..end]);
            continue;
        }
        if is_regional_indicator(first) {
            if iter
                .peek()
                .is_some_and(|&(_, second)| is_regional_indicator(second))
                && let Some((idx, ch)) = iter.next()
            {
                end = idx + ch.len_utf8();
            }
            while iter
                .peek()
                .is_some_and(|&(_, next)| is_extend_or_zwj_glue(next))
            {
                if let Some((idx, ch)) = iter.next() {
                    end = idx + ch.len_utf8();
                }
            }
            out.push(&text[start..end]);
            continue;
        }

        let mut prev_picto = is_extended_pictographic(first);
        while let Some(&(_, next)) = iter.peek() {
            if is_extend_or_zwj_glue(next) {
                if let Some((idx, ch)) = iter.next() {
                    end = idx + ch.len_utf8();
                }
                continue;
            }
            if next == '\u{200D}' {
                if let Some((zwj_idx, zwj_ch)) = iter.next() {
                    end = zwj_idx + zwj_ch.len_utf8();
                }
                if prev_picto
                    && iter
                        .peek()
                        .is_some_and(|&(_, joined)| is_extended_pictographic(joined))
                    && let Some((idx, ch)) = iter.next()
                {
                    end = idx + ch.len_utf8();
                    prev_picto = true;
                } else {
                    prev_picto = false;
                }
                continue;
            }
            break;
        }
        out.push(&text[start..end]);
    }
    out
}

/// Smoothstep proximity interpolation matching upstream `proximityWeight`.
#[allow(dead_code)]
pub(crate) fn proximity_weight(distance: f64, radius: f64, from: f64, to: f64) -> f64 {
    let p = 1.0
        - bounded(
            distance / bounded(radius, 1.0, 1000.0, 120.0),
            0.0,
            1.0,
            1.0,
        );
    from + (to - from) * p * p * (3.0 - 2.0 * p)
}

/// Per-word reveal progress along `[0, 1]` matching upstream `scrollWordProgress`.
#[allow(dead_code)]
pub(crate) fn scroll_word_progress(progress: f64, index: usize, count: usize) -> f64 {
    bounded(
        progress * (count.max(1) as f64 + 2.0) - index as f64,
        0.0,
        1.0,
        1.0,
    )
}

/// Discrete phase returned by [`caret_frame`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum CaretPhase {
    Holding,
    Covering,
    Collapsing,
    Typing,
    Complete,
}

impl CaretPhase {
    #[allow(dead_code)]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Holding => "holding",
            Self::Covering => "covering",
            Self::Collapsing => "collapsing",
            Self::Typing => "typing",
            Self::Complete => "complete",
        }
    }
}

/// Output frame of [`caret_frame`].
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code)]
pub(crate) struct CaretFrame {
    pub text: String,
    pub phase: CaretPhase,
    pub cover: f64,
}

/// Computes the caret-swap text, phase, and highlight cover at `progress` (`[0, 1]`).
#[allow(dead_code)]
pub(crate) fn caret_frame(from: &str, to: &str, progress: f64) -> CaretFrame {
    let p = bounded(progress, 0.0, 1.0, 1.0);
    let chars = graphemes(to);
    if p < 0.25 {
        return CaretFrame {
            text: from.to_string(),
            phase: CaretPhase::Holding,
            cover: 0.0,
        };
    }
    if p < 0.42 {
        return CaretFrame {
            text: from.to_string(),
            phase: CaretPhase::Covering,
            cover: (p - 0.25) / 0.17,
        };
    }
    if p < 0.55 {
        return CaretFrame {
            text: String::new(),
            phase: CaretPhase::Collapsing,
            cover: 1.0 - (p - 0.42) / 0.13,
        };
    }
    let count = (chars.len() as f64 * ((p - 0.55) / 0.45).powf(0.7)).ceil() as usize;
    CaretFrame {
        text: chars.into_iter().take(count).collect(),
        phase: if p == 1.0 {
            CaretPhase::Complete
        } else {
            CaretPhase::Typing
        },
        cover: 0.0,
    }
}

/// Physics state for one falling word/glyph in `falling-text`.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub(crate) struct FallingBody {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub w: f64,
    pub h: f64,
    pub angle: f64,
}

/// Steps a [`FallingBody`] inside `[0, width] × [0, height]` with bounded delta `<= 32ms`.
#[allow(dead_code)]
pub(crate) fn fall_step(
    body: FallingBody,
    width: f64,
    height: f64,
    delta: f64,
    gravity: f64,
) -> FallingBody {
    let dt = bounded(delta, 0.0, 32.0, 16.0) / 1000.0;
    let mut vx = body.vx;
    let mut vy = body.vy + bounded(gravity, 0.0, 2400.0, 900.0) * dt;
    let mut x = body.x + vx * dt;
    let mut y = body.y + vy * dt;
    let right = (width - body.w).max(0.0);
    let floor = (height - body.h).max(0.0);
    if x < 0.0 || x > right {
        x = bounded(x, 0.0, right, 0.0);
        vx *= -0.55;
    }
    if y > floor {
        y = floor;
        vy = if vy.abs() < 35.0 { 0.0 } else { -vy * 0.36 };
        vx *= 0.85;
    }
    y = y.max(0.0);
    FallingBody {
        x,
        y,
        vx,
        vy,
        angle: bounded(body.angle + vx * dt * 0.015, -12.0, 12.0, 0.0),
        ..body
    }
}

/// Tracks motion visibility and reduced motion for reference text effects.
#[allow(dead_code)]
pub(crate) struct ReferenceTextHandle {
    pub onmounted: Mount,
    pub visibility: ReadSignal<Stage>,
    pub running: Memo<bool>,
}

/// Shared hook matching upstream `useReferenceText(paused)`.
#[allow(dead_code)]
pub(crate) fn use_reference_text(paused: bool) -> ReferenceTextHandle {
    let (onmounted, visibility) = use_motion_visibility();
    let paused_sig = use_signal(|| paused);
    use_effect(use_reactive(&paused, move |next| {
        ariadyne_foundation::hooks::set_if_changed(paused_sig, next);
    }));
    let running = use_memo(move || {
        let vis = visibility();
        vis.enabled && vis.in_view && !paused_sig()
    });
    ReferenceTextHandle {
        onmounted,
        visibility,
        running,
    }
}

/// Bounded shared `requestAnimationFrame` clock matching upstream `useReferenceClock`.
///
/// Interruption freezes `elapsed`; changing `replay_key` resets `elapsed` to `0.0`.
/// Returning `false` from `draw(elapsed_ms, delta_ms)` stops the clock until restarted.
#[allow(dead_code)]
pub(crate) fn use_reference_clock(
    running: ReadSignal<bool>,
    replay_key: ReadSignal<u64>,
    draw: impl Fn(f64, f64) -> bool + 'static,
) {
    #[cfg(target_arch = "wasm32")]
    {
        type DrawFn = Box<dyn Fn(f64, f64) -> bool>;
        let draw_cb: Rc<RefCell<DrawFn>> =
            use_hook(|| Rc::new(RefCell::new(Box::new(|_, _| false) as DrawFn)));
        *draw_cb.borrow_mut() = Box::new(draw);
        let elapsed = use_hook(|| Rc::new(std::cell::Cell::new(0.0_f64)));
        let previous = use_hook(|| Rc::new(std::cell::Cell::new(0.0_f64)));
        let last_replay = use_hook(|| Rc::new(std::cell::Cell::new(*replay_key.peek())));
        let ticker: Rc<RefCell<Option<frame::Ticker>>> = use_hook(|| Rc::new(RefCell::new(None)));

        let ticker_drop = ticker.clone();
        use_drop(move || {
            let _ = ticker_drop.borrow_mut().take();
        });

        let draw_cb_eff = draw_cb.clone();
        let elapsed_eff = elapsed.clone();
        let previous_eff = previous.clone();
        let last_replay_eff = last_replay.clone();
        let ticker_eff = ticker.clone();
        use_effect(move || {
            let active = running();
            let key = replay_key();
            if last_replay_eff.get() != key {
                last_replay_eff.set(key);
                elapsed_eff.set(0.0);
                previous_eff.set(0.0);
            }
            if !active {
                let _ = ticker_eff.borrow_mut().take();
                previous_eff.set(0.0);
                return;
            }
            previous_eff.set(0.0);
            let draw_tick = draw_cb_eff.clone();
            let elapsed_tick = elapsed_eff.clone();
            let previous_tick = previous_eff.clone();
            let ticker_tick = ticker_eff.clone();
            let new_ticker = frame::repeat(move |now| {
                let prev = previous_tick.get();
                let delta = if prev > 0.0 {
                    (now - prev).clamp(0.0, 32.0)
                } else {
                    0.0
                };
                previous_tick.set(now);
                let next_elapsed = elapsed_tick.get() + delta;
                elapsed_tick.set(next_elapsed);
                if !(draw_tick.borrow())(next_elapsed, delta) {
                    let _ = ticker_tick.borrow_mut().take();
                }
            });
            *ticker_eff.borrow_mut() = Some(new_ticker);
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (running, replay_key, draw);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grapheme_segmentation_preserves_families_flags_and_combining_marks() {
        assert_eq!(
            graphemes("A👨\u{200D}👩\u{200D}👧\u{200D}👦🇮🇳e\u{0301}"),
            vec!["A", "👨\u{200D}👩\u{200D}👧\u{200D}👦", "🇮🇳", "e\u{0301}"]
        );
    }

    #[test]
    fn non_finite_and_extreme_values_remain_bounded() {
        assert_eq!(bounded(f64::NAN, 1.0, 8.0, 4.0), 4.0);
        assert_eq!(bounded(f64::INFINITY, 1.0, 8.0, 4.0), 4.0);
        assert_eq!(bounded(-90.0, 1.0, 8.0, 4.0), 1.0);
        assert_eq!(proximity_weight(0.0, 120.0, 300.0, 800.0), 800.0);
        assert_eq!(proximity_weight(900.0, 120.0, 300.0, 800.0), 300.0);
    }

    #[test]
    fn caret_preserves_endpoints_and_never_splits_a_grapheme() {
        let target = "👩\u{200D}🚀 ready";
        assert_eq!(caret_frame("Before", target, 0.0).text, "Before");
        assert_eq!(caret_frame("Before", target, 1.0).text, target);
        for step in 0..=100 {
            let p = step as f64 / 100.0;
            let frame = caret_frame("Before", target, p);
            if frame.phase == CaretPhase::Typing {
                assert!(target.starts_with(&frame.text), "split at p={p}");
            }
        }
    }

    #[test]
    fn falling_body_remains_inside_stage_after_long_frame() {
        let next = fall_step(
            FallingBody {
                x: 500.0,
                y: 500.0,
                vx: 200.0,
                vy: 500.0,
                w: 80.0,
                h: 32.0,
                angle: 0.0,
            },
            260.0,
            180.0,
            5000.0,
            900.0,
        );
        assert!((0.0..=180.0).contains(&next.x));
        assert!((0.0..=148.0).contains(&next.y));
    }

    #[test]
    fn scroll_reveal_endpoints_preserve_every_word() {
        for i in 0..50 {
            assert_eq!(scroll_word_progress(1.0, i, 50), 1.0);
        }
        assert_eq!(scroll_word_progress(0.0, 0, 50), 0.0);
    }
}
