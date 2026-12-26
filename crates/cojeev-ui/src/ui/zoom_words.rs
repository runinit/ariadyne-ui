//! Camera-tracking zoom-words text effect ported from `upstream/registry/cojeev/ui/zoom-words.tsx`.
//!
//! `replay_key` accepts `u64` (matching [`crate::ui::reference_text::use_reference_clock`])
//! rather than upstream's `string | number` union. `word_gap` is `f64` milliseconds.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::attributes::merge;
use crate::ui::reference_text::{
    ReferenceTextSize, bounded, use_reference_clock, use_reference_text,
};

fn replay_signature(replay_key: u64, text: &str, gap: f64, scale: f64) -> u64 {
    let mut hasher = DefaultHasher::new();
    replay_key.hash(&mut hasher);
    text.hash(&mut hasher);
    gap.to_bits().hash(&mut hasher);
    scale.to_bits().hash(&mut hasher);
    hasher.finish()
}

/// The camera follows measured word centers through an enlarged, growing line.
#[component]
pub fn ZoomWords(
    /// Full phrase shown in the accessible layer and tracked word-by-word by the camera.
    #[props(into)]
    text: String,
    /// Milliseconds between word reveals, bounded to `250.0..=1600.0`.
    #[props(default = 650.0)]
    word_gap: f64,
    /// Camera zoom scale, bounded to `1.0..=2.5`.
    #[props(default = 1.7)]
    zoom: f64,
    /// Pauses the animation and keeps the readable still line visible.
    #[props(default)]
    paused: bool,
    /// Changing this value resets the clock and replays the camera pan from the start.
    #[props(default)]
    replay_key: u64,
    /// Display scale (`sm`, `default`, or `lg`).
    #[props(default)]
    size: ReferenceTextSize,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let handle = use_reference_text(paused);
    #[cfg(target_arch = "wasm32")]
    let mut host_el: Signal<Option<web_sys::Element>> = use_signal(|| None);
    #[cfg(target_arch = "wasm32")]
    let mut track_el: Signal<Option<web_sys::Element>> = use_signal(|| None);

    let gap = bounded(word_gap, 250.0, 1600.0, 650.0);
    let scale = bounded(zoom, 1.0, 2.5, 1.7);
    let words: Vec<&str> = text.split_whitespace().collect();

    let signature = replay_signature(replay_key, &text, gap, scale);
    let mut key_sig = use_signal(|| signature);
    if *key_sig.peek() != signature {
        key_sig.set(signature);
    }

    use_reference_clock(
        handle.running.into(),
        key_sig.into(),
        move |_time, _delta| {
            #[cfg(target_arch = "wasm32")]
            {
                use wasm_bindgen::JsCast;
                let (Some(el), Some(line)) = (host_el.peek().clone(), track_el.peek().clone())
                else {
                    return false;
                };
                let children = line.children();
                let count = children.length();
                if count == 0 {
                    return false;
                }
                let max_index = (count - 1) as f64;
                let p = bounded((_time - 450.0) / gap, 0.0, max_index, 0.0);
                let index = p.floor() as u32;
                let mix = p - index as f64;
                let next_index = (index + 1).min(count - 1);

                let Some(a) = children
                    .item(index)
                    .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
                else {
                    return false;
                };
                let Some(b) = children
                    .item(next_index)
                    .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
                else {
                    return false;
                };

                let a_center = a.offset_left() as f64 + a.offset_width() as f64 / 2.0;
                let b_center = b.offset_left() as f64 + b.offset_width() as f64 / 2.0;
                let center = a_center * (1.0 - mix) + b_center * mix;

                if let Ok(line_html) = line.dyn_into::<web_sys::HtmlElement>() {
                    let _ = line_html.style().set_property(
                        "transform",
                        &format!("translateX({}px) scale({scale})", -center * scale),
                    );
                }

                for i in 0..count {
                    if let Some(word_el) = children
                        .item(i)
                        .and_then(|n| n.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        let reveal = bounded((_time - (i as f64) * gap) / 400.0, 0.0, 1.0, 1.0);
                        let style = word_el.style();
                        let _ = style.set_property("opacity", &reveal.to_string());
                        let _ = style
                            .set_property("filter", &format!("blur({}px)", (1.0 - reveal) * 2.0));
                        let _ = style.set_property(
                            "translate",
                            &format!("{}px {}px", (1.0 - reveal) * 8.0, (1.0 - reveal) * 6.0),
                        );
                    }
                }

                let _ = el.set_attribute("data-ready", "true");
                let done = _time >= (count as f64 + 0.5) * gap;
                let _ = el.set_attribute("data-state", if done { "complete" } else { "tracking" });
                !done
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (gap, scale);
                false
            }
        },
    );

    let running = (handle.running)();
    let base = attributes!(div {
        class: "v-zoom-words",
        "data-slot": "zoom-words",
        "data-size": size.as_str(),
        "data-running": if running { "true" } else { "false" },
        onmounted: move |evt: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                if let Some(el) = evt.data().downcast::<web_sys::Element>() {
                    host_el.set(Some(el.clone()));
                }
            }
            handle.onmounted.call(evt);
        },
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            span { class: "v-zoom-words__words", "{text}" }
            span { "aria-hidden": "true", class: "v-zoom-words__camera",
                span {
                    class: "v-zoom-words__track",
                    onmounted: move |_evt: MountedEvent| {
                        #[cfg(target_arch = "wasm32")]
                        {
                            if let Some(el) = _evt.data().downcast::<web_sys::Element>() {
                                track_el.set(Some(el.clone()));
                            }
                        }
                    },
                    for (i, word) in words.iter().enumerate() {
                        span { key: "{i}",
                            if i + 1 < words.len() {
                                "{word} "
                            } else {
                                "{word}"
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
    fn replay_signature_changes_with_any_input() {
        let base = replay_signature(0, "Hello world", 650.0, 1.7);
        assert_ne!(base, replay_signature(1, "Hello world", 650.0, 1.7));
        assert_ne!(base, replay_signature(0, "Other text", 650.0, 1.7));
        assert_ne!(base, replay_signature(0, "Hello world", 400.0, 1.7));
        assert_ne!(base, replay_signature(0, "Hello world", 650.0, 2.0));
    }
}
