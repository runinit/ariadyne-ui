//! Semantic article headings with a decorative, one-shot decode.
//! As in CaretSwap, replay_key is a numeric counter. The mounted event forwards the root ref.

use super::reference_text::{ReferenceTextSize, bounded, graphemes};
use crate::{
    attributes::merge,
    motion::{browser::frame, use_motion_visibility},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::cell::Cell;
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, Node};

/// A stable list entry with an optional link and supporting line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleHeadingItem {
    /// Unique key preserved across list updates.
    pub id: String,
    /// Full accessible heading.
    pub title: String,
    /// Supporting text such as reading time.
    pub meta: Option<String>,
    /// Destination for linked titles.
    pub href: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
struct Noise {
    length: f64,
    preserve: f64,
    tail: f64,
}

fn heading_timing(duration: f64, stagger: f64, count: usize) -> (f64, f64) {
    let gaps = count.saturating_sub(1).max(1) as f64;
    (
        bounded(duration, 100., 3000., 700.),
        bounded(stagger, 0., 600., 140.).min(1200. / gaps),
    )
}

// Work in grapheme indices so noise never splits a cluster.
fn decode_heading<'a>(
    chars: &[&'a str],
    progress: f64,
    frame: usize,
    noise: Noise,
) -> Vec<&'a str> {
    const POOL: &str = "#%&@/+<>*=~ABCDEFGHKMNPRSTUVWXYZ0123456789";
    let p = bounded(progress, 0., 1., 1.);
    let boundary = ((1. - (1. - p).powi(2)) * chars.len() as f64).floor() as usize;
    let length = bounded(noise.length, 0., 30., 10.).round() as usize;
    let preserve = bounded(noise.preserve, 0., 1., 0.25);
    let tail = 1. - bounded(noise.tail, 0., 1., 0.12);
    chars
        .iter()
        .enumerate()
        .map(|(i, &glyph)| {
            let sample = (((i + 1) * 73 + frame * 37 + i * i * 11) % 997) as f64 / 997.;
            let chance = if i < boundary + length {
                preserve
            } else {
                tail
            };
            if i < boundary || glyph.contains(char::is_whitespace) || sample < chance {
                glyph
            } else {
                let j = (i * 17 + frame * 7) % POOL.len();
                &POOL[j..j + 1]
            }
        })
        .collect()
}

#[derive(Clone, PartialEq)]
struct Decode {
    titles: Vec<String>,
    replay: u64,
    duration: f64,
    delay: f64,
    noise: Noise,
}

fn state(root: &DomElement, value: &str) {
    let _ = root.set_attribute("data-state", value);
    let _ = root.set_attribute(
        "data-running",
        if value == "decoding" { "true" } else { "false" },
    );
}

fn glyph_nodes(root: &DomElement, titles: &[String]) -> Vec<Vec<Node>> {
    let Ok(rows) = root.query_selector_all("[data-heading-visual]") else {
        return vec![];
    };
    titles
        .iter()
        .take(80)
        .enumerate()
        .map(|(i, title)| {
            let Some(row) = rows
                .item(i as u32)
                .and_then(|row| row.dyn_into::<DomElement>().ok())
            else {
                return vec![];
            };
            let Ok(nodes) = row.query_selector_all("[data-decode-value]") else {
                return vec![];
            };
            if nodes.length() > 1000 {
                return vec![];
            }
            let nodes: Vec<_> = (0..nodes.length())
                .filter_map(|j| nodes.item(j)?.first_child())
                .collect();
            // Restore from props, even if an interrupted decode left noise in the DOM.
            for (node, glyph) in nodes.iter().zip(graphemes(title)) {
                node.set_node_value(Some(glyph));
            }
            nodes
        })
        .collect()
}

fn use_decode(
    config: Decode,
    paused: bool,
    complete: Option<Callback<()>>,
) -> Callback<MountedEvent> {
    let (watch, stage) = use_motion_visibility();
    let mut host = use_signal(|| None::<DomElement>);
    let mut consumed = use_hook(|| CopyValue::new(None::<Decode>));
    let mut ticker = use_hook(|| CopyValue::new(None::<frame::Ticker>));
    let finish = use_callback(move |()| {
        ticker.set(None);
        if let Some(callback) = complete {
            callback.call(());
        }
    });
    use_effect(use_reactive((&config, &paused), move |(config, paused)| {
        let Some(root) = host() else { return };
        ticker.set(None);
        let rows = glyph_nodes(&root, &config.titles);
        let visibility = stage();
        if paused || !visibility.enabled || !visibility.in_view {
            state(&root, "still");
            return;
        }
        if consumed.read().as_ref() == Some(&config) {
            state(&root, "complete");
            return;
        }
        consumed.set(Some(config.clone()));
        let start = Cell::new(None);
        let last = Cell::new(-100.);
        let end = config.duration + config.delay * config.titles.len().saturating_sub(1) as f64;
        ticker.set(Some(frame::repeat(move |now| {
            let elapsed = now
                - start.get().unwrap_or_else(|| {
                    start.set(Some(now));
                    now
                });
            let done = elapsed >= end;
            if elapsed - last.get() < 40. && !done {
                return;
            }
            last.set(elapsed);
            for (i, nodes) in rows.iter().enumerate() {
                let time = elapsed - i as f64 * config.delay;
                if time < 0. || nodes.is_empty() {
                    continue;
                }
                let output = decode_heading(
                    &graphemes(&config.titles[i]),
                    if done { 1. } else { time / config.duration },
                    (elapsed / 40.).floor() as usize + i,
                    config.noise,
                );
                for (node, glyph) in nodes.iter().zip(output) {
                    node.set_node_value(Some(glyph));
                }
            }
            state(&root, if done { "complete" } else { "decoding" });
            if done {
                finish.call(());
            }
        })));
    }));
    use_callback(move |event: MountedEvent| {
        host.set(event.data().downcast::<DomElement>().cloned());
        watch.call(event);
    })
}

fn glyphs(text: &str) -> Element {
    rsx! {
        for glyph in graphemes(text) {
            span { class: "v-article-headings__glyph",
                span { class: "v-article-headings__measure", "{glyph}" }
                span { "data-decode-value": "", "{glyph}" }
            }
        }
    }
}

fn title(item: &ArticleHeadingItem) -> Element {
    // Whitespace reserves individual cells outside the inline-block words.
    let mut word = item.title.as_str();
    let mut parts = vec![];
    while let Some(end) = word.find(char::is_whitespace) {
        let (prefix, rest) = word.split_at(end);
        parts.push(rsx! {
            span { class: "v-article-headings__word", {glyphs(prefix)} }
        });
        word = rest.trim_start();
        parts.push(glyphs(&rest[..rest.len() - word.len()]));
    }
    let content = rsx! {
        span { class: "v-article-headings__accessible", "{item.title}" }
        span { "aria-hidden": "true", "data-heading-visual": "",
            for part in parts {
                {part}
            }
            span { class: "v-article-headings__word", {glyphs(word)} }
        }
    };
    if let Some(href) = item.href.as_deref().filter(|s| !s.is_empty()) {
        rsx! {
            a { href, {content} }
        }
    } else {
        content
    }
}

/// An editorial list whose decorative glyphs resolve without shifting the real headings.
#[component]
pub fn ArticleHeadings(
    items: Vec<ArticleHeadingItem>,
    #[props(default = "Field notes".to_owned(), into)] label: String,
    #[props(default = 2)] heading_level: u8,
    #[props(default = 700.)] duration: f64,
    #[props(default = 140.)] stagger: f64,
    #[props(default = 10.)] scramble_length: f64,
    #[props(default = 0.25)] preserve_chance: f64,
    #[props(default = 0.12)] tail_chance: f64,
    #[props(default)] paused: bool,
    #[props(default)] replay_key: u64,
    #[props(default)] size: ReferenceTextSize,
    on_decode_complete: Option<Callback<()>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let count = items.len();
    let noun = if count == 1 { "entry" } else { "entries" };
    let (duration, delay) = heading_timing(duration, stagger, count);
    let mount = use_decode(
        Decode {
            titles: items.iter().map(|item| item.title.clone()).collect(),
            replay: replay_key,
            duration,
            delay,
            noise: Noise {
                length: scramble_length,
                preserve: preserve_chance,
                tail: tail_chance,
            },
        },
        paused,
        on_decode_complete,
    );
    let base = attributes!(div {
        class: "v-article-headings",
        "data-slot": "article-headings",
        "data-size": size.as_str(),
        "data-running": "false",
        "data-state": "still",
        onmounted: mount,
    });
    rsx! {
        div {..merge(vec![base, attributes]),
            div { class: "v-article-headings__header",
                span { "{label}" }
                // Separate text runs preserve fractional glyph advances in the count.
                span { "{count}" " " "{noun}" }
            }
            for (i, item) in items.iter().enumerate() {
                article { key: "{item.id}", class: "v-article-headings__entry",
                    span {
                        "aria-hidden": "true",
                        class: "v-article-headings__index",
                        {format!("{:02}", i + 1)}
                    }
                    match heading_level {
                        3 => rsx! {
                            h3 { {title(item)} }
                        },
                        4 => rsx! {
                            h4 { {title(item)} }
                        },
                        _ => rsx! {
                            h2 { {title(item)} }
                        },
                    }
                    if let Some(meta) = item.meta.as_deref().filter(|s| !s.is_empty()) {
                        p { class: "v-article-headings__meta", "{meta}" }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOISE: Noise = Noise {
        length: 5.,
        preserve: 0.,
        tail: 1.,
    };

    #[test]
    fn decode_keeps_clusters_spaces_and_completed_text() {
        let text = "A 👩‍🚀 é idea";
        let chars = graphemes(text);
        assert_eq!(decode_heading(&chars, 1., 8, NOISE).concat(), text);
        for frame in 0..30 {
            let out = decode_heading(&chars, 0.3, frame, NOISE);
            assert_eq!(out[..6], ["A", " ", "👩‍🚀", " ", "é", " "]);
        }
    }

    #[test]
    fn only_unresolved_noise_changes_with_the_frame() {
        let chars = graphemes("Readable words");
        let opts = Noise {
            length: 10.,
            ..NOISE
        };
        let out = decode_heading(&chars, 0.2, 4, opts);
        assert_eq!(out, decode_heading(&chars, 0.2, 4, opts));
        assert_ne!(out, decode_heading(&chars, 0.2, 5, opts));
        assert_eq!(decode_heading(&chars, f64::NAN, 5, opts), chars);
        assert_eq!(
            decode_heading(
                &graphemes("ABC"),
                0.,
                0,
                Noise {
                    length: 1.,
                    tail: 0.,
                    ..NOISE
                }
            )
            .concat(),
            "#BC"
        );
    }

    #[test]
    fn total_stagger_is_bounded_for_long_lists() {
        let (duration, delay) = heading_timing(f64::INFINITY, 9999., 400);
        assert_eq!(duration, 700.);
        assert!(delay * 399. <= 1200.);
        assert_eq!(heading_timing(-1., f64::NAN, 0), (100., 140.));
        assert_eq!(heading_timing(9000., 900., 1), (3000., 600.));
    }
}
