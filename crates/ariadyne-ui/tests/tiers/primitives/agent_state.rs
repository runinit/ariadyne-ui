//! Markup contract tests for [`ariadyne_ui::ui::AgentState`].

use crate::common;

use ariadyne_ui::ui::{AgentState, AgentStateSize, AgentStatus};
use dioxus::prelude::*;
use std::collections::HashSet;

fn extract_ids(html: &str) -> Vec<String> {
    let mut ids = Vec::new();
    let mut rest = html;
    while let Some(pos) = rest.find(" id=\"") {
        let after = &rest[pos + 5..];
        if let Some(end) = after.find('"') {
            ids.push(after[..end].to_string());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    ids
}

/// Upstream `tests/agent-chat.test.ts`: each agent state has readable status and independent SVG definitions.
#[test]
fn each_agent_state_has_readable_status_and_independent_svg_definitions() {
    let all_html = common::render(|| {
        rsx! {
            div {
                for &status in AgentStatus::ALL {
                    AgentState { status }
                }
            }
        }
    });
    for &status in AgentStatus::ALL {
        assert!(
            all_html.contains(&format!(r#"data-status="{}""#, status.as_str())),
            "{all_html}"
        );
        assert!(all_html.contains(status.default_label()), "{all_html}");
    }
    assert_eq!(
        all_html.matches(r#"role="status""#).count(),
        6,
        "{all_html}"
    );
    assert_eq!(
        all_html.matches(r#"aria-live="polite""#).count(),
        6,
        "{all_html}"
    );
    assert_eq!(
        all_html.matches(r#"aria-atomic="true""#).count(),
        6,
        "{all_html}"
    );
    assert_eq!(
        all_html.matches(r#"data-slot="agent-state""#).count(),
        6,
        "{all_html}"
    );
    assert_eq!(
        all_html.matches(r#"data-size="md""#).count(),
        6,
        "{all_html}"
    );
    assert_eq!(
        all_html.matches(r#"aria-hidden="true""#).count(),
        6,
        "{all_html}"
    );
    assert_eq!(
        all_html.matches(r#"focusable="false""#).count(),
        6,
        "{all_html}"
    );
    assert!(!all_html.contains("data-animated="), "{all_html}");

    let both = common::render(|| {
        rsx! {
            div {
                AgentState { status: AgentStatus::Thinking }
                AgentState { status: AgentStatus::Working }
            }
        }
    });
    let ids = extract_ids(&both);
    assert_eq!(ids.len(), 8, "expected 4 defs IDs per instance: {ids:?}");
    let unique: HashSet<_> = ids.iter().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate SVG IDs: {ids:?}");
}

#[test]
fn supports_sizes_custom_copy_and_caller_overrides() {
    let html = common::render(|| {
        rsx! {
            AgentState {
                id: "custom-agent",
                status: AgentStatus::NeedsInput,
                size: AgentStateSize::Lg,
                label: "Waiting for approval",
                description: "Review the diff before continuing.",
                class: "extra-state",
                style: "margin-top:4px",
                "data-test": "agent-override",
            }
        }
    });
    assert!(html.contains(r#"id="custom-agent""#), "{html}");
    assert!(html.contains(r#"data-status="needs-input""#), "{html}");
    assert!(html.contains(r#"data-size="lg""#), "{html}");
    assert!(html.contains("v-agent-state extra-state"), "{html}");
    assert!(html.contains("margin-top:4px"), "{html}");
    assert!(html.contains(r#"data-test="agent-override""#), "{html}");
    assert!(html.contains("Waiting for approval"), "{html}");
    assert!(
        html.contains("Review the diff before continuing."),
        "{html}"
    );
    assert!(html.contains("v-agent-state__description"), "{html}");

    let empty_desc = common::render(|| {
        rsx! {
            AgentState {
                status: AgentStatus::Complete,
                size: AgentStateSize::Sm,
                label: "",
                description: "",
            }
        }
    });
    assert!(empty_desc.contains(r#"data-size="sm""#), "{empty_desc}");
    assert!(
        !empty_desc.contains("v-agent-state__description"),
        "{empty_desc}"
    );
    assert!(
        !empty_desc.contains("Complete"),
        "empty label should not fall back: {empty_desc}"
    );
}
