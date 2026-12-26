//! Pipe-separated phrase streamer ported from `upstream/registry/cojeev/ui/word-stream.tsx`.
//!
//! `replay_key` accepts `u64` (matching [`crate::ui::reference_text::use_reference_clock`])
//! rather than upstream's `string | number` union. `word_gap`, `hold`, and `drift` are `f64`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::attributes::merge;
use crate::ui::reference_text::{
    ReferenceTextSize, bounded, use_reference_clock, use_reference_text,
};

#[derive(Clone, Debug, PartialEq)]
struct StreamPhrase {
    words: Vec<String>,
    start: f64,
    end: f64,
}

fn parse_phrases(text: &str) -> Vec<&str> {
    text.split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect()
}

fn build_schedule(phrases: &[&str], gap: f64, rest: f64) -> Vec<StreamPhrase> {
    let mut items: Vec<StreamPhrase> = Vec::with_capacity(phrases.len());
    for phrase in phrases {
        let words: Vec<String> = phrase.split_whitespace().map(str::to_string).collect();
        let start = items.last().map_or(0.0, |last| last.end);
        let end = start + 400.0 + (words.len() as f64) * gap + rest;
        items.push(StreamPhrase { words, start, end });
    }
    items
}

fn replay_signature(replay_key: u64, text: &str, gap: f64, rest: f64) -> u64 {
    let mut hasher = DefaultHasher::new();
    replay_key.hash(&mut hasher);
    text.hash(&mut hasher);
    gap.to_bits().hash(&mut hasher);
    rest.to_bits().hash(&mut hasher);
    hasher.finish()
}

/// Pipe-separated phrases build word by word, drift left and run out; the final phrase stays.
#[component]
pub fn WordStream(
    /// Pipe-separated (`|`) phrases to stream sequentially.
    #[props(into)]
    text: String,
    /// Delay between consecutive words in milliseconds, bounded to `100.0..=1000.0`.
    #[props(default = 250.0)]
    word_gap: f64,
    /// Hold duration after each phrase finishes in milliseconds, bounded to `300.0..=4000.0`.
    #[props(default = 900.0)]
    hold: f64,
    /// Horizontal drift speed in pixels per second, bounded to `0.0..=40.0`.
    #[props(default = 12.0)]
    drift: f64,
    /// Pauses the animation and keeps the static readable text visible.
    #[props(default)]
    paused: bool,
    /// Changing this value resets the clock and replays the stream from the beginning.
    #[props(default)]
    replay_key: u64,
    /// Display scale (`sm`, `default`, or `lg`).
    #[props(default)]
    size: ReferenceTextSize,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let handle = use_reference_text(paused);
    let gap = bounded(word_gap, 100.0, 1000.0, 250.0);
    let rest = bounded(hold, 300.0, 4000.0, 900.0);
    let drift_px = bounded(drift, 0.0, 40.0, 12.0);

    let phrases = parse_phrases(&text);
    let joined = phrases.join(". ");
    let schedule = build_schedule(&phrases, gap, rest);
    let final_end = schedule.last().map(|p| p.end);

    let signature = replay_signature(replay_key, &text, gap, rest);
    let mut key_sig = use_signal(|| signature);
    if *key_sig.peek() != signature {
        key_sig.set(signature);
    }

    let mut elapsed = use_signal(|| None::<f64>);
    let on_tick = use_callback(move |time: f64| {
        elapsed.set(Some(time));
    });

    use_reference_clock(
        handle.running.into(),
        key_sig.into(),
        move |time, _delta| {
            on_tick.call(time);
            final_end.is_some_and(|end| time < end)
        },
    );

    let running = (handle.running)();
    let current_time = elapsed();
    let ready = current_time.is_some();
    let state = current_time.map(|time| {
        if final_end.is_none_or(|end| time >= end) {
            "complete"
        } else {
            "streaming"
        }
    });

    let base = attributes!(div {
        class: "v-word-stream",
        "data-slot": "word-stream",
        "data-size": size.as_str(),
        "data-running": if running { "true" } else { "false" },
        "data-ready": ready.then_some("true"),
        "data-state": state,
        onmounted: handle.onmounted,
    });
    let merged = merge(vec![base, attributes]);

    let phrase_count = schedule.len();

    rsx! {
        div { ..merged,
            span { class: "v-word-stream__words", "{joined}" }
            div { "aria-hidden": "true", class: "v-word-stream__visual",
                for (i, phrase) in schedule.into_iter().enumerate() {
                    {
                        let last = i + 1 == phrase_count;
                        let (phrase_style, active_life) = match current_time {
                            Some(time) => {
                                let active = time >= phrase.start && (last || time < phrase.end);
                                if active {
                                    let life = (time - phrase.start).min(phrase.end - phrase.start);
                                    let enter = 1.0 - bounded(life / 400.0, 0.0, 1.0, 1.0);
                                    let exit = if last {
                                        0.0
                                    } else {
                                        bounded((time - phrase.end + 240.0) / 240.0, 0.0, 1.0, 0.0)
                                    };
                                    let x = enter * 24.0
                                        - (drift_px * life / 1000.0).min(24.0)
                                        - exit * 80.0;
                                    (
                                        Some(format!("visibility:visible;transform:translateX({x}px)")),
                                        Some(life),
                                    )
                                } else {
                                    (Some("visibility:hidden".to_string()), None)
                                }
                            }
                            None => (None, None),
                        };
                        rsx! {
                            span {
                                key: "{i}",
                                "data-stream-phrase": "",
                                style: phrase_style,
                                for (j, word) in phrase.words.into_iter().enumerate() {
                                    {
                                        let word_style = active_life.map(|life| {
                                            let p = bounded(
                                                (life - 150.0 - (j as f64) * gap) / 200.0,
                                                0.0,
                                                1.0,
                                                1.0,
                                            );
                                            format!("opacity:{p};filter:blur({}px)", (1.0 - p) * 2.0)
                                        });
                                        rsx! {
                                            span {
                                                key: "{j}",
                                                "data-stream-word": "",
                                                style: word_style,
                                                "{word}"
                                            }
                                            " "
                                        }
                                    }
                                }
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

    #[test]
    fn parse_phrases_trims_and_skips_empty() {
        assert_eq!(
            parse_phrases("  One two | | Three  "),
            vec!["One two", "Three"]
        );
    }

    #[test]
    fn build_schedule_chains_start_and_end_times() {
        let phrases = parse_phrases("Alpha beta | Gamma");
        let schedule = build_schedule(&phrases, 250.0, 900.0);
        assert_eq!(schedule.len(), 2);
        assert_eq!(schedule[0].words, vec!["Alpha", "beta"]);
        assert_eq!(schedule[0].start, 0.0);
        assert_eq!(schedule[0].end, 400.0 + 2.0 * 250.0 + 900.0);
        assert_eq!(schedule[1].start, schedule[0].end);
        assert_eq!(schedule[1].end, schedule[1].start + 400.0 + 250.0 + 900.0);
    }

    #[test]
    fn replay_signature_changes_with_any_input() {
        let base = replay_signature(0, "One | Two", 250.0, 900.0);
        assert_ne!(base, replay_signature(1, "One | Two", 250.0, 900.0));
        assert_ne!(base, replay_signature(0, "One | Three", 250.0, 900.0));
        assert_ne!(base, replay_signature(0, "One | Two", 300.0, 900.0));
        assert_ne!(base, replay_signature(0, "One | Two", 250.0, 600.0));
    }
}
