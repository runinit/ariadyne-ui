//! Literal search highlighting for plain text.

use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

fn next_match(text: &str, query: &str) -> Option<usize> {
    if query.is_empty() {
        return Some(0);
    }
    text.as_bytes()
        .windows(query.len())
        .position(|window| window.eq_ignore_ascii_case(query.as_bytes()))
}

/// Returns whether `text` contains `query`, ignoring ASCII case.
///
/// Non-ASCII characters match exactly. An empty query matches every string.
#[must_use]
pub fn matches_search(text: &str, query: &str) -> bool {
    next_match(text, query).is_some()
}

/// Highlights non-overlapping literal matches while retaining the original text and case.
///
/// ASCII letters match case-insensitively; non-ASCII characters match exactly. Empty queries
/// render plain text. Text is rendered as text nodes and is never interpreted as HTML.
#[component]
pub fn SearchHighlight(
    /// Text to display.
    #[props(into)]
    text: ReadSignal<String>,
    /// Literal query to highlight.
    #[props(into)]
    query: ReadSignal<String>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let text = text.read();
    let query = query.read();
    let mut pieces = Vec::new();
    let mut remaining = text.as_str();
    if !query.is_empty() {
        while let Some(index) = next_match(remaining, &query) {
            if index > 0 {
                pieces.push((false, &remaining[..index]));
            }
            let end = index + query.len();
            pieces.push((true, &remaining[index..end]));
            remaining = &remaining[end..];
        }
    }
    if !remaining.is_empty() {
        pieces.push((false, remaining));
    }
    let base = attributes!(span {
        class: "v-search-highlight",
        "data-slot": "search-highlight",
    });
    rsx! {
        span { ..merge(vec![base, attributes]),
            for (marked, part) in pieces {
                if marked {
                    mark { "{part}" }
                } else {
                    "{part}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::matches_search;

    #[test]
    fn matches_literal_ascii_case_and_exact_unicode() {
        assert!(matches_search("Café [OPS]", "fé [ops]"));
        assert!(!matches_search("Café", "FÉ"));
        assert!(!matches_search("abc", ".*"));
        assert!(matches_search("", ""));
    }
}
