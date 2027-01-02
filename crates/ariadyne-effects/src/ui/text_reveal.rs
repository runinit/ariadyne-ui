//! Bounded text entrance reveal with word, grapheme, line, and full-text splits.
//!
//! `text` and `replay_key` accept reactive `ReadSignal` values so updates can replay or refresh
//! without remounting the host. Outside a browser, the component renders still, fully legible
//! markup with `data-motion-quiet="true"` and no inline motion styles.
//!
//! Upstream prop notes:
//! - `as` is named `as_tag` because `as` is a Rust keyword.
//! - `replayKey?: string | number` is typed as `replay_key: ReadSignal<u64>` to match the sibling
//!   text-motion components (`falling_text`, `particle_text`, `reference_text`).

use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{BROWSER, use_motion_visibility},
    ui::reference_text::graphemes,
};
use ariadyne_foundation::hooks::set_if_changed;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
use crate::motion::{
    animation::bezier,
    browser::{
        dom::{self, StyleExt},
        frame,
    },
    choreography::ease,
};

/// Maximum number of grapheme clusters measured before falling back to natural prose layout.
pub const TEXT_LINE_LIMIT: usize = 4000;

/// One browser-measured text row with UTF-8 byte offsets into the source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLine {
    /// Text slice for this wrapped row (excluding any explicit trailing newline).
    pub text: String,
    /// Inclusive UTF-8 byte offset in the source text.
    pub start: usize,
    /// Exclusive UTF-8 byte offset in the source text.
    pub end: usize,
}

/// One measured grapheme cluster with its UTF-8 byte range and vertical center.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeasuredGrapheme {
    /// Inclusive UTF-8 byte offset in the source text.
    pub start: usize,
    /// Exclusive UTF-8 byte offset in the source text.
    pub end: usize,
    /// Vertical center of the painted glyph box in viewport pixels.
    pub top: f64,
}

/// Groups measured graphemes into wrapped lines, preserving Unicode and explicit empty lines.
pub fn group_text_lines(text: &str, units: &[MeasuredGrapheme], tolerance: f64) -> Vec<TextLine> {
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut top: Option<f64> = None;
    for unit in units {
        let content = &text[unit.start..unit.end];
        if content.contains('\n') {
            lines.push(TextLine {
                text: text[start..unit.start].to_string(),
                start,
                end: unit.start,
            });
            start = unit.end;
            top = None;
        } else {
            if let Some(prev_top) = top
                && (unit.top - prev_top).abs() > tolerance
            {
                lines.push(TextLine {
                    text: text[start..unit.start].to_string(),
                    start,
                    end: unit.start,
                });
                start = unit.start;
            }
            top = Some(unit.top);
        }
    }
    if start < text.len() || !lines.is_empty() {
        lines.push(TextLine {
            text: text[start..].to_string(),
            start,
            end: text.len(),
        });
    }
    lines
}

/// Element tag rendered for [`TextReveal`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextRevealAs {
    /// Inline `<span>` (default).
    #[default]
    Span,
    /// Paragraph `<p>`.
    P,
    /// Heading `<h1>`.
    H1,
    /// Heading `<h2>`.
    H2,
    /// Heading `<h3>`.
    H3,
}

/// Entrance motion style for [`TextReveal`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextRevealVariant {
    /// Slide up/down gently while fading in.
    #[default]
    Rise,
    /// Opacity fade only.
    Fade,
    /// Fade while clearing blur.
    Soften,
    /// Rotate in around the bottom edge in perspective.
    Fold,
    /// Pop from smaller through a subtle overshoot to rest.
    Bloom,
    /// Scale subtly up from 0.96 to 1.0.
    Scale,
    /// Settle down slightly from 1.04 while shifting into place.
    Settle,
}

impl TextRevealVariant {
    /// Upstream `data-reveal-variant` token.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rise => "rise",
            Self::Fade => "fade",
            Self::Soften => "soften",
            Self::Fold => "fold",
            Self::Bloom => "bloom",
            Self::Scale => "scale",
            Self::Settle => "settle",
        }
    }
}

/// Granularity used to split the revealed text into animated units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextRevealSplit {
    /// Animate word by word (default).
    #[default]
    Word,
    /// Animate grapheme cluster by grapheme cluster, keeping emoji and marks intact.
    Grapheme,
    /// Animate the entire text as a single unit.
    Text,
    /// Measure actual browser line wrapping and animate row by row.
    Line,
}

impl TextRevealSplit {
    /// Upstream `data-reveal-split` token.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Word => "word",
            Self::Grapheme => "grapheme",
            Self::Text => "text",
            Self::Line => "line",
        }
    }
}

/// Vertical direction for directional reveal variants (`rise`, `fold`, `settle`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextRevealDirection {
    /// Travel upward into place (default).
    #[default]
    Up,
    /// Travel downward into place.
    Down,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum WordToken<'a> {
    Space(&'a str),
    Word(&'a str),
}

/// Splits text on runs of whitespace, keeping whitespace segments as plain text nodes.
fn split_words(text: &str) -> Vec<WordToken<'_>> {
    let mut tokens = Vec::new();
    let mut start = 0;
    let mut in_space: Option<bool> = None;
    for (idx, ch) in text.char_indices() {
        let ws = ch.is_whitespace();
        match in_space {
            None => {
                in_space = Some(ws);
                start = idx;
            }
            Some(prev) if prev != ws => {
                let slice = &text[start..idx];
                tokens.push(if prev {
                    WordToken::Space(slice)
                } else {
                    WordToken::Word(slice)
                });
                start = idx;
                in_space = Some(ws);
            }
            Some(_) => {}
        }
    }
    if let Some(prev) = in_space {
        let slice = &text[start..];
        tokens.push(if prev {
            WordToken::Space(slice)
        } else {
            WordToken::Word(slice)
        });
    }
    tokens
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LineMeasurement {
    text: String,
    lines: Option<Vec<TextLine>>,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct PlayToken {
    text: String,
    replay_key: u64,
    variant: TextRevealVariant,
    split: TextRevealSplit,
    direction: TextRevealDirection,
}

#[cfg(any(target_arch = "wasm32", test))]
const DEFAULT_STAGGER_S: f64 = 0.035;

/// Computes bounded reveal `(duration_ms, step_ms)` for `unit_count` units.
#[cfg(any(target_arch = "wasm32", test))]
fn reveal_timing(duration: f64, stagger: f64, unit_count: usize) -> (f64, f64) {
    let ms = if duration.is_finite() {
        duration.clamp(0.0, 1500.0)
    } else {
        480.0
    };
    let requested_step = if stagger.is_finite() {
        stagger.clamp(0.0, 120.0) / 1000.0
    } else {
        DEFAULT_STAGGER_S
    };
    let denom = unit_count.saturating_sub(1).max(1) as f64;
    let step_ms = requested_step.min(0.6 / denom) * 1000.0;
    (ms, step_ms)
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::*;
    use std::cell::Cell;
    use wasm_bindgen::JsValue;

    struct GraphemeSpan {
        start: usize,
        end: usize,
        utf16_start: u32,
        utf16_end: u32,
        is_newline: bool,
        is_ws: bool,
    }

    fn grapheme_top(range: &web_sys::Range, node: &web_sys::Node, span: &GraphemeSpan) -> f64 {
        let _ = range.set_start(node, span.utf16_start);
        let _ = range.set_end(node, span.utf16_end);
        let mut best: Option<web_sys::DomRect> = None;
        let mut best_area = -1.0_f64;
        if let Some(rects) = range.get_client_rects() {
            for idx in 0..rects.length() {
                if let Some(rect) = rects.item(idx) {
                    let area = rect.width() * rect.height();
                    if area > best_area {
                        best_area = area;
                        best = Some(rect);
                    }
                }
            }
        }
        let rect = best.unwrap_or_else(|| range.get_bounding_client_rect());
        rect.top() + rect.height() / 2.0
    }

    /// Measures wrapped lines inside a plain-text element by checking word boundaries first and
    /// binary-searching only the segment containing each line wrap (`O(lines * log N)`).
    pub(super) fn measure_text_lines(element: &HtmlElement, text: &str) -> Option<Vec<TextLine>> {
        if text.is_empty() {
            return Some(Vec::new());
        }
        let node = element.first_child()?;
        if node.node_type() != web_sys::Node::TEXT_NODE {
            return None;
        }
        let doc = dom::document()?;
        let range = doc.create_range().ok()?;
        let style = dom::computed_style(element);
        let line_height = style
            .as_ref()
            .and_then(|s| s.get_property_value("line-height").ok())
            .and_then(|v| parse_px(&v))
            .filter(|v| *v > 0.0)
            .unwrap_or_else(|| {
                style
                    .as_ref()
                    .and_then(|s| s.get_property_value("font-size").ok())
                    .and_then(|v| parse_px(&v))
                    .unwrap_or(16.0)
                    * 1.2
            });
        let tolerance = (line_height * 0.45).max(4.0);

        let mut spans = Vec::new();
        let mut byte_offset = 0usize;
        let mut utf16_offset = 0u32;
        for segment in graphemes(text) {
            if spans.len() >= TEXT_LINE_LIMIT {
                return None;
            }
            let seg_bytes = segment.len();
            let seg_utf16 = segment.encode_utf16().count() as u32;
            spans.push(GraphemeSpan {
                start: byte_offset,
                end: byte_offset + seg_bytes,
                utf16_start: utf16_offset,
                utf16_end: utf16_offset + seg_utf16,
                is_newline: segment.contains('\n'),
                is_ws: segment.chars().all(char::is_whitespace),
            });
            byte_offset += seg_bytes;
            utf16_offset += seg_utf16;
        }

        let mut lines = Vec::new();
        let mut line_byte_start = 0usize;
        let mut p_start = 0usize;
        while p_start < spans.len() {
            let p_end = spans[p_start..]
                .iter()
                .position(|s| s.is_newline)
                .map_or(spans.len(), |rel| p_start + rel);

            if p_start < p_end {
                let mut cur = p_start;
                while cur < p_end {
                    let cur_top = grapheme_top(&range, &node, &spans[cur]);
                    let last = p_end - 1;
                    if cur == last
                        || (grapheme_top(&range, &node, &spans[last]) - cur_top).abs() <= tolerance
                    {
                        break;
                    }
                    let mut word_ends = Vec::new();
                    let mut i = cur + 1;
                    while i < p_end {
                        if !spans[i].is_ws && (i + 1 == p_end || spans[i + 1].is_ws) {
                            word_ends.push(i);
                        }
                        i += 1;
                    }
                    let (mut lo, mut hi) = (cur + 1, last);
                    if !word_ends.is_empty() {
                        let mut w_lo = 0usize;
                        let mut w_hi = word_ends.len();
                        while w_lo < w_hi {
                            let w_mid = w_lo + (w_hi - w_lo) / 2;
                            let probe = word_ends[w_mid];
                            if (grapheme_top(&range, &node, &spans[probe]) - cur_top).abs()
                                > tolerance
                            {
                                w_hi = w_mid;
                            } else {
                                w_lo = w_mid + 1;
                            }
                        }
                        if w_lo > 0 {
                            lo = word_ends[w_lo - 1] + 1;
                        }
                        if w_lo < word_ends.len() {
                            hi = word_ends[w_lo];
                        }
                    }
                    while lo < hi {
                        let mid = lo + (hi - lo) / 2;
                        if (grapheme_top(&range, &node, &spans[mid]) - cur_top).abs() > tolerance {
                            hi = mid;
                        } else {
                            lo = mid + 1;
                        }
                    }
                    let brk_byte = spans[lo].start;
                    lines.push(TextLine {
                        text: text[line_byte_start..brk_byte].to_string(),
                        start: line_byte_start,
                        end: brk_byte,
                    });
                    line_byte_start = brk_byte;
                    cur = lo;
                }
            }

            if p_end < spans.len() {
                let nl = &spans[p_end];
                lines.push(TextLine {
                    text: text[line_byte_start..nl.start].to_string(),
                    start: line_byte_start,
                    end: nl.start,
                });
                line_byte_start = nl.end;
                p_start = p_end + 1;
            } else {
                p_start = p_end;
            }
        }
        if line_byte_start < text.len() || !lines.is_empty() {
            lines.push(TextLine {
                text: text[line_byte_start..].to_string(),
                start: line_byte_start,
                end: text.len(),
            });
        }
        Some(lines)
    }

    fn parse_px(raw: &str) -> Option<f64> {
        let trimmed = raw.trim();
        let num = trimmed.strip_suffix("px").unwrap_or(trimmed);
        num.parse::<f64>().ok().filter(|v| v.is_finite())
    }

    fn style_signature(measure: &HtmlElement) -> String {
        let Some(style) = dom::window().and_then(|w| w.get_computed_style(measure).ok().flatten())
        else {
            return format!("{}", measure.client_width());
        };
        let prop = |name: &str| style.get_property_value(name).unwrap_or_default();
        [
            measure.client_width().to_string(),
            prop("font"),
            prop("font-family"),
            prop("font-weight"),
            prop("font-size"),
            prop("font-stretch"),
            prop("font-variation-settings"),
            prop("font-feature-settings"),
            prop("letter-spacing"),
            prop("word-spacing"),
            prop("line-height"),
            prop("text-transform"),
            prop("text-indent"),
            prop("direction"),
        ]
        .join("|")
    }

    const REVEAL_ANCESTOR_ATTRS: &[&str] = &["style", "class", "dir", "lang", "data-theme"];

    pub(super) struct LineObserverGuard {
        alive: Rc<Cell<bool>>,
        pending: Rc<RefCell<Option<frame::Ticker>>>,
        _resize: Option<dom::Resizes>,
        _mutations: Option<dom::AncestorWatch>,
        _window_resize: Option<dom::Listener>,
        _fonts_loadingdone: Option<dom::Listener>,
        _fonts_ready: dom::FontsReadyGuard,
    }

    impl Drop for LineObserverGuard {
        fn drop(&mut self) {
            self.alive.set(false);
            let _ = self.pending.borrow_mut().take();
        }
    }

    pub(super) fn observe_lines(
        element: HtmlElement,
        text: String,
        on_result: Callback<LineMeasurement>,
    ) -> Option<LineObserverGuard> {
        let measure = element
            .query_selector("[data-reveal-measure]")
            .ok()
            .flatten()?
            .dyn_into::<HtmlElement>()
            .ok()?;

        let alive = Rc::new(Cell::new(true));
        let pending: Rc<RefCell<Option<frame::Ticker>>> = Rc::new(RefCell::new(None));
        let measured_sig = Rc::new(RefCell::new(String::new()));
        let last_lines: Rc<RefCell<Option<Option<Vec<TextLine>>>>> = Rc::new(RefCell::new(None));

        let schedule: Rc<dyn Fn(bool)> = {
            let alive = Rc::clone(&alive);
            let pending = Rc::clone(&pending);
            let measured_sig = Rc::clone(&measured_sig);
            let last_lines = Rc::clone(&last_lines);
            let element = element.clone();
            let measure = measure.clone();
            let text = text.clone();
            Rc::new(move |reset_sig: bool| {
                if reset_sig {
                    measured_sig.borrow_mut().clear();
                } else if pending.borrow().is_some() {
                    return;
                }
                let _ = pending.borrow_mut().take();
                let alive_tick = Rc::clone(&alive);
                let pending_tick = Rc::clone(&pending);
                let measured_sig = Rc::clone(&measured_sig);
                let last_lines = Rc::clone(&last_lines);
                let element = element.clone();
                let measure = measure.clone();
                let text = text.clone();
                let ticker = frame::repeat(move |_| {
                    let _ = pending_tick.borrow_mut().take();
                    if !alive_tick.get() || element.get_bounding_client_rect().width() == 0.0 {
                        return;
                    }
                    let sig = style_signature(&measure);
                    if *measured_sig.borrow() == sig {
                        return;
                    }
                    *measured_sig.borrow_mut() = sig;
                    let lines = measure_text_lines(&measure, &text);
                    if last_lines.borrow().as_ref() != Some(&lines) {
                        *last_lines.borrow_mut() = Some(lines.clone());
                        on_result.call(LineMeasurement {
                            text: text.clone(),
                            lines,
                        });
                    }
                });
                *pending.borrow_mut() = Some(ticker);
            })
        };

        let resize = dom::Resizes::new({
            let schedule = Rc::clone(&schedule);
            move |_| schedule(false)
        });
        if let Some(observer) = &resize {
            observer.observe(&measure);
        }

        let mutations = dom::AncestorWatch::new(&element, None, REVEAL_ANCESTOR_ATTRS, {
            let schedule = Rc::clone(&schedule);
            move || schedule(false)
        });

        let fonts_loadingdone = dom::document().and_then(|doc| {
            let fonts = js_sys::Reflect::get(&doc, &JsValue::from_str("fonts")).ok()?;
            let target = fonts.dyn_into::<web_sys::EventTarget>().ok()?;
            let schedule = Rc::clone(&schedule);
            Some(dom::listen(
                &target,
                "loadingdone",
                move |_: web_sys::Event| {
                    schedule(true);
                },
            ))
        });

        let schedule_fonts = Rc::clone(&schedule);
        let fonts_ready = dom::on_fonts_ready_guard(move || {
            schedule_fonts(true);
        });

        let window_resize = dom::window().map(|w| {
            let schedule = Rc::clone(&schedule);
            dom::listen(&w, "resize", move |_: web_sys::Event| {
                schedule(false);
            })
        });

        schedule(false);

        Some(LineObserverGuard {
            alive,
            pending,
            _resize: resize,
            _mutations: mutations,
            _window_resize: window_resize,
            _fonts_loadingdone: fonts_loadingdone,
            _fonts_ready: fonts_ready,
        })
    }

    fn settle_units(units: &[HtmlElement]) {
        for unit in units {
            if !unit.is_connected() {
                continue;
            }
            unit.style_to("--reveal-opacity", "1");
            unit.style_to("--reveal-y", "0em");
            unit.style_to("--reveal-blur", "0px");
            unit.style_to("--reveal-fold", "0deg");
            unit.style_to("--reveal-scale", "1");
        }
    }

    fn paint_unit(
        unit: &HtmlElement,
        variant: TextRevealVariant,
        sign: f64,
        scaled: bool,
        distance: f64,
        progress: f64,
    ) {
        let p = progress.clamp(0.0, 1.0);
        let e = bezier(ease::SETTLE, p);
        let opacity = e;
        let y = if variant != TextRevealVariant::Fade
            && (!scaled || variant == TextRevealVariant::Settle)
        {
            distance * sign * (1.0 - e)
        } else {
            0.0
        };
        let blur = if variant == TextRevealVariant::Soften {
            5.0 * (1.0 - e)
        } else {
            0.0
        };
        let fold = if variant == TextRevealVariant::Fold {
            -45.0 * sign * (1.0 - e)
        } else {
            0.0
        };
        let scale = match variant {
            TextRevealVariant::Bloom => {
                if p < 0.7 {
                    let t = bezier(ease::SETTLE, p / 0.7);
                    0.86 + (1.025 - 0.86) * t
                } else {
                    let t = bezier(ease::SETTLE, (p - 0.7) / 0.3);
                    1.025 + (1.0 - 1.025) * t
                }
            }
            TextRevealVariant::Scale => 0.96 + (1.0 - 0.96) * e,
            TextRevealVariant::Settle => 1.04 + (1.0 - 1.04) * e,
            _ => 1.0,
        };
        unit.style_to("--reveal-opacity", &format!("{opacity}"));
        unit.style_to("--reveal-y", &format!("{y}em"));
        unit.style_to("--reveal-blur", &format!("{blur}px"));
        unit.style_to("--reveal-fold", &format!("{fold}deg"));
        unit.style_to("--reveal-scale", &format!("{scale}"));
    }

    pub(super) struct RevealAnimGuard {
        units: Rc<Vec<HtmlElement>>,
        ticker: Rc<RefCell<Option<frame::Ticker>>>,
    }

    impl Drop for RevealAnimGuard {
        fn drop(&mut self) {
            let _ = self.ticker.borrow_mut().take();
            settle_units(&self.units);
        }
    }

    pub(super) fn play_reveal(
        host: &HtmlElement,
        variant: TextRevealVariant,
        direction: TextRevealDirection,
        duration: f64,
        stagger: f64,
    ) -> Option<RevealAnimGuard> {
        let nodes = host.query_selector_all("[data-reveal-unit]").ok()?;
        let mut units = Vec::with_capacity(nodes.length() as usize);
        for idx in 0..nodes.length() {
            if let Some(unit) = nodes
                .item(idx)
                .and_then(|node| node.dyn_into::<HtmlElement>().ok())
            {
                units.push(unit);
            }
        }
        if units.is_empty() {
            return None;
        }
        let (duration_ms, step_ms) = reveal_timing(duration, stagger, units.len());
        if duration_ms == 0.0 {
            return None;
        }
        let sign = if direction == TextRevealDirection::Up {
            1.0
        } else {
            -1.0
        };
        let scaled = matches!(
            variant,
            TextRevealVariant::Bloom | TextRevealVariant::Scale | TextRevealVariant::Settle
        );
        let distance = if variant == TextRevealVariant::Settle {
            0.12
        } else {
            0.28
        };
        let total_ms = step_ms * (units.len().saturating_sub(1) as f64) + duration_ms;

        // Paint frame 0 immediately so units start from their entrance state before the next tick.
        for unit in &units {
            paint_unit(unit, variant, sign, scaled, distance, 0.0);
        }

        let units_rc = Rc::new(units);
        let ticker: Rc<RefCell<Option<frame::Ticker>>> = Rc::new(RefCell::new(None));
        let units_tick = Rc::clone(&units_rc);
        let ticker_tick = Rc::clone(&ticker);
        let settled = RefCell::new(vec![false; units_tick.len()]);
        let new_ticker = frame::repeat(move |local_ms| {
            let mut done = settled.borrow_mut();
            for (idx, unit) in units_tick.iter().enumerate() {
                if done[idx] || !unit.is_connected() {
                    continue;
                }
                let delay = idx as f64 * step_ms;
                if local_ms < delay {
                    continue;
                }
                let p = (local_ms - delay) / duration_ms;
                paint_unit(unit, variant, sign, scaled, distance, p);
                if p >= 1.0 {
                    done[idx] = true;
                }
            }
            if local_ms >= total_ms {
                settle_units(&units_tick);
                let _ = ticker_tick.borrow_mut().take();
            }
        });
        *ticker.borrow_mut() = Some(new_ticker);
        Some(RevealAnimGuard {
            units: units_rc,
            ticker,
        })
    }
}

/// A bounded entrance reveal for headings and short copy. Text remains readable after playback,
/// interruption, and without motion or JavaScript.
#[component]
pub fn TextReveal(
    /// Text content to reveal.
    text: ReadSignal<String>,
    /// Semantic element tag for the root element.
    #[props(default)]
    as_tag: TextRevealAs,
    /// Change this value to deliberately replay the reveal.
    #[props(default)]
    replay_key: ReadSignal<u64>,
    /// Entrance motion variant.
    #[props(default)]
    variant: TextRevealVariant,
    /// Splitting granularity (`word`, `grapheme`, `text`, or `line`).
    #[props(default)]
    split: TextRevealSplit,
    /// Delay between units in milliseconds (clamped to `0..=120`, total delay capped at 600ms).
    #[props(default = 35.0)]
    stagger: f64,
    /// Vertical direction for directional variants.
    #[props(default)]
    direction: TextRevealDirection,
    /// Per-unit entrance duration in milliseconds (clamped to `0..=1500`).
    #[props(default = 480.0)]
    duration: f64,
    /// Optional mount handler chained after internal visibility and line-measurement registration.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Forwarded HTML attributes merged onto the root element.
    #[props(extends = GlobalAttributes, extends = span)]
    attributes: Vec<Attribute>,
) -> Element {
    let (visibility_mount, stage) = use_motion_visibility();
    let mut host_el = use_signal(|| None::<web_sys::HtmlElement>);
    let mut line_result = use_signal(|| None::<LineMeasurement>);
    let variant_sig = use_signal(|| variant);
    let split_sig = use_signal(|| split);
    let stagger_sig = use_signal(|| stagger);
    let direction_sig = use_signal(|| direction);
    let duration_sig = use_signal(|| duration);
    use_effect(use_reactive(
        (&variant, &split, &stagger, &direction, &duration),
        move |(variant, split, stagger, direction, duration)| {
            set_if_changed(variant_sig, variant);
            set_if_changed(split_sig, split);
            set_if_changed(stagger_sig, stagger);
            set_if_changed(direction_sig, direction);
            set_if_changed(duration_sig, duration);
        },
    ));

    let on_line_result = use_callback(move |next: LineMeasurement| {
        if line_result.peek().as_ref() != Some(&next) {
            line_result.set(Some(next));
        }
    });

    #[cfg(target_arch = "wasm32")]
    {
        let line_guard: Rc<RefCell<Option<wasm::LineObserverGuard>>> =
            use_hook(|| Rc::new(RefCell::new(None)));
        let line_guard_drop = Rc::clone(&line_guard);
        use_drop(move || {
            let _ = line_guard_drop.borrow_mut().take();
        });

        let line_guard_eff = Rc::clone(&line_guard);
        use_effect(move || {
            let _ = line_guard_eff.borrow_mut().take();
            let cur_split = split_sig();
            let el = host_el();
            let current_text = text();
            if !BROWSER || cur_split != TextRevealSplit::Line {
                return;
            }
            let Some(el) = el else { return };
            *line_guard_eff.borrow_mut() = wasm::observe_lines(el, current_text, on_line_result);
        });

        let anim_guard: Rc<RefCell<Option<wasm::RevealAnimGuard>>> =
            use_hook(|| Rc::new(RefCell::new(None)));
        let anim_guard_drop = Rc::clone(&anim_guard);
        use_drop(move || {
            let _ = anim_guard_drop.borrow_mut().take();
        });

        let played: Rc<RefCell<Option<PlayToken>>> = use_hook(|| Rc::new(RefCell::new(None)));
        let anim_guard_eff = Rc::clone(&anim_guard);
        use_effect(move || {
            let _ = anim_guard_eff.borrow_mut().take();
            let cur_stage = stage();
            let el = host_el();
            let cur_text = text();
            let cur_replay = replay_key();
            let cur_variant = variant_sig();
            let cur_split = split_sig();
            let cur_direction = direction_sig();
            let cur_duration = duration_sig();
            let cur_stagger = stagger_sig();
            if !BROWSER || !cur_stage.in_view {
                return;
            }
            let Some(el) = el else { return };
            if cur_split == TextRevealSplit::Line {
                let ready = line_result().as_ref().is_some_and(|r| r.text == cur_text);
                if !ready {
                    return;
                }
            }
            let token = PlayToken {
                text: cur_text,
                replay_key: cur_replay,
                variant: cur_variant,
                split: cur_split,
                direction: cur_direction,
            };
            if played.borrow().as_ref() == Some(&token) {
                return;
            }
            *played.borrow_mut() = Some(token);
            if !cur_stage.enabled {
                return;
            }
            *anim_guard_eff.borrow_mut() =
                wasm::play_reveal(&el, cur_variant, cur_direction, cur_duration, cur_stagger);
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (
            BROWSER,
            &mut host_el,
            &mut line_result,
            variant_sig,
            split_sig,
            stagger_sig,
            direction_sig,
            duration_sig,
            on_line_result,
            replay_key,
            stagger,
            direction,
            duration,
        );
    }

    let handle_mounted = use_callback(move |event: MountedEvent| {
        visibility_mount.call(event.clone());
        #[cfg(target_arch = "wasm32")]
        {
            let el = event
                .data()
                .downcast::<web_sys::Element>()
                .map(|e| e.clone().unchecked_into::<HtmlElement>());
            host_el.set(el);
        }
        if let Some(handler) = onmounted {
            handler.call(event);
        }
    });

    let current_text = text();
    let current_stage = stage();
    let quiet = !current_stage.enabled || !current_stage.in_view;
    let active_lines = line_result().filter(|r| r.text == current_text);
    let line_state = match split {
        TextRevealSplit::Line => Some(match active_lines.as_ref() {
            None => "measuring",
            Some(result) if result.lines.is_some() => "ready",
            Some(_) => "prose",
        }),
        _ => None,
    };

    let base = attributes!(span {
        class: "v-text-reveal",
        "data-slot": "text-reveal",
        "data-reveal-variant": variant.as_str(),
        "data-reveal-split": split.as_str(),
        "data-line-state": line_state,
        "data-motion-quiet": if quiet { "true" } else { "false" },
        onmounted: handle_mounted,
    });
    let merged = merge(vec![base, attributes]);

    let body = rsx! {
        span { class: "v-text-reveal__accessible", "{current_text}" }
        if split == TextRevealSplit::Line {
            span { "aria-hidden": "true", "data-reveal-measure": "", "{current_text}" }
        }
        span { "aria-hidden": "true", "data-reveal-visual": "",
            if split == TextRevealSplit::Line {
                if let Some(lines) = active_lines.as_ref().and_then(|r| r.lines.as_ref()) {
                    for line in lines.iter() {
                        span {
                            key: "{line.start}:{line.end}",
                            "data-reveal-unit": "",
                            "data-reveal-line": "",
                            if line.text.is_empty() { "\u{200b}" } else { "{line.text}" }
                        }
                    }
                } else {
                    "{current_text}"
                }
            } else if split == TextRevealSplit::Text {
                if !current_text.is_empty() {
                    span { "data-reveal-unit": "", "{current_text}" }
                }
            } else {
                for (index, token) in split_words(&current_text).into_iter().enumerate() {
                    match token {
                        WordToken::Space(ws) => rsx! { "{ws}" },
                        WordToken::Word(word) => match split {
                            TextRevealSplit::Word => rsx! {
                                span {
                                    key: "{index}",
                                    "data-reveal-word": "",
                                    "data-reveal-unit": "",
                                    "{word}"
                                }
                            },
                            _ => rsx! {
                                span { key: "{index}", "data-reveal-word": "",
                                    for (i, segment) in graphemes(word).into_iter().enumerate() {
                                        span { key: "{i}", "data-reveal-unit": "", "{segment}" }
                                    }
                                }
                            },
                        },
                    }
                }
            }
        }
    };

    match as_tag {
        TextRevealAs::Span => rsx! { span { ..merged, {body} } },
        TextRevealAs::P => rsx! { p { ..merged, {body} } },
        TextRevealAs::H1 => rsx! { h1 { ..merged, {body} } },
        TextRevealAs::H2 => rsx! { h2 { ..merged, {body} } },
        TextRevealAs::H3 => rsx! { h3 { ..merged, {body} } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream `tests/text-sequences.test.ts`: measured lines preserve original Unicode and
    /// explicit empty lines.
    #[test]
    fn measured_lines_preserve_unicode_and_explicit_empty_lines() {
        let text = "A 👩\u{200D}👩\u{200D}👧\u{200D}👦\n\nनमस्ते";
        let mut offset = 0usize;
        let units: Vec<MeasuredGrapheme> = graphemes(text)
            .into_iter()
            .map(|seg| {
                let start = offset;
                let end = start + seg.len();
                offset = end;
                let top = if start < 2 { 0.0 } else { 24.0 };
                MeasuredGrapheme { start, end, top }
            })
            .collect();
        let got: Vec<String> = group_text_lines(text, &units, 2.0)
            .into_iter()
            .map(|l| l.text)
            .collect();
        assert_eq!(
            got,
            vec!["A ", "👩\u{200D}👩\u{200D}👧\u{200D}👦", "", "नमस्ते"]
        );
    }

    /// Upstream `tests/text-sequences.test.ts`: fractional baseline variations stay together,
    /// real row changes split.
    #[test]
    fn fractional_baselines_stay_together_and_real_rows_split() {
        let units: Vec<MeasuredGrapheme> = [0.0, 0.2, 0.1, 32.0]
            .into_iter()
            .enumerate()
            .map(|(start, top)| MeasuredGrapheme {
                start,
                end: start + 1,
                top,
            })
            .collect();
        let got: Vec<String> = group_text_lines("abcd", &units, 2.0)
            .into_iter()
            .map(|l| l.text)
            .collect();
        assert_eq!(got, vec!["abc", "d"]);
        assert!(group_text_lines("", &[], 2.0).is_empty());
    }

    #[test]
    fn splits_words_and_preserves_whitespace_runs() {
        assert_eq!(
            split_words("Hello  world\tnow"),
            vec![
                WordToken::Word("Hello"),
                WordToken::Space("  "),
                WordToken::Word("world"),
                WordToken::Space("\t"),
                WordToken::Word("now"),
            ]
        );
        assert!(split_words("").is_empty());
    }

    #[test]
    fn reveal_timing_clamps_and_compresses_long_sequences() {
        let (ms, step) = reveal_timing(480.0, 35.0, 4);
        assert_eq!(ms, 480.0);
        assert!((step - 35.0).abs() < 1e-9);

        let (ms_long, step_long) = reveal_timing(9000.0, 120.0, 1001);
        assert_eq!(ms_long, 1500.0);
        assert!((step_long - 0.6).abs() < 1e-9);

        let (ms_nan, step_nan) = reveal_timing(f64::NAN, f64::INFINITY, 3);
        assert_eq!(ms_nan, 480.0);
        assert!((step_nan - 35.0).abs() < 1e-9);
    }
}
