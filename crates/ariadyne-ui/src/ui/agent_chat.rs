//! Composable agent conversation with a bounded thread, draft composer, attachments, progress,
//! explicit permission prompts, and single-choice option cards.
//!
//! Exports [`AgentChat`], [`AgentChatAside`], [`AgentChatComposer`], [`AgentChatHeader`],
//! [`AgentChatLayout`], [`AgentChatMain`], [`AgentChatMessage`], [`AgentChatOptions`],
//! [`AgentChatPermission`], [`AgentChatProgress`], and [`AgentChatThread`], along with supporting
//! data and enum types.
//!
//! `on_attach` reports [`DropzoneFile`] metadata snapshots instead of browser-only `File` handles
//! so callbacks and tests compile natively as well as on wasm.

use super::{
    AgentState, AgentStateSize, AgentStatus, Attachment, AttachmentAction, AttachmentActions,
    AttachmentMeta, AttachmentName, AttachmentType, Avatar, AvatarFallback, AvatarVariant, Bubble,
    BubbleContent, BubbleContentVariant, Button, ButtonSize, ButtonType, ButtonVariant,
    DropzoneFile, Icon, Input, InputGroup, InputGroupAddon, InputGroupButton, InputGroupTextarea,
    Message, MessageContent, MessageDescription, MessageScroller, MessageScrollerJump,
    MessageVariant, MotionPresence, MotionSurface, PresencePreset, Questionnaire,
    QuestionnaireOption, QuestionnaireOptionBody, QuestionnaireOptions, QuestionnaireQuestion,
    ScrollAreaType, icons,
};
use crate::attributes::{Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::dom;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::HtmlElement;

#[cfg(target_arch = "wasm32")]
struct StopFocusGuard {
    _focus: dom::Listener,
    _blur: dom::Listener,
}

#[cfg(not(target_arch = "wasm32"))]
struct StopFocusGuard;

/// Distinct component type from [`ComposerSendButton`] so switching between Send and Stop
/// always replaces the underlying `<button>` element and fires `onmounted`.
#[component]
fn ComposerStopButton(
    disabled: bool,
    on_stop: Option<EventHandler<()>>,
    focus_textarea: Callback<()>,
    stop_had_focus: CopyValue<bool>,
) -> Element {
    let mut stop_focus_guard = use_hook(|| CopyValue::new(None::<StopFocusGuard>));
    rsx! {
        InputGroupButton {
            variant: ButtonVariant::Secondary,
            class: "v-agent-chat__send",
            disabled: disabled || on_stop.is_none(),
            onclick: move |_| {
                if let Some(on_stop) = on_stop {
                    on_stop.call(());
                }
                focus_textarea.call(());
            },
            attributes: attributes!(button {
                "data-agent-stop": "true",
                "aria-label": "Stop generation",
                onmounted: move |_event: MountedEvent| {
                    #[cfg(target_arch = "wasm32")]
                    if let Some(el) = _event
                        .data()
                        .downcast::<web_sys::Element>()
                        .map(|el| el.clone().unchecked_into::<HtmlElement>())
                    {
                        let is_focused = dom::document()
                            .and_then(|d| d.active_element())
                            .is_some_and(|a| a.is_same_node(Some(el.as_ref())));
                        let _ = stop_had_focus.try_write().map(|mut v| *v = is_focused);
                        let mut focus_flag = stop_had_focus;
                        let on_focus = dom::listen(
                            &el,
                            "focus",
                            move |_: web_sys::FocusEvent| {
                                let _ = focus_flag.try_write().map(|mut v| *v = true);
                            },
                        );
                        let mut blur_flag = stop_had_focus;
                        let on_blur = dom::listen(
                            &el,
                            "blur",
                            move |_: web_sys::FocusEvent| {
                                let _ = blur_flag.try_write().map(|mut v| *v = false);
                            },
                        );
                        stop_focus_guard.set(Some(StopFocusGuard {
                            _focus: on_focus,
                            _blur: on_blur,
                        }));
                    }
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        let _ = (stop_had_focus, &mut stop_focus_guard);
                    }
                },
            }),
            Icon { icon: icons::SQUARE, style: "width:14px;height:14px;fill:currentColor" }
            span { "Stop" }
        }
    }
}

/// Distinct component type from [`ComposerStopButton`] so Send/Stop never reuse the same node.
#[component]
fn ComposerSendButton(disabled: bool) -> Element {
    rsx! {
        InputGroupButton {
            class: "v-agent-chat__send",
            r#type: ButtonType::Submit,
            disabled,
            attributes: attributes!(button {
                "aria-label": "Send message",
            }),
            Icon { icon: icons::ARROW_UP, style: "width:18px;height:18px" }
            span { "Send" }
        }
    }
}

static NEXT_AGENT_CHAT_ID: AtomicUsize = AtomicUsize::new(1);

const DEFAULT_MAX_LENGTH: usize = 12_000;

/// Sender side of an [`AgentChatMessage`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentChatMessageFrom {
    /// Message authored by the agent.
    #[default]
    Agent,
    /// Message authored by the user.
    User,
}

impl AgentChatMessageFrom {
    /// Value emitted on `data-from`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::User => "user",
        }
    }
}

/// File attachment preview shown inside [`AgentChatComposer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentChatAttachment {
    /// Stable identifier used for keying and removal callbacks.
    pub id: String,
    /// Display file name.
    pub name: String,
    /// Optional short type label rendered inside [`AttachmentType`].
    pub r#type: Option<String>,
    /// Optional secondary metadata such as file size or storage scope.
    pub detail: Option<String>,
}

/// Explicit consent state of an [`AgentChatPermission`] card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentChatPermissionDecision {
    /// Waiting for an explicit allow or deny action.
    #[default]
    Pending,
    /// Permission was granted once.
    Allowed,
    /// Permission was denied.
    Denied,
}

impl AgentChatPermissionDecision {
    /// Value emitted on `data-decision`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Allowed => "allowed",
            Self::Denied => "denied",
        }
    }
}

/// Single selectable choice presented inside [`AgentChatOptions`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentChatOption {
    /// Value passed to `on_value_change` and `on_confirm`.
    pub value: String,
    /// Primary option heading.
    pub label: String,
    /// Optional supporting explanation.
    pub description: Option<String>,
    /// Prevents selection and confirmation of this option.
    pub disabled: bool,
}

/// Lifecycle state of an [`AgentChatStep`] in [`AgentChatProgress`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AgentChatStepStatus {
    /// Not started yet.
    #[default]
    Pending,
    /// Currently in progress (`aria-current="step"`).
    Current,
    /// Finished cleanly.
    Complete,
    /// Interrupted or failed.
    Error,
}

impl AgentChatStepStatus {
    /// Value emitted on `data-state` and screen-reader status prefix.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Current => "current",
            Self::Complete => "complete",
            Self::Error => "error",
        }
    }
}

/// One step rendered inside an [`AgentChatProgress`] ordered list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentChatStep {
    /// Stable identifier used as the list item key.
    pub id: String,
    /// Short title describing the step.
    pub label: String,
    /// Optional supporting note below the label.
    pub detail: Option<String>,
    /// Current step status.
    pub status: AgentChatStepStatus,
}

/// Up to two leading characters across whitespace-separated words, matching upstream's avatar fallback.
fn author_initials(author: &str) -> String {
    author
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect()
}

/// Returns `true` when the agent is actively thinking or working.
const fn is_agent_running(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Thinking | AgentStatus::Working)
}

/// UTF-16 code unit length matching JavaScript's `String.prototype.length`.
fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

/// Determines whether the composer's Send action is enabled.
fn can_send_draft(
    value: &str,
    attachment_count: usize,
    status: AgentStatus,
    disabled: bool,
    max_length: usize,
) -> bool {
    !disabled
        && !is_agent_running(status)
        && (!value.trim().is_empty() || attachment_count > 0)
        && utf16_len(value) <= max_length
}

/// Returns `true` when `value` matches a non-disabled option.
fn is_valid_option(options: &[AgentChatOption], value: Option<&str>) -> bool {
    value.is_some_and(|selected| {
        options
            .iter()
            .any(|option| option.value == selected && !option.disabled)
    })
}

fn next_id(prefix: &str) -> String {
    let next = NEXT_AGENT_CHAT_ID.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{next}")
}

#[cfg(target_arch = "wasm32")]
fn files_from_list(list: Option<web_sys::FileList>) -> Vec<DropzoneFile> {
    let Some(list) = list else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|index| list.get(index))
        .map(|file| DropzoneFile {
            name: file.name(),
            size: file.size().max(0.0) as u64,
            file_type: file.type_(),
            last_modified: file.last_modified() as i64,
        })
        .collect()
}

/// Two-column workspace layout placing main work beside a sticky conversation column.
#[component]
pub fn AgentChatLayout(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-agent-layout",
        "data-slot": "agent-chat-layout",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Primary unconstrained work area inside an [`AgentChatLayout`].
#[component]
pub fn AgentChatMain(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-agent-layout__main",
        "data-slot": "agent-chat-main",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Sticky side column framing an [`AgentChat`] inside an [`AgentChatLayout`].
#[component]
pub fn AgentChatAside(
    #[props(extends = GlobalAttributes, extends = aside)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(aside {
        class: "v-agent-layout__aside",
        "data-slot": "agent-chat-aside",
        aria_label: "Agent side chat",
    });
    rsx! {
        aside { ..merge(vec![base, attributes]), {children} }
    }
}

/// Bounded conversation surface. Compose [`AgentChatHeader`], [`AgentChatThread`], and
/// [`AgentChatComposer`] as children.
#[component]
pub fn AgentChat(
    #[props(extends = GlobalAttributes, extends = section)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(section {
        class: "v-agent-chat",
        "data-slot": "agent-chat",
        aria_label: "Agent conversation",
    });
    rsx! {
        section { ..merge(vec![base, attributes]), {children} }
    }
}

/// Top bar displaying conversation title, optional description/actions, and a compact [`AgentState`].
#[component]
pub fn AgentChatHeader(
    /// Heading content rendered inside `<h2>`. Defaults to `"Cojeev"`.
    title: Option<Element>,
    /// Optional supporting description rendered below the heading.
    description: Option<Element>,
    /// Current agent status shown by the compact [`AgentState`].
    #[props(default)]
    status: AgentStatus,
    /// Optional label override passed to [`AgentState`].
    #[props(into)]
    status_label: Option<String>,
    /// Optional trailing action controls aligned beside the heading.
    actions: Option<Element>,
    #[props(extends = GlobalAttributes, extends = header)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(header {
        class: "v-agent-chat__header",
        "data-slot": "agent-chat-header",
    });
    rsx! {
        header { ..merge(vec![base, attributes]),
            div { class: "v-agent-chat__heading",
                h2 { {title.unwrap_or_else(|| rsx! { "Cojeev" })} }
                if let Some(description) = description {
                    p { {description} }
                }
            }
            if let Some(actions) = actions {
                div { class: "v-agent-chat__header-actions", {actions} }
            }
            AgentState { status, size: AgentStateSize::Sm, label: status_label }
            if let Some(children) = children {
                {children}
            }
        }
    }
}

/// Scrollable live message log that retains scroll position while detached and offers a jump button.
#[component]
pub fn AgentChatThread(
    /// Label displayed inside the detached jump-to-latest control.
    #[props(into, default = "Latest message".to_string())]
    jump_label: String,
    /// Distance in pixels from the bottom still treated as attached.
    #[props(default = 24.0)]
    follow_threshold: ReadSignal<f64>,
    /// Notified whenever the viewport attaches to or detaches from the bottom.
    on_at_bottom_change: Option<EventHandler<bool>>,
    /// Scrollbar visibility policy forwarded to [`MessageScroller`].
    #[props(default = ScrollAreaType::Always)]
    scrollbar_type: ReadSignal<ScrollAreaType>,
    /// Scroll handler forwarded to [`MessageScroller`].
    onscroll: Option<EventHandler<ScrollEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-agent-chat__thread",
        "data-slot": "agent-chat-thread",
        role: "log",
        aria_label: "Conversation messages",
        aria_live: "polite",
        aria_relevant: "additions text",
        tabindex: "0",
    });
    rsx! {
        Bubble {
            r#as: move |slot: Slot| rsx! {
                MessageScroller {
                    follow_threshold,
                    on_at_bottom_change,
                    scrollbar_type,
                    onscroll,
                    attributes: slot.attributes,
                    {slot.children}
                }
            },
            attributes: merge(vec![base, attributes]),
            {children}
            MessageScrollerJump { class: "v-agent-chat__jump", "{jump_label}" }
        }
    }
}

/// Conversational turn combining an avatar, author line, bubble body, and optional actions.
#[component]
pub fn AgentChatMessage(
    /// Sender display name and source for default avatar initials.
    #[props(into, default = "Cojeev".to_string())]
    author: String,
    /// Whether the message originates from the agent or the user.
    #[props(default)]
    from: AgentChatMessageFrom,
    /// Optional replacement for the default initials [`Avatar`].
    avatar: Option<Element>,
    /// Optional metadata rendered inline after the author name.
    meta: Option<Element>,
    /// Optional row of actions rendered beneath the message bubble.
    actions: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let is_user = from == AgentChatMessageFrom::User;
    let message_variant = if is_user {
        MessageVariant::Me
    } else {
        MessageVariant::Default
    };
    let bubble_variant = if is_user {
        BubbleContentVariant::Me
    } else {
        BubbleContentVariant::Default
    };
    let avatar_variant = if is_user {
        AvatarVariant::Blue
    } else {
        AvatarVariant::Pink
    };
    let initials = author_initials(&author);
    let base = attributes!(div {
        class: "v-agent-chat__message",
        "data-slot": "agent-chat-message",
        "data-from": from.as_str(),
    });
    rsx! {
        MotionSurface {
            preset: PresencePreset::Rise,
            r#as: move |slot: Slot| rsx! {
                Message {
                    variant: message_variant,
                    attributes: slot.attributes,
                    {slot.children}
                }
            },
            attributes: merge(vec![base, attributes]),
            if let Some(avatar) = avatar {
                {avatar}
            } else {
                Avatar {
                    variant: avatar_variant,
                    class: "v-agent-chat__avatar",
                    "aria-hidden": "true",
                    AvatarFallback { "{initials}" }
                }
            }
            MessageContent { class: "v-agent-chat__message-content",
                MessageDescription { class: "v-agent-chat__author",
                    "{author}"
                    if let Some(meta) = meta {
                        span { {meta} }
                    }
                }
                BubbleContent {
                    variant: bubble_variant,
                    class: "v-agent-chat__message-body",
                    {children}
                }
                if let Some(actions) = actions {
                    div { class: "v-agent-chat__message-actions", {actions} }
                }
            }
        }
    }
}

/// Controlled draft composer with optional attachments, error banner, retry, and stop control.
#[component]
pub fn AgentChatComposer(
    /// Controlled draft text.
    #[props(into)]
    value: ReadSignal<String>,
    /// Called on every draft change.
    on_value_change: Option<EventHandler<String>>,
    /// Called when the user submits a sendable draft or presses `Cmd`/`Ctrl`+`Enter`.
    on_send: Option<EventHandler<()>>,
    /// Agent status governing the Send/Stop control swap.
    #[props(default)]
    status: AgentStatus,
    /// Called when the user activates Stop while the agent is thinking or working.
    on_stop: Option<EventHandler<()>>,
    /// Currently attached files displayed above the draft field.
    #[props(default)]
    attachments: ReadSignal<Vec<AgentChatAttachment>>,
    /// Enables the file picker button and receives selected file metadata.
    on_attach: Option<EventHandler<Vec<DropzoneFile>>>,
    /// Enables per-attachment remove buttons and receives the removed attachment `id`.
    on_remove_attachment: Option<EventHandler<String>>,
    /// Optional `accept` filter applied to the hidden file input.
    #[props(into)]
    accept: Option<String>,
    /// Disables drafting, attaching, removing, retrying, and sending/stopping.
    #[props(default)]
    disabled: bool,
    /// Placeholder text shown when the draft is empty.
    #[props(into, default = "Ask, explore, or make something…".to_string())]
    placeholder: String,
    /// Accessible screen-reader label associated with the draft textarea.
    #[props(into, default = "Message Cojeev".to_string())]
    label: String,
    /// Optional helper caption replacing the default keyboard hint.
    hint: Option<Element>,
    /// Optional error message shown in a live alert banner above the draft field.
    #[props(default)]
    error: ReadSignal<Option<Element>>,
    /// Enables a Retry button inside the error banner.
    on_retry: Option<EventHandler<()>>,
    /// Maximum allowed UTF-16 code units in the draft.
    #[props(default = DEFAULT_MAX_LENGTH)]
    max_length: usize,
    #[props(extends = GlobalAttributes, extends = form)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let id = use_hook(|| next_id("agent-chat"));
    let draft_id = format!("{id}-draft");
    let hint_id = format!("{id}-hint");
    let error_id = format!("{id}-error");

    #[cfg(target_arch = "wasm32")]
    let mut textarea_el = use_hook(|| CopyValue::new(None::<HtmlElement>));
    #[cfg(target_arch = "wasm32")]
    let mut file_input_el = use_hook(|| CopyValue::new(None::<web_sys::HtmlInputElement>));

    let mut was_running = use_hook(|| CopyValue::new(is_agent_running(status)));
    let mut stop_had_focus = use_hook(|| CopyValue::new(false));

    let mut last_attachments = use_signal(|| attachments.peek().clone());
    let mut last_error = use_signal(|| error.peek().clone());

    let running = is_agent_running(status);
    let current_value = value();
    let current_attachments = attachments();
    let current_error = error();
    let has_error = current_error.is_some();
    let can_send = can_send_draft(
        &current_value,
        current_attachments.len(),
        status,
        disabled,
        max_length,
    );

    let attachments_present = use_memo(move || !attachments().is_empty());
    let error_present = use_memo(move || error().is_some());

    use_effect(move || {
        let items = attachments();
        if !items.is_empty() {
            last_attachments.set(items);
        }
    });
    use_effect(move || {
        let err = error();
        if err.is_some() {
            last_error.set(err);
        }
    });
    use_effect(use_reactive(&running, move |running| {
        let prev = *was_running.peek();
        if prev && !running && *stop_had_focus.peek() {
            #[cfg(target_arch = "wasm32")]
            if let Some(el) = textarea_el.peek().as_ref() {
                let _ = el.focus();
            }
        }
        stop_had_focus.set(false);
        was_running.set(running);
    }));

    let described_by = if has_error {
        format!("{hint_id} {error_id}")
    } else {
        hint_id.clone()
    };

    let focus_textarea = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        if let Some(el) = textarea_el.peek().as_ref() {
            let _ = el.focus();
        }
    });

    let displayed_attachments = if current_attachments.is_empty() {
        last_attachments()
    } else {
        current_attachments.clone()
    };
    let displayed_error = current_error.or_else(&*last_error);

    let textarea_value = use_memo(move || Some(value()));
    let textarea_attrs = attributes!(textarea {
        id: draft_id.clone(),
        class: "v-agent-chat__input",
        rows: "3",
        maxlength: max_length.to_string(),
        disabled: disabled,
        placeholder: placeholder,
        "aria-invalid": has_error.then_some("true"),
        "aria-describedby": described_by,
        onmounted: move |_event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                let el = _event
                    .data()
                    .downcast::<web_sys::Element>()
                    .map(|el| el.clone().unchecked_into::<HtmlElement>());
                textarea_el.set(el);
            }
        },
        onkeydown: move |event: KeyboardEvent| {
            #[cfg(target_arch = "wasm32")]
            let composing = event
                .data()
                .downcast::<web_sys::KeyboardEvent>()
                .is_some_and(web_sys::KeyboardEvent::is_composing);
            #[cfg(not(target_arch = "wasm32"))]
            let composing = false;
            let allowed = can_send_draft(
                &value.peek(),
                attachments.peek().len(),
                status,
                disabled,
                max_length,
            );
            if event.key() == Key::Enter
                && (event.modifiers().meta() || event.modifiers().ctrl())
                && !composing
                && allowed
            {
                event.prevent_default();
                if let Some(on_send) = on_send {
                    on_send.call(());
                }
            }
        },
    });

    let file_input_attrs = attributes!(input {
        class: "v-agent-chat__sr-only",
        r#type: "file",
        tabindex: "-1",
        "aria-hidden": "true",
        accept: accept,
        multiple: true,
        onmounted: move |_event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            {
                let el = _event
                    .data()
                    .downcast::<web_sys::Element>()
                    .map(|el| el.clone().unchecked_into::<web_sys::HtmlInputElement>());
                file_input_el.set(el);
            }
        },
    });

    let base = attributes!(form {
        class: "v-agent-chat__composer",
        "data-slot": "agent-chat-composer",
        onsubmit: move |event: FormEvent| {
            event.prevent_default();
            let allowed = can_send_draft(
                &value.peek(),
                attachments.peek().len(),
                status,
                disabled,
                max_length,
            );
            if allowed {
                focus_textarea.call(());
                if let Some(on_send) = on_send {
                    on_send.call(());
                }
            }
        },
    });

    rsx! {
        form { ..merge(vec![base, attributes]),
            label { class: "v-agent-chat__sr-only", r#for: draft_id, "{label}" }
            MotionPresence { present: attachments_present,
                MotionSurface {
                    preset: PresencePreset::Rise,
                    class: "v-agent-chat__attachments",
                    "data-slot": "agent-chat-attachments",
                    for file in displayed_attachments {
                        {
                            let file_id = file.id.clone();
                            let file_name = file.name.clone();
                            let file_type = file.r#type.clone();
                            let file_detail = file.detail.clone();
                            let remove_label = format!("Remove {file_name}");
                            rsx! {
                                MotionSurface {
                                    key: "{file_id}",
                                    preset: PresencePreset::Scale,
                                    class: "v-agent-chat__attachment",
                                    r#as: move |slot: Slot| rsx! {
                                        Attachment {
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    AttachmentType {
                                        if let Some(file_type) = file_type {
                                            "{file_type}"
                                        } else {
                                            Icon { icon: icons::FILE_TEXT, style: "width:16px;height:16px" }
                                        }
                                    }
                                    AttachmentName { title: "{file_name}",
                                        "{file_name}"
                                        if let Some(file_detail) = file_detail {
                                            AttachmentMeta { "{file_detail}" }
                                        }
                                    }
                                    if let Some(on_remove) = on_remove_attachment {
                                        AttachmentActions {
                                            AttachmentAction {
                                                disabled: disabled || running,
                                                "aria-label": remove_label,
                                                onclick: move |_| on_remove.call(file_id.clone()),
                                                Icon { icon: icons::X, style: "width:16px;height:16px" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            MotionPresence { present: error_present,
                MotionSurface {
                    preset: PresencePreset::Rise,
                    id: error_id,
                    class: "v-agent-chat__error",
                    role: "alert",
                    span {
                        if let Some(err) = displayed_error {
                            {err}
                        }
                    }
                    if let Some(on_retry) = on_retry {
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            disabled: disabled || running,
                            onclick: move |_| on_retry.call(()),
                            "Retry"
                        }
                    }
                }
            }
            InputGroup { class: "v-agent-chat__draft",
                InputGroupTextarea {
                    value: textarea_value,
                    oninput: move |event: FormEvent| {
                        if let Some(on_value_change) = on_value_change {
                            on_value_change.call(event.value());
                        }
                    },
                    attributes: textarea_attrs,
                }
                InputGroupAddon { class: "v-agent-chat__composer-bar",
                    if let Some(on_attach) = on_attach {
                        Input {
                            disabled: disabled || running,
                            onchange: move |_event: FormEvent| {
                                #[cfg(target_arch = "wasm32")]
                                if let Some(input) = file_input_el.peek().as_ref() {
                                    let files = files_from_list(input.files());
                                    if !files.is_empty() {
                                        on_attach.call(files);
                                    }
                                    input.set_value("");
                                }
                                #[cfg(not(target_arch = "wasm32"))]
                                {
                                    let _ = on_attach;
                                }
                            },
                            attributes: file_input_attrs,
                        }
                        InputGroupButton {
                            variant: ButtonVariant::Ghost,
                            class: "v-agent-chat__attach-button",
                            disabled: disabled || running,
                            "aria-label": "Attach files",
                            onclick: move |_| {
                                #[cfg(target_arch = "wasm32")]
                                if let Some(input) = file_input_el.peek().as_ref() {
                                    input.click();
                                }
                            },
                            Icon { icon: icons::PAPERCLIP, style: "width:18px;height:18px" }
                        }
                    }
                    span { class: "v-agent-chat__composer-note",
                        if running {
                            "You can prepare your next message"
                        } else {
                            "A little context goes a long way"
                        }
                    }
                    if running {
                        ComposerStopButton {
                            disabled,
                            on_stop,
                            focus_textarea,
                            stop_had_focus,
                        }
                    } else {
                        ComposerSendButton {
                            disabled: !can_send,
                        }
                    }
                }
            }
            p { id: hint_id, class: "v-agent-chat__hint",
                if let Some(hint) = hint {
                    {hint}
                } else {
                    Icon { icon: icons::CORNER_DOWN_LEFT, style: "width:12px;height:12px" }
                    " Enter for a new line · ⌘ / Ctrl + Enter to send"
                }
            }
            if let Some(children) = children {
                {children}
            }
        }
    }
}

/// Explicit permission prompt requiring a deliberate allow or deny choice before rendering a receipt.
#[component]
pub fn AgentChatPermission(
    /// Short heading describing the requested permission.
    title: Element,
    /// Explanation of what granting the permission allows.
    description: Element,
    /// Optional scope details (such as file names or resources) separated by rules.
    scope: Option<Element>,
    /// Current consent state. Pending shows actions; allowed/denied shows a status receipt only.
    #[props(default)]
    decision: AgentChatPermissionDecision,
    /// Called with the user's explicit allow or deny choice.
    on_decision: Option<EventHandler<AgentChatPermissionDecision>>,
    /// Disables the Allow and Deny buttons while pending.
    #[props(default)]
    disabled: bool,
    /// Label on the primary Allow button.
    #[props(into, default = "Allow once".to_string())]
    allow_label: String,
    /// Label on the secondary Deny button.
    #[props(into, default = "Deny".to_string())]
    deny_label: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| next_id("agent-chat-permission"));
    let title_id = format!("{id}-title");
    let description_id = format!("{id}-description");
    let base = attributes!(div {
        class: "v-agent-chat__permission",
        "data-slot": "agent-chat-permission",
        "data-decision": decision.as_str(),
        role: "group",
        aria_labelledby: title_id.clone(),
        aria_describedby: description_id.clone(),
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-agent-chat__decision-title",
                Icon { icon: icons::SHIELD_CHECK, style: "width:19px;height:19px" }
                h3 { id: title_id, {title} }
            }
            p { id: description_id, {description} }
            if let Some(scope) = scope {
                div { class: "v-agent-chat__scope", {scope} }
            }
            if decision == AgentChatPermissionDecision::Pending {
                MotionSurface {
                    preset: PresencePreset::Fade,
                    class: "v-agent-chat__decision-actions",
                    Button {
                        variant: ButtonVariant::Secondary,
                        disabled,
                        onclick: move |_| {
                            if let Some(on_decision) = on_decision {
                                on_decision.call(AgentChatPermissionDecision::Denied);
                            }
                        },
                        "{deny_label}"
                    }
                    Button {
                        disabled,
                        onclick: move |_| {
                            if let Some(on_decision) = on_decision {
                                on_decision.call(AgentChatPermissionDecision::Allowed);
                            }
                        },
                        "{allow_label}"
                    }
                }
            } else {
                for key in [decision.as_str()] {
                    MotionSurface {
                        key: "{key}",
                        preset: PresencePreset::Fade,
                        class: "v-agent-chat__receipt",
                        role: "status",
                        r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                        if decision == AgentChatPermissionDecision::Allowed {
                            Icon { icon: icons::CHECK, style: "width:16px;height:16px" }
                            "Permission allowed once"
                        } else {
                            Icon { icon: icons::X, style: "width:16px;height:16px" }
                            "Permission denied"
                        }
                    }
                }
            }
        }
    }
}

/// Single-choice prompt built on [`Questionnaire`]; confirmation stays disabled until a valid
/// enabled option is selected.
#[component]
pub fn AgentChatOptions(
    /// Question legend shown above the radio options.
    #[props(into)]
    title: String,
    /// Available choices, some of which may be disabled.
    #[props(default)]
    options: Vec<AgentChatOption>,
    /// Currently selected option value.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    /// Called when the user chooses an option.
    on_value_change: Option<EventHandler<String>>,
    /// Called when the user confirms a valid enabled choice.
    on_confirm: Option<EventHandler<String>>,
    /// Disables the entire question and confirm button.
    #[props(default)]
    disabled: bool,
    /// Label on the confirmation button.
    #[props(into, default = "Continue".to_string())]
    confirm_label: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| next_id("agent-chat-options"));
    let title_id = format!("{id}-title");
    let current_value = value();
    let valid = is_valid_option(&options, current_value.as_deref());
    // Keep QuestionnaireOptions controlled even when `value` is None so declined changes cannot drift.
    let controlled_value = use_memo(move || Some(value().unwrap_or_default()));
    let options_for_confirm = options.clone();
    let group_name = use_memo(move || Some(id.clone()));
    let base = attributes!(div {
        class: "v-agent-chat__options",
        "data-slot": "agent-chat-options",
    });
    rsx! {
        Questionnaire { attributes: merge(vec![base, attributes]),
            QuestionnaireQuestion { disabled,
                legend { id: title_id.clone(), "{title}" }
                QuestionnaireOptions {
                    name: group_name,
                    value: controlled_value,
                    on_value_change: move |next: String| {
                        if let Some(on_value_change) = on_value_change {
                            on_value_change.call(next);
                        }
                    },
                    "aria-labelledby": &title_id,
                    for option in options {
                        {
                            let opt_value = option.value.clone();
                            let opt_disabled = disabled || option.disabled;
                            let opt_label = option.label.clone();
                            let opt_description = option.description.clone();
                            rsx! {
                                MotionSurface {
                                    key: "{opt_value}",
                                    preset: PresencePreset::Rise,
                                    r#as: move |slot: Slot| rsx! {
                                        QuestionnaireOption {
                                            value: opt_value.clone(),
                                            disabled: opt_disabled,
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    QuestionnaireOptionBody {
                                        b { "{opt_label}" }
                                        if let Some(desc) = opt_description {
                                            small { "{desc}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Button {
                disabled: disabled || !valid,
                onclick: move |_| {
                    let current = value.peek().clone();
                    if is_valid_option(&options_for_confirm, current.as_deref())
                        && let Some(selected) = current
                        && let Some(on_confirm) = on_confirm
                    {
                        on_confirm.call(selected);
                    }
                },
                "{confirm_label}"
            }
        }
    }
}

/// Ordered progress list summarizing pending, current, completed, and errored agent steps.
#[component]
pub fn AgentChatProgress(
    /// Steps displayed in order with their status marks and screen-reader status prefixes.
    #[props(default)]
    steps: Vec<AgentChatStep>,
    #[props(extends = GlobalAttributes, extends = ol)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(ol {
        class: "v-agent-chat__progress",
        "data-slot": "agent-chat-progress",
        aria_label: "Work progress",
    });
    rsx! {
        ol { ..merge(vec![base, attributes]),
            for (index, step) in steps.into_iter().enumerate() {
                MotionSurface {
                    key: "{step.id}",
                    preset: PresencePreset::Rise,
                    r#as: move |slot: Slot| rsx! { li { ..slot.attributes, {slot.children} } },
                    "data-state": step.status.as_str(),
                    "aria-current": (step.status == AgentChatStepStatus::Current).then_some("step"),
                    span { class: "v-agent-chat__step-mark", "aria-hidden": "true",
                        match step.status {
                            AgentChatStepStatus::Complete => rsx! {
                                Icon { icon: icons::CHECK, style: "width:13px;height:13px" }
                            },
                            AgentChatStepStatus::Error => rsx! {
                                Icon { icon: icons::X, style: "width:13px;height:13px" }
                            },
                            AgentChatStepStatus::Pending | AgentChatStepStatus::Current => rsx! {
                                "{index + 1}"
                            },
                        }
                    }
                    span {
                        span { class: "v-agent-chat__sr-only", "{step.status.as_str()}: " }
                        b { "{step.label}" }
                        if let Some(detail) = step.detail {
                            small { "{detail}" }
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
    fn author_initials_takes_first_two_words() {
        assert_eq!(author_initials("Cojeev"), "C");
        assert_eq!(author_initials("You"), "Y");
        assert_eq!(author_initials("Ada Lovelace"), "AL");
        assert_eq!(author_initials("Ada Byron Lovelace"), "AB");
        assert_eq!(author_initials("  Grace   Hopper "), "GH");
        assert_eq!(author_initials(""), "");
    }

    #[test]
    fn can_send_draft_checks_whitespace_attachments_status_disabled_and_utf16_limit() {
        assert!(!can_send_draft("  ", 0, AgentStatus::Idle, false, 100));
        assert!(can_send_draft("  ", 1, AgentStatus::Idle, false, 100));
        assert!(can_send_draft("hi", 0, AgentStatus::Idle, false, 100));
        assert!(!can_send_draft("hi", 1, AgentStatus::Thinking, false, 100));
        assert!(!can_send_draft("hi", 1, AgentStatus::Working, false, 100));
        assert!(can_send_draft("hi", 0, AgentStatus::NeedsInput, false, 100));
        assert!(!can_send_draft("hi", 0, AgentStatus::Idle, true, 100));
        // One emoji is 2 UTF-16 code units, matching JavaScript's `value.length <= maxLength`.
        assert!(can_send_draft("😀", 0, AgentStatus::Idle, false, 2));
        assert!(!can_send_draft("😀", 0, AgentStatus::Idle, false, 1));
    }

    #[test]
    fn is_valid_option_rejects_missing_and_disabled() {
        let options = vec![
            AgentChatOption {
                value: "brief".to_string(),
                label: "Brief".to_string(),
                description: None,
                disabled: false,
            },
            AgentChatOption {
                value: "full".to_string(),
                label: "Full".to_string(),
                description: None,
                disabled: true,
            },
        ];
        assert!(!is_valid_option(&options, None));
        assert!(!is_valid_option(&options, Some("full")));
        assert!(!is_valid_option(&options, Some("missing")));
        assert!(is_valid_option(&options, Some("brief")));
    }
}
