//! Unified line comparison of plain text.

use super::{Button, ButtonVariant};
use crate::attributes::attributes;
use crate::attributes::merge;
use dioxus::prelude::*;

#[derive(PartialEq)]
struct Line {
    old: Option<usize>,
    new: Option<usize>,
    text: String,
}

impl Line {
    fn unchanged(&self) -> bool {
        self.old.is_some() && self.new.is_some()
    }

    fn render(&self) -> Element {
        let key = match (self.old, self.new) {
            (Some(o), Some(n)) => format!("u-{o}-{n}"),
            (Some(o), None) => format!("r-{o}"),
            (None, Some(n)) => format!("a-{n}"),
            (None, None) => "x".to_owned(),
        };
        let (change, sign) = match (self.old, self.new) {
            (None, _) => ("added", "+"),
            (_, None) => ("removed", "−"),
            _ => ("unchanged", ""),
        };
        let crlf = self.text.ends_with("\r\n");
        let text = self
            .text
            .strip_suffix("\r\n")
            .unwrap_or_else(|| self.text.trim_end_matches('\n'));
        rsx! {
            tr { key: "{key}", "data-change": change,
                td { if let Some(number) = self.old { "{number}" } }
                td { if let Some(number) = self.new { "{number}" } }
                td {
                    span { aria_hidden: "true", "{sign}" }
                    span { class: "v-comparison-label", "{change}" }
                }
                td {
                    code { "{text}" }
                    if !self.unchanged() && !self.text.ends_with('\n') {
                        small { "No final newline" }
                    } else if !self.unchanged() && crlf {
                        small { "CRLF" }
                    }
                }
            }
        }
    }
}

fn compare(before: &str, after: &str) -> Vec<Line> {
    let old: Vec<_> = before.split_inclusive('\n').collect();
    let new: Vec<_> = after.split_inclusive('\n').collect();
    let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let a = &old[prefix..old.len() - suffix];
    let b = &new[prefix..new.len() - suffix];

    // Bound the longest common subsequence table to 1 MiB, even on wasm32.
    let width = b.len() + 1;
    let cells = (a.len() + 1).saturating_mul(width);
    let mut lengths = Vec::new();
    if cells <= 262_144 && !a.is_empty() && !b.is_empty() {
        lengths.resize(cells, 0_u32);
        for i in (0..a.len()).rev() {
            for j in (0..b.len()).rev() {
                let k = i * width + j;
                lengths[k] = if a[i] == b[j] {
                    1 + lengths[k + width + 1]
                } else {
                    lengths[k + width].max(lengths[k + 1])
                };
            }
        }
    }

    let mut lines = Vec::new();
    for (i, text) in old[..prefix].iter().enumerate() {
        lines.push(Line {
            old: Some(i + 1),
            new: Some(i + 1),
            text: (*text).into(),
        });
    }
    let (mut i, mut j) = (0_usize, 0_usize);
    while i < a.len() || j < b.len() {
        let k = i.saturating_mul(width).saturating_add(j);
        let x = Some(prefix + i + 1);
        let y = Some(prefix + j + 1);
        if !lengths.is_empty() && i < a.len() && j < b.len() && a[i] == b[j] {
            lines.push(Line {
                old: x,
                new: y,
                text: a[i].into(),
            });
            i += 1;
            j += 1;
        } else if j == b.len()
            || (i < a.len() && (lengths.is_empty() || lengths[k + width] >= lengths[k + 1]))
        {
            lines.push(Line {
                old: x,
                new: None,
                text: a[i].into(),
            });
            i += 1;
        } else {
            lines.push(Line {
                old: None,
                new: y,
                text: b[j].into(),
            });
            j += 1;
        }
    }
    for offset in 0..suffix {
        let i = old.len() - suffix + offset;
        let j = new.len() - suffix + offset;
        lines.push(Line {
            old: Some(i + 1),
            new: Some(j + 1),
            text: old[i].into(),
        });
    }
    lines
}

/// Compares two plain-text snippets with original line numbers and optional context.
///
/// Lines include their terminator. If the middle comparison would require more than
/// 262,144 table cells, the entire middle is shown as a replacement, retaining
/// common leading and trailing lines. Counts then describe that non-minimal edit.
#[component]
pub fn CodeComparison(
    /// Visible title and accessible name.
    #[props(into)]
    label: String,
    /// Original source.
    #[props(into)]
    before: ReadSignal<String>,
    /// Revised source.
    #[props(into)]
    after: ReadSignal<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let lines = use_memo(move || compare(&before.read(), &after.read()));
    let mut changes_only = use_signal(|| false);
    let toggle = use_callback(move |_: MouseEvent| changes_only.toggle());
    let lines = lines.read();
    let added = lines.iter().filter(|line| line.old.is_none()).count();
    let removed = lines.iter().filter(|line| line.new.is_none()).count();
    let changed = added + removed;
    let filterable = changed > 0 && changed < lines.len();
    let filtered = filterable && changes_only();
    let base = attributes!(div {
        class: "v-code-comparison",
        "data-slot": "code-comparison",
        role: "region",
        aria_label: label.clone(),
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-comparison-bar",
                strong { "{label}" }
                span { role: "status",
                    if changed == 0 { "No changes" } else { "{added} added · {removed} removed" }
                }
                Button {
                    variant: if filtered { ButtonVariant::Secondary } else { ButtonVariant::Outline },
                    aria_pressed: if filtered { "true" } else { "false" },
                    disabled: !filterable,
                    onclick: toggle,
                    "Changes only"
                }
            }
            if !lines.is_empty() {
                table { aria_label: "Line comparison",
                    thead { tr {
                        th { scope: "col", "Old" }
                        th { scope: "col", "New" }
                        th { scope: "col", span { class: "v-comparison-label", "Change" } }
                        th { scope: "col", "Source" }
                    } }
                    tbody {
                        {lines.iter().filter(|line| !filtered || !line.unchanged()).map(Line::render)}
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
    fn aligns_internal_context_and_preserves_line_endings() {
        let lines = compare("a\nb\nc\nd\n", "b\nc\nd");
        assert_eq!(
            lines.iter().map(|l| (l.old, l.new)).collect::<Vec<_>>(),
            [
                (Some(1), None),
                (Some(2), Some(1)),
                (Some(3), Some(2)),
                (Some(4), None),
                (None, Some(3))
            ]
        );
        assert_eq!(lines[3].text, "d\n");
        assert_eq!(lines[4].text, "d");
    }

    #[test]
    fn large_middle_replacement_retains_both_sources() {
        let before = format!("first\n{}last", "a\n".repeat(600));
        let after = format!("first\n{}last", "b\n".repeat(600));
        let lines = compare(&before, &after);
        assert_eq!(lines.iter().filter(|line| line.unchanged()).count(), 2);
        assert_eq!(
            lines
                .iter()
                .filter(|l| l.old.is_some())
                .map(|l| l.text.as_str())
                .collect::<String>(),
            before
        );
        assert_eq!(
            lines
                .iter()
                .filter(|l| l.new.is_some())
                .map(|l| l.text.as_str())
                .collect::<String>(),
            after
        );
    }
}
