use ariadyne_ui::ui::{
    AgentChat, AgentChatAside, AgentChatAttachment, AgentChatComposer, AgentChatHeader,
    AgentChatLayout, AgentChatMain, AgentChatMessage, AgentChatMessageFrom, AgentChatOption,
    AgentChatOptions, AgentChatPermission, AgentChatPermissionDecision, AgentChatProgress,
    AgentChatStep, AgentChatStepStatus, AgentChatThread, AgentStatus, Button, ButtonSize,
    ButtonVariant,
};
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum DemoMode {
    Default,
    Options,
    Running,
    Error,
}

#[derive(Clone, PartialEq, Eq)]
struct ChatEntry {
    id: usize,
    from: AgentChatMessageFrom,
    text: String,
}

fn demo_attachments() -> Vec<AgentChatAttachment> {
    vec![AgentChatAttachment {
        id: "att-1".to_string(),
        name: "working-notes.md".to_string(),
        r#type: None,
        detail: Some("12 KB · local".to_string()),
    }]
}

fn demo_options() -> Vec<AgentChatOption> {
    vec![
        AgentChatOption {
            value: "brief".to_string(),
            label: "A short brief".to_string(),
            description: Some("Three useful points to move forward.".to_string()),
            disabled: false,
        },
        AgentChatOption {
            value: "plan".to_string(),
            label: "A thoughtful plan".to_string(),
            description: Some("Steps with extra context.".to_string()),
            disabled: false,
        },
        AgentChatOption {
            value: "full".to_string(),
            label: "Full archive".to_string(),
            description: Some("Unavailable in this preview.".to_string()),
            disabled: true,
        },
    ]
}

fn demo_steps(mode: DemoMode) -> Vec<AgentChatStep> {
    match mode {
        DemoMode::Default => vec![
            AgentChatStep {
                id: "s1".to_string(),
                label: "Understand the request".to_string(),
                detail: None,
                status: AgentChatStepStatus::Complete,
            },
            AgentChatStep {
                id: "s2".to_string(),
                label: "Check with you".to_string(),
                detail: Some("Waiting for permission".to_string()),
                status: AgentChatStepStatus::Current,
            },
            AgentChatStep {
                id: "s3".to_string(),
                label: "Prepare a sample result".to_string(),
                detail: None,
                status: AgentChatStepStatus::Pending,
            },
        ],
        DemoMode::Options => vec![
            AgentChatStep {
                id: "s1".to_string(),
                label: "Understand the request".to_string(),
                detail: None,
                status: AgentChatStepStatus::Complete,
            },
            AgentChatStep {
                id: "s2".to_string(),
                label: "Choose an output format".to_string(),
                detail: None,
                status: AgentChatStepStatus::Current,
            },
        ],
        DemoMode::Running => vec![
            AgentChatStep {
                id: "s1".to_string(),
                label: "Understand the request".to_string(),
                detail: None,
                status: AgentChatStepStatus::Complete,
            },
            AgentChatStep {
                id: "s2".to_string(),
                label: "Prepare a sample result".to_string(),
                detail: Some("Shaping the summary".to_string()),
                status: AgentChatStepStatus::Current,
            },
        ],
        DemoMode::Error => vec![
            AgentChatStep {
                id: "s1".to_string(),
                label: "Understand the request".to_string(),
                detail: None,
                status: AgentChatStepStatus::Complete,
            },
            AgentChatStep {
                id: "s2".to_string(),
                label: "Prepare a sample result".to_string(),
                detail: Some("Interrupted".to_string()),
                status: AgentChatStepStatus::Error,
            },
        ],
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut mode = use_signal(|| DemoMode::Default);
    let mut draft = use_signal(String::new);
    let mut attachments = use_signal(Vec::<AgentChatAttachment>::new);
    let mut permission = use_signal(|| AgentChatPermissionDecision::Pending);
    let mut selected_option = use_signal(|| None::<String>);
    let mut messages = use_signal(Vec::<ChatEntry>::new);
    let mut next_msg_id = use_signal(|| 1_usize);
    let mut log = use_signal(|| "Ready".to_string());

    let current_mode = mode();
    let status = match current_mode {
        DemoMode::Default => AgentStatus::NeedsInput,
        DemoMode::Options => AgentStatus::NeedsInput,
        DemoMode::Running => AgentStatus::Working,
        DemoMode::Error => AgentStatus::Error,
    };
    let error = use_memo(move || {
        (mode() == DemoMode::Error).then(|| rsx! { "Demo interruption. Retry to continue." })
    });
    let has_attachments = !attachments().is_empty();

    rsx! {
        AgentChatLayout { style: "max-width:980px",
            AgentChatMain { style: "display:grid;gap:10px",
                div { style: "display:grid;gap:4px",
                    h3 { style: "margin:0;font:var(--fw-semibold) var(--fs-lead)/1.3 var(--font-display);color:var(--v-text)", "Conversation controls" }
                    p { style: "margin:0;font-size:var(--fs-small);color:var(--v-text-2)", "Switch workflow states to inspect progress, permissions, choices, attachments, and stop." }
                }
                div {
                    role: "group",
                    "aria-label": "Chat demo controls",
                    style: "display:flex;flex-wrap:wrap;gap:6px",
                    Button {
                        id: "ac-mode-default",
                        size: ButtonSize::Sm,
                        variant: if current_mode == DemoMode::Default { ButtonVariant::Default } else { ButtonVariant::Secondary },
                        onclick: move |_| {
                            mode.set(DemoMode::Default);
                            permission.set(AgentChatPermissionDecision::Pending);
                            log.set("Mode: default".to_string());
                        },
                        "Default"
                    }
                    Button {
                        id: "ac-mode-options",
                        size: ButtonSize::Sm,
                        variant: if current_mode == DemoMode::Options { ButtonVariant::Default } else { ButtonVariant::Secondary },
                        onclick: move |_| {
                            mode.set(DemoMode::Options);
                            selected_option.set(None);
                            log.set("Mode: options".to_string());
                        },
                        "Options"
                    }
                    Button {
                        id: "ac-mode-running",
                        size: ButtonSize::Sm,
                        variant: if current_mode == DemoMode::Running { ButtonVariant::Default } else { ButtonVariant::Secondary },
                        onclick: move |_| {
                            mode.set(DemoMode::Running);
                            log.set("Mode: running".to_string());
                        },
                        "Running"
                    }
                    Button {
                        id: "ac-mode-error",
                        size: ButtonSize::Sm,
                        variant: if current_mode == DemoMode::Error { ButtonVariant::Default } else { ButtonVariant::Secondary },
                        onclick: move |_| {
                            mode.set(DemoMode::Error);
                            log.set("Mode: error".to_string());
                        },
                        "Error"
                    }
                    Button {
                        id: "ac-attach-toggle",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        onclick: move |_| {
                            if attachments.peek().is_empty() {
                                attachments.set(demo_attachments());
                                log.set("Attached working-notes.md".to_string());
                            } else {
                                attachments.set(Vec::new());
                                log.set("Cleared attachments".to_string());
                            }
                        },
                        if has_attachments { "Clear files" } else { "Add file" }
                    }
                }
                p { id: "ac-log", role: "status", style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)", "{log}" }
            }
            AgentChatAside {
                AgentChat { style: "height:620px;min-height:440px",
                    AgentChatHeader {
                        title: rsx! { "A little room to think" },
                        description: rsx! { "Cojeev · your working companion" },
                        status,
                    }
                    AgentChatThread {
                        AgentChatMessage {
                            from: AgentChatMessageFrom::User,
                            author: "You",
                            meta: rsx! { "09:41" },
                            p { "Turn my notes into a clear next step." }
                        }
                        AgentChatMessage {
                            author: "Cojeev",
                            meta: rsx! { "09:41" },
                            p { "I put a small workflow together. Review the step below before I continue." }
                            AgentChatProgress { steps: demo_steps(current_mode) }
                            if current_mode == DemoMode::Default || current_mode == DemoMode::Running {
                                AgentChatPermission {
                                    title: rsx! { "Use the selected context?" },
                                    description: rsx! { "Only the listed file is included." },
                                    scope: rsx! { "working-notes.md" },
                                    decision: permission(),
                                    on_decision: move |choice: AgentChatPermissionDecision| {
                                        permission.set(choice);
                                        log.set(format!("Decision: {}", choice.as_str()));
                                    },
                                }
                            }
                            if current_mode == DemoMode::Options {
                                AgentChatOptions {
                                    title: "Choose a format",
                                    options: demo_options(),
                                    value: selected_option,
                                    on_value_change: move |next: Option<String>| {
                                        log.set(format!("Selected: {}", next.as_deref().unwrap_or("none")));
                                        selected_option.set(next);
                                    },
                                    on_confirm: move |confirmed: String| {
                                        log.set(format!("Confirmed: {confirmed}"));
                                        mode.set(DemoMode::Running);
                                    },
                                }
                            }
                        }
                        for entry in messages() {
                            AgentChatMessage {
                                key: "{entry.id}",
                                from: entry.from,
                                author: if entry.from == AgentChatMessageFrom::User { "You" } else { "Cojeev" },
                                p { "{entry.text}" }
                            }
                        }
                    }
                    AgentChatComposer {
                        value: draft,
                        on_value_change: move |next: String| draft.set(next),
                        on_send: move |()| {
                            let text = draft.peek().trim().to_string();
                            let count = attachments.peek().len();
                            let id = *next_msg_id.peek();
                            next_msg_id.set(id + 1);
                            let body = if !text.is_empty() {
                                text.clone()
                            } else {
                                format!("Sent {count} attachment(s)")
                            };
                            messages.write().push(ChatEntry {
                                id,
                                from: AgentChatMessageFrom::User,
                                text: body.clone(),
                            });
                            draft.set(String::new());
                            attachments.set(Vec::new());
                            log.set(format!("Sent: {body}"));
                        },
                        status,
                        on_stop: move |()| {
                            mode.set(DemoMode::Default);
                            log.set("Stopped".to_string());
                        },
                        attachments,
                        on_attach: move |files: Vec<ariadyne_ui::ui::DropzoneFile>| {
                            let mut current = attachments.peek().clone();
                            for (index, file) in files.into_iter().enumerate() {
                                let kb = file.size.div_ceil(1024).max(1);
                                current.push(AgentChatAttachment {
                                    id: format!("upload-{}-{}", current.len(), index),
                                    name: file.name,
                                    r#type: None,
                                    detail: Some(format!("{kb} KB · local")),
                                });
                            }
                            attachments.set(current);
                            log.set("Files attached".to_string());
                        },
                        on_remove_attachment: move |remove_id: String| {
                            attachments.write().retain(|item| item.id != remove_id);
                            log.set("Removed attachment".to_string());
                        },
                        error,
                        on_retry: move |()| {
                            mode.set(DemoMode::Running);
                            log.set("Retried".to_string());
                        },
                    }
                }
            }
        }
    }
}
