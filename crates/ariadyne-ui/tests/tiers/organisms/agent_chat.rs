//! Markup contract tests for the `AgentChat` component family.

use crate::common;

use ariadyne_ui::ui::{
    AgentChat, AgentChatAside, AgentChatAttachment, AgentChatComposer, AgentChatHeader,
    AgentChatLayout, AgentChatMain, AgentChatMessage, AgentChatMessageFrom, AgentChatOption,
    AgentChatOptions, AgentChatPermission, AgentChatPermissionDecision, AgentChatProgress,
    AgentChatStep, AgentChatStepStatus, AgentChatThread, AgentStatus,
};
use dioxus::prelude::*;

fn tag_containing(html: &str, needle: &str) -> String {
    let idx = html
        .find(needle)
        .unwrap_or_else(|| panic!("missing `{needle}` in {html}"));
    let start = html[..idx]
        .rfind('<')
        .unwrap_or_else(|| panic!("missing tag start before `{needle}` in {html}"));
    let end = html[idx..]
        .find('>')
        .map(|offset| idx + offset + 1)
        .unwrap_or_else(|| panic!("missing tag end after `{needle}` in {html}"));
    html[start..end].to_string()
}

/// Upstream `tests/agent-chat.test.ts`: composer rejects whitespace, allows attachments, and exposes stop during a run.
#[test]
fn composer_rejects_whitespace_allows_attachments_and_exposes_stop_during_run() {
    let blank = common::render(|| {
        rsx! {
            AgentChatComposer { value: "  " }
        }
    });
    let send_tag = tag_containing(&blank, r#"type="submit""#);
    assert!(
        send_tag.contains("disabled"),
        "whitespace draft must disable submit button: {send_tag}"
    );
    assert!(blank.contains(r#"aria-label="Send message""#), "{blank}");

    let with_attachment = common::render(|| {
        rsx! {
            AgentChatComposer {
                value: "  ",
                attachments: vec![AgentChatAttachment {
                    id: "a".to_string(),
                    name: "brief.md".to_string(),
                    r#type: None,
                    detail: Some("4 KB".to_string()),
                }],
                on_remove_attachment: |_| {},
            }
        }
    });
    let send_with_file = tag_containing(&with_attachment, r#"type="submit""#);
    assert!(
        !send_with_file.contains("disabled"),
        "attachment must enable submit button: {send_with_file}"
    );
    assert!(
        with_attachment.contains(r#"data-slot="agent-chat-attachments""#),
        "{with_attachment}"
    );
    assert!(with_attachment.contains("brief.md"), "{with_attachment}");
    assert!(with_attachment.contains("4 KB"), "{with_attachment}");
    assert!(
        with_attachment.contains(r#"aria-label="Remove brief.md""#),
        "{with_attachment}"
    );

    let running = common::render(|| {
        rsx! {
            AgentChatComposer {
                value: "  ",
                status: AgentStatus::Working,
                on_stop: |_| {},
            }
        }
    });
    assert!(
        running.contains(r#"aria-label="Stop generation""#),
        "{running}"
    );
    assert!(running.contains(r#"data-agent-stop="true""#), "{running}");
    assert!(!running.contains(r#"type="submit""#), "{running}");
    assert!(
        running.contains("You can prepare your next message"),
        "{running}"
    );
}

/// Upstream `tests/agent-chat.test.ts`: permission decisions remain explicit and a denied receipt cannot offer Allow.
#[test]
fn permission_decisions_remain_explicit_and_denied_receipt_cannot_offer_allow() {
    let pending = common::render(|| {
        rsx! {
            AgentChatPermission {
                title: rsx! { "Read selected notes?" },
                description: rsx! { "Two selected files" },
                scope: rsx! { "notes.md · brief.md" },
                on_decision: |_| {},
            }
        }
    });
    assert!(pending.contains("Allow once"), "{pending}");
    assert!(pending.contains("Deny"), "{pending}");
    assert!(pending.contains(r#"role="group""#), "{pending}");
    assert!(pending.contains(r#"data-decision="pending""#), "{pending}");
    assert!(pending.contains("notes.md · brief.md"), "{pending}");

    let denied = common::render(|| {
        rsx! {
            AgentChatPermission {
                title: rsx! { "Read selected notes?" },
                description: rsx! { "Two selected files" },
                decision: AgentChatPermissionDecision::Denied,
                on_decision: |_| {},
            }
        }
    });
    assert!(denied.contains("Permission denied"), "{denied}");
    assert!(denied.contains(r#"data-decision="denied""#), "{denied}");
    assert!(denied.contains(r#"role="status""#), "{denied}");
    assert!(!denied.contains("<button"), "{denied}");

    let allowed = common::render(|| {
        rsx! {
            AgentChatPermission {
                title: rsx! { "Read selected notes?" },
                description: rsx! { "Two selected files" },
                decision: AgentChatPermissionDecision::Allowed,
                on_decision: |_| {},
            }
        }
    });
    assert!(allowed.contains("Permission allowed once"), "{allowed}");
    assert!(allowed.contains(r#"data-decision="allowed""#), "{allowed}");
    assert!(!allowed.contains("<button"), "{allowed}");
}

/// Upstream `tests/agent-chat.test.ts`: options require a valid enabled choice before confirming.
#[test]
fn options_require_valid_enabled_choice_before_confirming() {
    fn sample_options() -> Vec<AgentChatOption> {
        vec![
            AgentChatOption {
                value: "brief".to_string(),
                label: "Brief".to_string(),
                description: Some("Short version".to_string()),
                disabled: false,
            },
            AgentChatOption {
                value: "full".to_string(),
                label: "Full".to_string(),
                description: None,
                disabled: true,
            },
        ]
    }
    fn none_selected() -> Element {
        rsx! { AgentChatOptions { title: "Choose a format", options: sample_options() } }
    }
    fn controlled_empty() -> Element {
        let mut value = use_signal(|| None::<String>);
        rsx! {
            AgentChatOptions {
                title: "Choose a format",
                options: sample_options(),
                value,
                on_value_change: move |next: Option<String>| value.set(next),
            }
        }
    }
    fn disabled_selected() -> Element {
        rsx! { AgentChatOptions { title: "Choose a format", options: sample_options(), value: Some("full".to_string()) } }
    }
    fn missing_selected() -> Element {
        rsx! { AgentChatOptions { title: "Choose a format", options: sample_options(), value: Some("missing".to_string()) } }
    }
    fn valid_selected() -> Element {
        rsx! { AgentChatOptions { title: "Choose a format", options: sample_options(), value: Some("brief".to_string()) } }
    }

    for (name, app) in [
        ("uncontrolled", none_selected as fn() -> Element),
        ("controlled empty", controlled_empty),
        ("full", disabled_selected),
        ("missing", missing_selected),
    ] {
        let html = common::render(app);
        let button_tag = tag_containing(&html, "<button");
        assert!(
            button_tag.contains("disabled"),
            "expected disabled confirm button for {name}: {button_tag}"
        );
    }

    let valid = common::render(valid_selected);
    let button_tag = tag_containing(&valid, "<button");
    assert!(
        !button_tag.contains("disabled"),
        "expected enabled confirm button for valid option: {button_tag}"
    );
    assert!(valid.contains(r#"role="radiogroup""#), "{valid}");
    assert!(
        valid.contains(r#"data-slot="agent-chat-options""#),
        "{valid}"
    );
    assert!(valid.contains("Short version"), "{valid}");
}

#[test]
fn composer_wires_error_alert_and_aria_describedby() {
    let html = common::render(|| {
        rsx! {
            AgentChatComposer {
                value: "draft",
                error: Some(rsx! { "Network interrupted" }),
                on_retry: |_| {},
                on_attach: |_| {},
            }
        }
    });
    assert!(html.contains(r#"role="alert""#), "{html}");
    assert!(html.contains("Network interrupted"), "{html}");
    assert!(html.contains("Retry"), "{html}");
    assert!(html.contains(r#"aria-invalid="true""#), "{html}");
    assert!(html.contains(r#"aria-label="Attach files""#), "{html}");
    assert!(html.contains(r#"type="file""#), "{html}");
    let ta_tag = tag_containing(&html, "v-agent-chat__input");
    assert!(ta_tag.contains("-hint "), "{ta_tag}");
    assert!(ta_tag.contains("-error\""), "{ta_tag}");
}

#[test]
fn layout_header_thread_message_progress_and_overrides_render_expected_semantics() {
    let html = common::render(|| {
        rsx! {
            AgentChatLayout { class: "custom-layout", "data-test": "layout",
                AgentChatMain { "Workspace" }
                AgentChatAside {
                    AgentChat { class: "custom-chat", style: "max-width:600px",
                        AgentChatHeader {
                            title: rsx! { "Sprint assistant" },
                            description: rsx! { "Local preview" },
                            status: AgentStatus::NeedsInput,
                            actions: rsx! { button { r#type: "button", "Clear" } },
                        }
                        AgentChatThread { jump_label: "Jump down",
                            AgentChatMessage {
                                author: "Ada Lovelace",
                                from: AgentChatMessageFrom::User,
                                meta: rsx! { "09:41" },
                                p { "Summarize notes" }
                            }
                            AgentChatMessage {
                                author: "Cojeev",
                                actions: rsx! { button { r#type: "button", "Copy" } },
                                p { "Here is a plan." }
                            }
                            AgentChatProgress {
                                steps: vec![
                                    AgentChatStep {
                                        id: "1".to_string(),
                                        label: "Read".to_string(),
                                        detail: None,
                                        status: AgentChatStepStatus::Complete,
                                    },
                                    AgentChatStep {
                                        id: "2".to_string(),
                                        label: "Check".to_string(),
                                        detail: Some("Waiting".to_string()),
                                        status: AgentChatStepStatus::Current,
                                    },
                                    AgentChatStep {
                                        id: "3".to_string(),
                                        label: "Fail".to_string(),
                                        detail: None,
                                        status: AgentChatStepStatus::Error,
                                    },
                                ],
                            }
                        }
                    }
                }
            }
        }
    });

    assert!(html.contains("v-agent-layout custom-layout"), "{html}");
    assert!(html.contains(r#"data-test="layout""#), "{html}");
    assert!(html.contains(r#"aria-label="Agent side chat""#), "{html}");
    assert!(
        html.contains(r#"aria-label="Agent conversation""#),
        "{html}"
    );
    assert!(html.contains("v-agent-chat custom-chat"), "{html}");
    assert!(html.contains("max-width:600px"), "{html}");
    assert!(html.contains("Sprint assistant"), "{html}");
    assert!(html.contains("Local preview"), "{html}");
    assert!(html.contains(r#"data-status="needs-input""#), "{html}");
    assert!(html.contains(r#"role="log""#), "{html}");
    assert!(html.contains(r#"aria-live="polite""#), "{html}");
    assert!(html.contains(r#"aria-relevant="additions text""#), "{html}");
    assert!(html.contains("Jump down"), "{html}");
    assert!(html.contains(r#"data-from="user""#), "{html}");
    assert!(html.contains(r#"data-from="agent""#), "{html}");
    assert!(html.contains(">AL<"), "expected initials AL: {html}");
    assert!(html.contains(">C<"), "expected initials C: {html}");
    assert!(html.contains("09:41"), "{html}");
    assert!(html.contains(r#"aria-label="Work progress""#), "{html}");
    assert!(html.contains(r#"aria-current="step""#), "{html}");
    assert!(html.contains("complete: "), "{html}");
    assert!(html.contains("current: "), "{html}");
    assert!(html.contains("error: "), "{html}");
    assert!(html.contains(r#"data-state="error""#), "{html}");
}
