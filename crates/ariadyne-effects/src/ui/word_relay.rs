//! A quiet exchange of phrases inside one shared, wrapping footprint.
//!
//! `words`, `index`, `paused`, `split`, `stagger_from`, `direction`, and `tone` accept reactive
//! `ReadSignal` values so updates do not require remounting the host. Outside a browser, the
//! component renders the still, accessible resting state with `data-running="false"` and
//! `data-motion-quiet="true"`.
//!
//! Upstream's `loop` prop is named `loop_phrases` because `loop` is a Rust keyword. Upstream's
//! imperative `controlsRef` is omitted; control the active phrase through `index` and
//! `on_index_change`.

#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use crate::attributes::attributes;
#[cfg(target_arch = "wasm32")]
use crate::motion::{
    BROWSER,
    animation::Transition,
    browser::{
        dom::StyleExt,
        lane::LiveLane,
        timer::{self, Timer},
    },
    choreography::ease,
};
use crate::{attributes::merge, motion::use_motion_visibility, ui::reference_text::graphemes};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Logical arrival order for staggered phrase units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RelayOrder {
    /// First unit arrives first.
    #[default]
    First,
    /// Last unit arrives first.
    Last,
    /// Center unit(s) arrive first, radiating outward symmetrically.
    Center,
    /// Outer edge units arrive first, converging inward symmetrically.
    Edges,
}

impl RelayOrder {
    /// String value used in styling and debugging.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Last => "last",
            Self::Center => "center",
            Self::Edges => "edges",
        }
    }
}

/// How each candidate phrase is split into animated units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WordRelaySplit {
    /// Animate the whole phrase as one unit.
    #[default]
    Phrase,
    /// Animate each whitespace-delimited word.
    Word,
    /// Animate each extended grapheme cluster inside every word.
    Grapheme,
}

impl WordRelaySplit {
    /// Value emitted on `data-relay-split`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Phrase => "phrase",
            Self::Word => "word",
            Self::Grapheme => "grapheme",
        }
    }
}

/// Vertical travel direction for entering and exiting units.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WordRelayDirection {
    /// Phrases enter from below and exit upward.
    #[default]
    Up,
    /// Phrases enter from above and exit downward.
    Down,
}

impl WordRelayDirection {
    /// Sign multiplier matching upstream (`1.0` for up, `-1.0` for down).
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn sign(self) -> f64 {
        match self {
            Self::Up => 1.0,
            Self::Down => -1.0,
        }
    }
}

/// Surface highlight tone for the phrase footprint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WordRelayTone {
    /// Inherit background and text color from surrounding content.
    Inherit,
    /// Organic pink accent highlight.
    #[default]
    Pink,
    /// Organic olive accent highlight.
    Olive,
    /// Organic blue accent highlight.
    Blue,
    /// Organic yellow accent highlight.
    Yellow,
}

impl WordRelayTone {
    /// Value emitted on `data-tone`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Inherit => "inherit",
            Self::Pink => "pink",
            Self::Olive => "olive",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
        }
    }
}

/// Computed transition timing for a relay sequence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelayTiming {
    /// Unit transition duration in seconds.
    pub duration: f64,
    /// Stagger delay between adjacent ranks in seconds.
    pub step: f64,
    /// Total transition window (duration plus full stagger span) in milliseconds.
    pub window: f64,
}

/// Clamps and floors `value` into `0..count`, returning `0` for empty or non-finite inputs.
pub fn relay_index(value: f64, count: usize) -> usize {
    if count == 0 {
        return 0;
    }
    let floored = if value.is_finite() {
        value.floor()
    } else {
        0.0
    };
    floored.clamp(0.0, (count - 1) as f64) as usize
}

/// Rank in logical reading order; `Center` and `Edges` are symmetric, including odd counts.
pub fn relay_rank(index: usize, count: usize, order: RelayOrder) -> f64 {
    let middle = count.saturating_sub(1) as f64 / 2.0;
    let idx = index as f64;
    match order {
        RelayOrder::First => idx,
        RelayOrder::Last => (count as f64) - idx - 1.0,
        RelayOrder::Center => (idx - middle).abs(),
        RelayOrder::Edges => middle - (idx - middle).abs(),
    }
}

/// Clamps duration (0–1600ms) and stagger (0–120ms), compressing stagger to a max 500ms window.
pub fn relay_timing(duration: f64, stagger: f64, count: usize) -> RelayTiming {
    let milliseconds = if duration.is_finite() {
        duration.clamp(0.0, 1600.0)
    } else {
        650.0
    };
    let requested = if stagger.is_finite() {
        stagger.clamp(0.0, 120.0)
    } else {
        24.0
    };
    let span = count.saturating_sub(1) as f64;
    let step = requested.min(500.0 / span.max(1.0));
    RelayTiming {
        duration: milliseconds / 1000.0,
        step: step / 1000.0,
        window: milliseconds + step * span,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Token<'a> {
    Space(&'a str),
    Word(&'a str),
}

/// Splits text on runs of whitespace, keeping whitespace segments as plain text nodes.
fn split_whitespace_tokens(text: &str) -> Vec<Token<'_>> {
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
                    Token::Space(slice)
                } else {
                    Token::Word(slice)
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
            Token::Space(slice)
        } else {
            Token::Word(slice)
        });
    }
    tokens
}

fn count_units(word: &str, split: WordRelaySplit) -> usize {
    match split {
        WordRelaySplit::Phrase => 1,
        WordRelaySplit::Word => word.split_whitespace().count(),
        WordRelaySplit::Grapheme => graphemes(word)
            .into_iter()
            .filter(|segment| !segment.chars().all(char::is_whitespace))
            .count(),
    }
}

fn longest_unit_count(words: &[String], split: WordRelaySplit) -> usize {
    words
        .iter()
        .map(|word| count_units(word, split))
        .max()
        .unwrap_or(1)
        .max(1)
}

#[cfg(any(target_arch = "wasm32", test))]
fn timer_delay_ms(window_ms: f64, interval_ms: f64) -> f64 {
    let clamped_interval = if interval_ms.is_finite() {
        interval_ms.clamp(1200.0, 60_000.0)
    } else {
        3000.0
    };
    (window_ms + 500.0).max(clamped_interval)
}

#[cfg(target_arch = "wasm32")]
struct UnitLane {
    phrase: usize,
    unit: usize,
    count: usize,
    opacity: LiveLane,
    y: LiveLane,
}

#[cfg(target_arch = "wasm32")]
fn build_lanes(host: &HtmlElement) -> Vec<UnitLane> {
    let Ok(phrases) = host.query_selector_all("[data-relay-phrase]") else {
        return Vec::new();
    };
    let mut built = Vec::new();
    for position in 0..phrases.length() {
        let Some(phrase) = phrases
            .item(position)
            .and_then(|node| node.dyn_into::<HtmlElement>().ok())
        else {
            continue;
        };
        let selected = phrase.get_attribute("data-selected").as_deref() == Some("true");
        let Ok(units) = phrase.query_selector_all("[data-relay-unit]") else {
            continue;
        };
        let count = units.length() as usize;
        for unit in 0..units.length() {
            let Some(el) = units
                .item(unit)
                .and_then(|node| node.dyn_into::<HtmlElement>().ok())
            else {
                continue;
            };
            let el_opacity = el.clone();
            let opacity = LiveLane::new(if selected { 1.0 } else { 0.0 }, move |value| {
                let visibility = value.clamp(0.0, 1.0);
                el_opacity.style_to("--relay-opacity", &format!("{visibility}"));
                el_opacity.style_to("--relay-blur", &format!("{}px", (1.0 - visibility) * 3.0));
            });
            let el_y = el;
            let y = LiveLane::new(if selected { 0.0 } else { 0.28 }, move |value| {
                el_y.style_to("--relay-y", &format!("{value}em"));
            });
            built.push(UnitLane {
                phrase: position as usize,
                unit: unit as usize,
                count,
                opacity,
                y,
            });
        }
    }
    built
}

/// A quiet exchange of phrases where all candidates share one wrapping layout footprint.
#[component]
pub fn WordRelay(
    /// Candidate phrases to display; the longest wrapping footprint is reserved.
    words: ReadSignal<Vec<String>>,
    /// Controlled phrase index. Omit for internal state and optional automatic advancement.
    #[props(default)]
    index: ReadSignal<Option<usize>>,
    /// Starting index when uncontrolled.
    #[props(default)]
    default_index: usize,
    /// Opt in to automatic phrase advancement (pair with a nearby pause control).
    #[props(default)]
    auto: bool,
    /// When `false`, automatic playback stops at the last phrase.
    #[props(default = true)]
    loop_phrases: bool,
    /// Pauses automatic playback and settles units into the still resting state.
    #[props(default)]
    paused: ReadSignal<bool>,
    /// Delay between automatic advances in milliseconds (clamped to 1200–60000ms).
    #[props(default = 3000.0)]
    interval: f64,
    /// Per-unit transition duration in milliseconds (clamped to 0–1600ms).
    #[props(default = 650.0)]
    duration: f64,
    /// Granularity used to split each phrase into animated units.
    #[props(default)]
    split: ReadSignal<WordRelaySplit>,
    /// Milliseconds between staggered units, compressed to a maximum 500ms window.
    #[props(default = 24.0)]
    stagger: f64,
    /// Logical arrival order for staggered units.
    #[props(default)]
    stagger_from: ReadSignal<RelayOrder>,
    /// Vertical travel direction for entering and exiting units.
    #[props(default)]
    direction: ReadSignal<WordRelayDirection>,
    /// Accent highlight tone for the shared phrase footprint.
    #[props(default)]
    tone: ReadSignal<WordRelayTone>,
    /// Called when automatic playback requests the next phrase index.
    #[props(default)]
    on_index_change: Option<EventHandler<usize>>,
    /// Optional mount handler chained after internal visibility tracking.
    #[props(default)]
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Optional pointer enter handler chained after hover pause tracking.
    #[props(default)]
    onpointerenter: Option<EventHandler<PointerEvent>>,
    /// Optional pointer leave handler chained after hover pause tracking.
    #[props(default)]
    onpointerleave: Option<EventHandler<PointerEvent>>,
    /// Optional focus-in handler chained after focus pause tracking.
    #[props(default)]
    onfocusin: Option<EventHandler<FocusEvent>>,
    /// Optional focus-out handler chained after focus pause tracking.
    #[props(default)]
    onfocusout: Option<EventHandler<FocusEvent>>,
    /// Forwarded HTML attributes merged onto the root `span`.
    #[props(extends = GlobalAttributes, extends = span)]
    attributes: Vec<Attribute>,
) -> Element {
    let (vis_mount, stage) = use_motion_visibility();
    let mut internal = use_signal(|| default_index);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut host_el = use_signal(|| None::<HtmlElement>);

    let content_key = use_memo(move || {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        words.read().hash(&mut h);
        h.finish()
    });

    let words_val = words.read();
    let word_count = words_val.len();
    let split_val = split();
    let paused_val = paused();
    let stage_val = stage();
    let current = relay_index(
        match index() {
            Some(i) => i,
            None => internal(),
        } as f64,
        word_count,
    );
    let motion_quiet = !stage_val.enabled || !stage_val.in_view || paused_val;
    let auto_sig = use_signal(|| auto);
    let loop_sig = use_signal(|| loop_phrases);
    let interval_sig = use_signal(|| interval);
    let duration_sig = use_signal(|| duration);
    let stagger_sig = use_signal(|| stagger);
    use_effect(use_reactive(
        (&auto, &loop_phrases, &interval, &duration, &stagger),
        move |(auto, loop_phrases, interval, duration, stagger)| {
            ariadyne_foundation::hooks::set_if_changed(auto_sig, auto);
            ariadyne_foundation::hooks::set_if_changed(loop_sig, loop_phrases);
            ariadyne_foundation::hooks::set_if_changed(interval_sig, interval);
            ariadyne_foundation::hooks::set_if_changed(duration_sig, duration);
            ariadyne_foundation::hooks::set_if_changed(stagger_sig, stagger);
        },
    ));
    let running = auto
        && !paused_val
        && !hovered()
        && !focused()
        && stage_val.enabled
        && stage_val.in_view
        && word_count > 1
        && (loop_phrases || current < word_count - 1);

    #[cfg(target_arch = "wasm32")]
    {
        let timer_guard: Rc<RefCell<Option<Timer>>> = use_hook(|| Rc::new(RefCell::new(None)));
        let timer_drop = Rc::clone(&timer_guard);
        use_drop(move || {
            let _ = timer_drop.borrow_mut().take();
        });

        let advance = use_callback(move |()| {
            let count = words.peek().len();
            if count <= 1 {
                return;
            }
            let cur = relay_index(
                index.peek().unwrap_or_else(|| *internal.peek()) as f64,
                count,
            );
            let next = (cur + 1) % count;
            if index.peek().is_none() {
                internal.set(next);
            }
            if let Some(handler) = on_index_change {
                handler.call(next);
            }
        });

        let timer_eff = Rc::clone(&timer_guard);
        use_effect(move || {
            let _ = timer_eff.borrow_mut().take();
            let _key = content_key();
            let words_now = words();
            let count = words_now.len();
            let cur = relay_index(
                match index() {
                    Some(i) => i,
                    None => internal(),
                } as f64,
                count,
            );
            let is_paused = paused();
            let st = stage();
            let is_auto = auto_sig();
            let is_loop = loop_sig();
            let interval_val = interval_sig();
            let duration_val = duration_sig();
            let stagger_val = stagger_sig();
            let is_running = is_auto
                && !is_paused
                && !hovered()
                && !focused()
                && st.enabled
                && st.in_view
                && count > 1
                && (is_loop || cur < count - 1);
            if !BROWSER || !is_running {
                return;
            }
            let longest = longest_unit_count(&words_now, split());
            let timing = relay_timing(duration_val, stagger_val, longest);
            let ms = timer_delay_ms(timing.window, interval_val);
            *timer_eff.borrow_mut() = Some(timer::after(ms, move || advance.call(())));
        });

        let lanes: Rc<RefCell<Vec<UnitLane>>> = use_hook(|| Rc::new(RefCell::new(Vec::new())));
        let lanes_drop = Rc::clone(&lanes);
        use_drop(move || {
            lanes_drop.borrow_mut().clear();
        });

        let lanes_build = Rc::clone(&lanes);
        use_effect(move || {
            let _key = content_key();
            let _split = split();
            let el = host_el();
            if !BROWSER {
                lanes_build.borrow_mut().clear();
                return;
            }
            let Some(el) = el else {
                lanes_build.borrow_mut().clear();
                return;
            };
            *lanes_build.borrow_mut() = build_lanes(&el);
        });

        let lanes_anim = Rc::clone(&lanes);
        use_effect(move || {
            let _key = content_key();
            let count = words.read().len();
            let dur = duration_sig();
            let stag = stagger_sig();
            let cur = relay_index(
                match index() {
                    Some(i) => i,
                    None => internal(),
                } as f64,
                count,
            );
            let st = stage();
            let is_paused = paused();
            let _split = split();
            let order = stagger_from();
            let sign = direction().sign();
            let _el = host_el();
            if !BROWSER {
                return;
            }
            for lane in lanes_anim.borrow().iter() {
                let selected = lane.phrase == cur;
                let target = if selected { 1.0 } else { 0.0 };
                let unit_timing = relay_timing(dur, stag, lane.count);
                if !st.enabled
                    || !st.in_view
                    || is_paused
                    || unit_timing.duration == 0.0
                    || lane.opacity.get() == target
                {
                    lane.opacity.jump(target);
                    lane.y.jump(if selected { 0.0 } else { 0.28 * sign });
                } else {
                    if selected && lane.opacity.get() == 0.0 {
                        lane.y.jump(0.28 * sign);
                    }
                    let delay = relay_rank(lane.unit, lane.count, order) * unit_timing.step;
                    let transition =
                        Transition::tween(unit_timing.duration, ease::SETTLE).after(delay);
                    lane.opacity.to(target, transition, || {});
                    lane.y
                        .to(if selected { 0.0 } else { -0.28 * sign }, transition, || {});
                }
            }
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (
            content_key,
            duration,
            stagger,
            interval,
            stagger_from,
            direction,
            on_index_change,
            &mut internal,
            &mut host_el,
        );
        let _ = longest_unit_count(&words_val, split_val);
    }

    let handle_mounted = use_callback(move |event: MountedEvent| {
        vis_mount.call(event.clone());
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

    let handle_pointer_enter = use_callback(move |event: PointerEvent| {
        hovered.set(true);
        if let Some(handler) = onpointerenter {
            handler.call(event);
        }
    });

    let handle_pointer_leave = use_callback(move |event: PointerEvent| {
        hovered.set(false);
        if let Some(handler) = onpointerleave {
            handler.call(event);
        }
    });

    let handle_focus_in = use_callback(move |event: FocusEvent| {
        focused.set(true);
        if let Some(handler) = onfocusin {
            handler.call(event);
        }
    });

    let handle_focus_out = use_callback(move |event: FocusEvent| {
        #[cfg(target_arch = "wasm32")]
        {
            let still_inside = host_el.peek().as_ref().is_some_and(|host| {
                event
                    .data()
                    .downcast::<web_sys::FocusEvent>()
                    .and_then(|fe| fe.related_target())
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                    .is_some_and(|node| host.contains(Some(&node)))
            });
            if !still_inside {
                focused.set(false);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            focused.set(false);
        }
        if let Some(handler) = onfocusout {
            handler.call(event);
        }
    });

    let accessible = words_val.get(current).map(String::as_str).unwrap_or("");
    let base = attributes!(span {
        class: "v-word-relay",
        "data-slot": "word-relay",
        "data-tone": tone().as_str(),
        "data-relay-split": split_val.as_str(),
        "data-motion-quiet": if motion_quiet { "true" } else { "false" },
        "data-running": if running { "true" } else { "false" },
        onmounted: handle_mounted,
        onpointerenter: handle_pointer_enter,
        onpointerleave: handle_pointer_leave,
        onfocusin: handle_focus_in,
        onfocusout: handle_focus_out,
    });

    rsx! {
        span { ..merge(vec![base, attributes]),
            span { class: "v-word-relay__accessible", "{accessible}" }
            for (position, word) in words_val.iter().enumerate() {
                span {
                    key: "{position}:{word}",
                    "aria-hidden": "true",
                    "data-relay-phrase": "",
                    "data-selected": if position == current { "true" } else { "false" },
                    if split_val == WordRelaySplit::Phrase {
                        span { "data-relay-unit": "", "{word}" }
                    } else {
                        for (part_index, token) in split_whitespace_tokens(word).into_iter().enumerate() {
                            match token {
                                Token::Space(ws) => rsx! { "{ws}" },
                                Token::Word(part) => rsx! {
                                    span {
                                        key: "{part_index}",
                                        "data-relay-word": "",
                                        "data-relay-unit": (split_val == WordRelaySplit::Word).then_some(""),
                                        if split_val == WordRelaySplit::Word {
                                            "{part}"
                                        } else {
                                            for (letter_index, segment) in graphemes(part).into_iter().enumerate() {
                                                span { key: "{letter_index}", "data-relay-unit": "", "{segment}" }
                                            }
                                        }
                                    }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upstream `tests/text-sequences.test.ts`:
    /// "relay navigation remains bounded for empty and invalid inputs"
    #[test]
    fn relay_navigation_remains_bounded_for_empty_and_invalid_inputs() {
        assert_eq!(relay_index(20.0, 3), 2);
        assert_eq!(relay_index(-10.0, 3), 0);
        assert_eq!(relay_index(f64::NAN, 3), 0);
        assert_eq!(relay_index(f64::INFINITY, 0), 0);
    }

    /// Upstream `tests/text-sequences.test.ts`:
    /// "center and edge stagger ranks are symmetric for odd and even counts"
    #[test]
    fn center_and_edge_stagger_ranks_are_symmetric_for_odd_and_even_counts() {
        let center: Vec<f64> = (0..5)
            .map(|i| relay_rank(i, 5, RelayOrder::Center))
            .collect();
        assert_eq!(center, vec![2.0, 1.0, 0.0, 1.0, 2.0]);

        let edges: Vec<f64> = (0..4)
            .map(|i| relay_rank(i, 4, RelayOrder::Edges))
            .collect();
        assert_eq!(edges, vec![0.0, 1.0, 1.0, 0.0]);

        let last: Vec<f64> = (0..3).map(|i| relay_rank(i, 3, RelayOrder::Last)).collect();
        assert_eq!(last, vec![2.0, 1.0, 0.0]);
    }

    /// Upstream `tests/text-sequences.test.ts`:
    /// "long sequences compress their whole stagger window evenly"
    #[test]
    fn long_sequences_compress_their_whole_stagger_window_evenly() {
        let long = relay_timing(650.0, 120.0, 1001);
        assert_eq!(long.window, 1150.0);
        assert_eq!(long.step, 0.0005);
        assert_eq!(relay_timing(-8.0, -5.0, 1).duration, 0.0);
    }

    #[test]
    fn timer_delay_respects_transition_window_and_interval_bounds() {
        assert_eq!(timer_delay_ms(650.0, 3000.0), 3000.0);
        assert_eq!(timer_delay_ms(1200.0, 1200.0), 1700.0);
        assert_eq!(timer_delay_ms(0.0, 100.0), 1200.0);
        assert_eq!(timer_delay_ms(0.0, 999_999.0), 60_000.0);
        assert_eq!(timer_delay_ms(0.0, f64::NAN), 3000.0);
    }

    #[test]
    fn splits_whitespace_tokens_and_counts_grapheme_units() {
        assert_eq!(
            split_whitespace_tokens("quiet  note"),
            vec![
                Token::Word("quiet"),
                Token::Space("  "),
                Token::Word("note")
            ]
        );
        let words = vec![
            "hi 👩\u{200D}👩\u{200D}👧\u{200D}👦".to_string(),
            "one two three".to_string(),
        ];
        assert_eq!(longest_unit_count(&words, WordRelaySplit::Phrase), 1);
        assert_eq!(longest_unit_count(&words, WordRelaySplit::Word), 3);
        assert_eq!(longest_unit_count(&words, WordRelaySplit::Grapheme), 11);
        assert_eq!(WordRelayDirection::Up.sign(), 1.0);
        assert_eq!(WordRelayDirection::Down.sign(), -1.0);
    }
}
