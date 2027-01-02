use super::EmbedConfig;
use ariadyne_ui::{
    Slot,
    theme::{ResolvedTheme, ThemeMode, paper_theme, resolve_theme, use_theme},
    ui::{self, Meta, Title, *},
};
use dioxus::prelude::*;

fn accordion_appearance(value: &str) -> AccordionAppearance {
    match value {
        "chapters" => AccordionAppearance::Chapters,
        "editorial" => AccordionAppearance::Editorial,
        _ => AccordionAppearance::Faq,
    }
}

fn activity_feed_variant(value: &str) -> ActivityFeedVariant {
    match value {
        "ledger" => ActivityFeedVariant::Ledger,
        "bursts" => ActivityFeedVariant::Bursts,
        _ => ActivityFeedVariant::Thread,
    }
}

fn agent_status(value: &str) -> AgentStatus {
    match value {
        "working" => AgentStatus::Working,
        "needs-input" => AgentStatus::NeedsInput,
        "error" => AgentStatus::Error,
        "complete" => AgentStatus::Complete,
        _ => AgentStatus::Thinking,
    }
}

fn agent_state_size(value: &str) -> AgentStateSize {
    match value {
        "sm" => AgentStateSize::Sm,
        "lg" => AgentStateSize::Lg,
        _ => AgentStateSize::Md,
    }
}

fn aspect_ratio_variant(value: &str) -> AspectRatioVariant {
    match value {
        "default" => AspectRatioVariant::Default,
        "yellow" => AspectRatioVariant::Yellow,
        "blue" => AspectRatioVariant::Blue,
        "olive" => AspectRatioVariant::Olive,
        _ => AspectRatioVariant::Pink,
    }
}

fn assembly_part_tone(value: &str) -> AssemblyPartTone {
    match value {
        "blue" => AssemblyPartTone::Blue,
        "olive" => AssemblyPartTone::Olive,
        "yellow" => AssemblyPartTone::Yellow,
        _ => AssemblyPartTone::Pink,
    }
}

fn avatar_variant(value: &str) -> AvatarVariant {
    match value {
        "square" => AvatarVariant::Square,
        "pink" => AvatarVariant::Pink,
        "yellow" => AvatarVariant::Yellow,
        "olive" => AvatarVariant::Olive,
        "blue" => AvatarVariant::Blue,
        "ink" => AvatarVariant::Ink,
        _ => AvatarVariant::Default,
    }
}

fn avatar_size(value: &str) -> AvatarSize {
    match value {
        "sm" => AvatarSize::Sm,
        "lg" => AvatarSize::Lg,
        _ => AvatarSize::Default,
    }
}

fn avatar_shape(value: &str) -> AvatarShape {
    match value {
        "rounded" => AvatarShape::Rounded,
        "pebble" => AvatarShape::Pebble,
        _ => AvatarShape::Circle,
    }
}

fn bento_variant(value: &str) -> BentoVariant {
    match value {
        "interlock" => BentoVariant::Interlock,
        _ => BentoVariant::Classic,
    }
}

fn bubble_content_variant(value: &str) -> BubbleContentVariant {
    match value {
        "me" => BubbleContentVariant::Me,
        "tail" => BubbleContentVariant::Tail,
        _ => BubbleContentVariant::Default,
    }
}

fn table_appearance(value: &str) -> TableAppearance {
    match value {
        "rich" => TableAppearance::Rich,
        "comparison" => TableAppearance::Comparison,
        _ => TableAppearance::Ledger,
    }
}

fn duration(value: &str) -> f64 {
    match value {
        "60" => 60.0,
        "900" => 900.0,
        "1500" => 1500.0,
        _ => 300.0,
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let wide = matches!(
        name,
        "accordion"
            | "activity-feed"
            | "agent-chat"
            | "agent-state"
            | "aspect-ratio"
            | "attachment"
            | "avatar"
            | "bento-builder"
            | "bento-grid"
            | "compact-dashboard"
            | "conversation-panel"
            | "data-table"
            | "focus-session"
            | "direction"
            | "bubble"
            | "invite-card"
    );
    let max_width = if matches!(
        name,
        "bento-builder"
            | "bento-grid"
            | "accordion"
            | "activity-feed"
            | "attachment"
            | "bubble"
            | "compact-dashboard"
            | "direction"
            | "focus-session"
            | "invite-card"
    ) {
        "100%"
    } else if matches!(name, "data-table" | "agent-chat" | "avatar") {
        "44rem"
    } else {
        "36rem"
    };
    let class = if wide {
        "embed-demo embed-demo--wide"
    } else {
        "embed-demo"
    };
    let demo = match name {
        "accordion" => {
            rsx! { AccordionDemo { appearance: accordion_appearance(&config.appearance) } }
        }
        "action-dock" => rsx! { ActionDockDemo {} },
        "activity-feed" => {
            rsx! { ActivityFeedDemo { variant: activity_feed_variant(&config.variant) } }
        }
        "agent-chat" => rsx! { AgentChatDemo {} },
        "agent-state" => {
            rsx! { AgentStateDemo { status: agent_status(&config.secondary), size: agent_state_size(&config.size) } }
        }
        "aspect-ratio" => {
            rsx! { AspectRatioDemo { variant: aspect_ratio_variant(&config.variant) } }
        }
        "assembly-part" => rsx! { AssemblyPartDemo { tone: assembly_part_tone(&config.tone) } },
        "attachment" => rsx! { AttachmentDemo {} },
        "avatar" => {
            rsx! { AvatarDemo { variant: avatar_variant(&config.variant), size: avatar_size(&config.size), shape: avatar_shape(&config.secondary), compact } }
        }
        "bento-builder" => {
            rsx! { BentoBuilderDemo { variant: bento_variant(&config.variant) } }
        }
        "bento-grid" => {
            rsx! { BentoGridDemo { variant: bento_variant(&config.variant), compact } }
        }
        "bubble" => rsx! { BubbleDemo { variant: bubble_content_variant(&config.variant) } },
        "compact-dashboard" => rsx! { CompactDashboardDemo {} },
        "conversation-panel" => rsx! { ConversationPanelDemo {} },
        "data-table" => rsx! { DataTableDemo { appearance: table_appearance(&config.appearance) } },
        "direction" => rsx! { DirectionDemo {} },
        "focus-session" => {
            let duration_seconds = duration(&config.secondary);
            rsx! { FocusSessionDemo { key: "{duration_seconds}", duration: duration_seconds } }
        }
        "invite-card" => rsx! { InviteCardDemo {} },
        _ => return rsx! {},
    };
    // Keep interactive demo state across config changes while honoring explicit resets via `revision`.
    let demo_key = format!("{name}-{compact}-{}", config.revision);
    rsx! {
        div {
            key: "{demo_key}",
            class: "{class}",
            style: "max-width:{max_width}",
            {demo}
        }
    }
}

struct AccordionChapter {
    id: &'static str,
    title: &'static str,
    subtitle: &'static str,
    detail: &'static str,
    icon: IconData,
    caption: &'static str,
    tag: &'static str,
    silhouette: SignatureShape,
}

const ACCORDION_CHAPTERS: &[AccordionChapter] = &[
    AccordionChapter {
        id: "local",
        title: "Where do my notes live?",
        subtitle: "A home for your own ideas",
        detail: "Keep your own data and choose where it belongs. These examples run locally in the page — no account, upload, or hidden sync.",
        icon: icons::BOOK_OPEN,
        caption: "Your notebook, your rules",
        tag: "01 / Ownership",
        silhouette: SignatureShape::CloverSoft,
    },
    AccordionChapter {
        id: "compose",
        title: "Can I compose the pieces?",
        subtitle: "Small parts, more possibilities",
        detail: "Each part is a Dioxus component. Add your content, state, and event handlers. Use a quiet list for quick answers, connected chapters for a guide, or a visual preview when the detail benefits from a little more room.",
        icon: icons::LAYERS,
        caption: "Build something of your own",
        tag: "02 / Composition",
        silhouette: SignatureShape::ScallopedSquare,
    },
    AccordionChapter {
        id: "keyboard",
        title: "Does it work with a keyboard?",
        subtitle: "A clear path through the details",
        detail: "Tab to a trigger, use the arrow keys to move, and press Enter or Space to open it. Focus stays with the summary, and hidden detail stays out of the keyboard path. Reduced motion reveals the same content immediately.",
        icon: icons::KEYBOARD,
        caption: "Every detail within reach",
        tag: "03 / Access",
        silhouette: SignatureShape::Petal7,
    },
];

#[component]
fn AccordionDemo(appearance: AccordionAppearance) -> Element {
    let mut engaged = use_signal(|| None::<&'static str>);
    let show_meta = appearance != AccordionAppearance::Faq;
    let show_preview = appearance == AccordionAppearance::Editorial;
    rsx! {
        Accordion { appearance, collapsible: true, default_value: "local",
            for (index , chapter) in ACCORDION_CHAPTERS.iter().enumerate() {
                AccordionItem {
                    key: "{chapter.id}",
                    value: chapter.id,
                    onpointerenter: move |_| engaged.set(Some(chapter.id)),
                    onpointerleave: move |_| {
                        if *engaged.peek() == Some(chapter.id) {
                            engaged.set(None);
                        }
                    },
                    onfocusin: move |_| engaged.set(Some(chapter.id)),
                    onfocusout: move |_| {
                        if *engaged.peek() == Some(chapter.id) {
                            engaged.set(None);
                        }
                    },
                    AccordionTrigger {
                        if show_meta {
                            span { class: "v-acc__index", "aria-hidden": "true",
                                "{index + 1:02}"
                            }
                        }
                        span { class: "v-acc__summary",
                            span { "{chapter.title}" }
                            if show_meta {
                                small { "{chapter.subtitle}" }
                            }
                        }
                    }
                    AccordionContent {
                        if show_preview {
                            div { class: "v-acc__preview", "aria-hidden": "true",
                                ShapeMorph {
                                    class: "v-acc__preview-echo",
                                    name: chapter.silhouette,
                                    variant: ShapeMorphVariant::Outline,
                                }
                                ShapeMorph {
                                    class: "v-acc__preview-shape",
                                    name: if engaged() == Some(chapter.id) {
                                        chapter.silhouette
                                    } else {
                                        SignatureShape::Cushion
                                    },
                                }
                                span { class: "v-acc__preview-letter",
                                    if index == 0 {
                                        "Aa"
                                    } else {
                                        Icon { icon: chapter.icon, feedback: false }
                                    }
                                }
                                span { class: "v-acc__preview-caption",
                                    "{chapter.caption}"
                                }
                            }
                        }
                        div { class: "v-acc__detail",
                            if show_meta {
                                span { class: "v-acc__eyebrow", "{chapter.tag}" }
                            }
                            p { "{chapter.detail}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ActionDockDemo() -> Element {
    let mut assembled = use_signal(|| true);
    rsx! {
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| assembled.toggle(), if assembled() { "Scatter" } else { "Assemble" } }
        }
        ActionDock { assembled: assembled() }
    }
}

fn activity_seed_entries() -> Vec<ActivityEntry> {
    vec![
        ActivityEntry {
            description: Some(
                "The welcome screen should make the next action feel obvious.".to_owned(),
            ),
            actor: Some(ActivityActor::new("Mira Shah")),
            group: Some("8 September".to_owned()),
            timestamp: Some("10:42".to_owned()),
            date_time: Some("2026-09-08T10:42:00+05:30".to_owned()),
            badge: Some(ActivityBadge::new("Note").with_variant(BadgeVariant::YellowSoft)),
            ..ActivityEntry::new("note", "Added a useful detail")
        },
        ActivityEntry {
            description: Some("The flow reads clearly now, right to the last screen.".to_owned()),
            actor: Some(ActivityActor::new("Mira Shah")),
            group: Some("8 September".to_owned()),
            timestamp: Some("10:31".to_owned()),
            date_time: Some("2026-09-08T10:31:00+05:30".to_owned()),
            ..ActivityEntry::new("review", "Gave the final step more room")
        },
        ActivityEntry {
            description: Some("A small beginning, ready for a fresh pair of eyes.".to_owned()),
            actor: Some(ActivityActor::new("Arun Rao")),
            group: Some("7 September".to_owned()),
            timestamp: Some("16:30".to_owned()),
            date_time: Some("2026-09-07T16:30:00+05:30".to_owned()),
            badge: Some(ActivityBadge::new("Draft").with_variant(BadgeVariant::OliveSoft)),
            ..ActivityEntry::new("draft", "Saved the opening draft")
        },
        ActivityEntry {
            description: Some(
                "Audience, tone, and the three things this page needs to do.".to_owned(),
            ),
            group: Some("7 September".to_owned()),
            timestamp: Some("16:12".to_owned()),
            date_time: Some("2026-09-07T16:12:00+05:30".to_owned()),
            ..ActivityEntry::new("brief", "Collected the starting notes")
        },
    ]
}

fn activity_feed_variant_str(variant: ActivityFeedVariant) -> &'static str {
    match variant {
        ActivityFeedVariant::Thread => "thread",
        ActivityFeedVariant::Ledger => "ledger",
        ActivityFeedVariant::Bursts => "bursts",
    }
}

#[component]
fn ActivityFeedDemo(variant: ActivityFeedVariant) -> Element {
    let mut look = use_signal(move || variant);
    let mut last_variant = use_hook(|| CopyValue::new(variant));
    use_effect(use_reactive(&variant, move |next_variant| {
        if next_variant != *last_variant.peek() {
            last_variant.set(next_variant);
            ariadyne_ui::hooks::set_if_changed(look, next_variant);
        }
    }));
    let mut entries = use_signal(activity_seed_entries);
    let mut added = use_signal(|| false);
    let mut undone = use_signal(|| None::<(usize, ActivityEntry)>);
    let mut pending_focus = use_signal(|| None::<bool>);
    #[cfg(target_arch = "wasm32")]
    let mut root_el = use_signal(|| None::<web_sys::HtmlElement>);

    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let Some(want_redo) = pending_focus() else {
            return;
        };
        let Some(root) = root_el() else {
            return;
        };
        let selector = if want_redo {
            "[data-activity-redo]"
        } else {
            "[data-activity-undo]"
        };
        if let Ok(Some(node)) = root.query_selector(selector) {
            use wasm_bindgen::JsCast;
            if let Ok(el) = node.dyn_into::<web_sys::HtmlElement>() {
                let _ = el.focus();
                pending_focus.set(None);
            }
        }
    });

    let shown: Vec<ActivityEntry> = entries
        .read()
        .iter()
        .cloned()
        .map(|mut entry| {
            if entry.id == "brief" {
                entry.content = Some(rsx! {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        style: "justify-self:start;min-height:44px",
                        "data-activity-undo": "",
                        onclick: move |_| {
                            let removed = {
                                let mut list = entries.write();
                                list.iter()
                                    .position(|item| item.id == "brief")
                                    .map(|index| (index, list.remove(index)))
                            };
                            if let Some((index, mut entry)) = removed {
                                entry.content = None;
                                pending_focus.set(Some(true));
                                undone.set(Some((index, entry)));
                            }
                        },
                        "Undo"
                    }
                });
            }
            entry
        })
        .collect();

    let undone_title = undone.read().as_ref().map(|(_, entry)| entry.title.clone());

    rsx! {
        div {
            class: "v-activity-example",
            onmounted: move |_event: MountedEvent| {
                #[cfg(target_arch = "wasm32")]
                {
                    use wasm_bindgen::JsCast;
                    let el = _event
                        .data()
                        .downcast::<web_sys::Element>()
                        .and_then(|e| e.clone().dyn_into::<web_sys::HtmlElement>().ok());
                    root_el.set(el);
                }
            },
            ToggleGroup {
                mode: ToggleGroupMode::Single,
                value: Some(activity_feed_variant_str(look()).to_owned()),
                aria_label: "Look",
                on_value_change: move |next: Option<String>| {
                    if let Some(value) = next {
                        look.set(activity_feed_variant(&value));
                    }
                },
                ToggleGroupItem { value: "thread", "Thread" }
                ToggleGroupItem { value: "ledger", "Ledger" }
                ToggleGroupItem { value: "bursts", "Bursts" }
            }
            ActivityFeed {
                title: "A little closer".to_owned(),
                description: "Example activity from a shared project.".to_owned(),
                entries: shown,
                variant: look(),
                initial_visible: 2,
                page_size: 2,
            }
            if let Some(title) = undone_title {
                div {
                    role: "status",
                    style: "display:flex;flex-wrap:wrap;align-items:center;gap:12px",
                    ui::Meta { "Undone · {title}" }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        style: "min-height:44px",
                        "data-activity-redo": "",
                        onclick: move |_| {
                            let restored = undone.write().take();
                            if let Some((index, entry)) = restored {
                                pending_focus.set(Some(false));
                                let mut list = entries.write();
                                let at = index.min(list.len());
                                list.insert(at, entry);
                            }
                        },
                        "Redo"
                    }
                }
            }
            div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:12px",
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    style: "min-height:44px",
                    disabled: added(),
                    onclick: move |_| {
                        if *added.peek() {
                            return;
                        }
                        entries.write().insert(
                            0,
                            ActivityEntry {
                                description: Some(
                                    "This entry was added by the button in this preview.".to_owned(),
                                ),
                                actor: Some(ActivityActor::new("You")),
                                group: Some("In this preview".to_owned()),
                                timestamp: Some("Just now".to_owned()),
                                badge: Some(
                                    ActivityBadge::new("Local").with_variant(BadgeVariant::BlueSoft),
                                ),
                                ..ActivityEntry::new("local-note", "Added an example update")
                            },
                        );
                        added.set(true);
                    },
                    if added() { "Example added" } else { "Add an example update" }
                }
                ui::Meta { "Changes stay in this preview." }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
enum AgentChatPhase {
    Idle,
    Thinking,
    Permission,
    Options,
    Working,
    Complete,
    Denied,
    Stopped,
    Error,
}

impl AgentChatPhase {
    const fn is_active(self) -> bool {
        matches!(
            self,
            Self::Thinking | Self::Permission | Self::Options | Self::Working
        )
    }

    const fn status(self) -> AgentStatus {
        match self {
            Self::Thinking => AgentStatus::Thinking,
            Self::Working => AgentStatus::Working,
            Self::Permission | Self::Options => AgentStatus::NeedsInput,
            Self::Complete | Self::Denied => AgentStatus::Complete,
            Self::Error => AgentStatus::Error,
            Self::Idle | Self::Stopped => AgentStatus::Idle,
        }
    }

    fn status_label(self) -> Option<String> {
        match self {
            Self::Stopped => Some("Stopped".to_owned()),
            Self::Denied => Some("Permission denied".to_owned()),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ChatEntry {
    id: u64,
    from: AgentChatMessageFrom,
    text: String,
}

#[cfg(target_arch = "wasm32")]
struct TimeoutGuard {
    id: i32,
    _callback: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for TimeoutGuard {
    fn drop(&mut self) {
        if let Some(window) = web_sys::window() {
            window.clear_timeout_with_handle(self.id);
        }
    }
}

#[component]
fn AgentChatDemo() -> Element {
    let mut phase = use_signal(|| AgentChatPhase::Idle);
    let mut draft = use_signal(String::new);
    let mut messages = use_signal(Vec::<ChatEntry>::new);
    let mut attachments = use_signal(Vec::<AgentChatAttachment>::new);
    let mut scope = use_signal(Vec::<String>::new);
    let mut format = use_signal(|| "brief".to_owned());
    let mut last_prompt = use_signal(String::new);
    let mut fail_this_run = use_signal(|| false);
    let mut permission = use_signal(|| AgentChatPermissionDecision::Pending);
    let mut sequence = use_signal(|| 0_u64);
    let mut run_gen = use_signal(|| 0_u64);

    let push_message = use_callback(move |(from, text): (AgentChatMessageFrom, String)| {
        let next_id = sequence.peek().wrapping_add(1);
        sequence.set(next_id);
        messages.write().push(ChatEntry {
            id: next_id,
            from,
            text,
        });
    });

    #[cfg(target_arch = "wasm32")]
    let mut timer = use_hook(|| CopyValue::new(None::<TimeoutGuard>));
    #[cfg(target_arch = "wasm32")]
    use_drop(move || {
        let _ = timer.try_write().map(|mut slot| *slot = None);
    });
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let current = phase();
        let expected_gen = *run_gen.peek();
        let should_fail = *fail_this_run.peek();
        let chosen_format = format.peek().clone();
        timer.set(None);
        let delay_ms = match current {
            AgentChatPhase::Thinking => Some(1_400),
            AgentChatPhase::Working => Some(1_800),
            _ => None,
        };
        if let Some(ms) = delay_ms
            && let Some(window) = web_sys::window()
        {
            use wasm_bindgen::JsCast;
            let callback = wasm_bindgen::closure::Closure::once(move || {
                if *run_gen.peek() != expected_gen {
                    return;
                }
                match current {
                    AgentChatPhase::Thinking => {
                        let _ = phase
                            .try_write()
                            .map(|mut p| *p = AgentChatPhase::Permission);
                    }
                    AgentChatPhase::Working => {
                        if should_fail {
                            let _ = phase.try_write().map(|mut p| *p = AgentChatPhase::Error);
                            return;
                        }
                        let text = if chosen_format == "brief" {
                            "Your sample brief is ready.\n\n• Keep the next action small and specific.\n• Collect the decisions in one place.\n• Leave a clear point to pick up tomorrow.\n\nThis is a local demonstration; no files were read or changed."
                        } else {
                            "Your sample plan is ready.\n\n1. Gather context\nBring the relevant notes into one view and mark any open questions.\n\n2. Choose the next action\nTurn the most useful idea into a small, reviewable step.\n\n3. Keep a trail\nWrite down the result and where to continue next time.\n\nThis is a local demonstration; no files were read or changed."
                        };
                        push_message.call((AgentChatMessageFrom::Agent, text.to_owned()));
                        let _ = phase.try_write().map(|mut p| *p = AgentChatPhase::Complete);
                    }
                    _ => {}
                }
            });
            if let Ok(id) = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                callback.as_ref().unchecked_ref(),
                ms,
            ) {
                timer.set(Some(TimeoutGuard {
                    id,
                    _callback: callback,
                }));
            }
        }
    });

    let start = use_callback(move |(raw_prompt, fail): (String, bool)| {
        let current_attachments = attachments.peek().clone();
        if phase.peek().is_active()
            || (raw_prompt.trim().is_empty() && current_attachments.is_empty())
        {
            return;
        }
        let prompt = if raw_prompt.trim().is_empty() {
            "Use these attachments to make a short brief.".to_owned()
        } else {
            raw_prompt.trim().to_owned()
        };
        let mut lines = vec![prompt.clone()];
        lines.extend(
            current_attachments
                .iter()
                .map(|file| format!("Attached: {}", file.name)),
        );
        last_prompt.set(prompt);
        scope.set(
            current_attachments
                .into_iter()
                .map(|file| file.name)
                .collect(),
        );
        push_message.call((AgentChatMessageFrom::User, lines.join("\n")));
        draft.set(String::new());
        attachments.set(Vec::new());
        permission.set(AgentChatPermissionDecision::Pending);
        fail_this_run.set(fail);
        let next_gen = run_gen.peek().wrapping_add(1);
        run_gen.set(next_gen);
        phase.set(AgentChatPhase::Thinking);
    });

    let stop = use_callback(move |()| {
        let next_gen = run_gen.peek().wrapping_add(1);
        run_gen.set(next_gen);
        phase.set(AgentChatPhase::Stopped);
        push_message.call((
            AgentChatMessageFrom::Agent,
            "Stopped. This demo did not read or change any files. Your conversation is still here when you are ready.".to_owned(),
        ));
    });

    let reset = use_callback(move |()| {
        let next_gen = run_gen.peek().wrapping_add(1);
        run_gen.set(next_gen);
        phase.set(AgentChatPhase::Idle);
        draft.set(String::new());
        messages.set(Vec::new());
        attachments.set(Vec::new());
        scope.set(Vec::new());
        permission.set(AgentChatPermissionDecision::Pending);
        fail_this_run.set(false);
        format.set("brief".to_owned());
    });

    let retry = use_callback(move |()| {
        fail_this_run.set(false);
        permission.set(AgentChatPermissionDecision::Pending);
        let next_gen = run_gen.peek().wrapping_add(1);
        run_gen.set(next_gen);
        phase.set(AgentChatPhase::Thinking);
        let prompt = last_prompt.peek().clone();
        push_message.call((AgentChatMessageFrom::Agent, format!("Retrying: {prompt}")));
    });

    let current_phase = phase();
    let status = current_phase.status();
    let active = current_phase.is_active();
    let is_empty = messages.read().is_empty();
    let is_decision = matches!(
        current_phase,
        AgentChatPhase::Permission | AgentChatPhase::Options
    );
    let is_options = current_phase == AgentChatPhase::Options;
    let is_complete = current_phase == AgentChatPhase::Complete;
    let scope_text = {
        let names = scope.read();
        if names.is_empty() {
            "Sample context: working-notes.md".to_owned()
        } else {
            names.join(" · ")
        }
    };
    let workflow_copy = match current_phase {
        AgentChatPhase::Thinking => "I’m putting a small plan together. You can stop at any point.",
        AgentChatPhase::Permission => "A little context would help. You decide what I can use.",
        AgentChatPhase::Options => "How would you like the result?",
        AgentChatPhase::Error => {
            "The simulated run was interrupted. Retry will replay this request."
        }
        _ => "I’m shaping the sample result into something useful.",
    };
    let steps = vec![
        AgentChatStep {
            id: "understand".to_owned(),
            label: "Understand the request".to_owned(),
            detail: None,
            status: if current_phase == AgentChatPhase::Thinking {
                AgentChatStepStatus::Current
            } else {
                AgentChatStepStatus::Complete
            },
        },
        AgentChatStep {
            id: "consent".to_owned(),
            label: "Check with you".to_owned(),
            detail: match current_phase {
                AgentChatPhase::Permission => Some("Waiting for permission".to_owned()),
                AgentChatPhase::Options => Some("Choose an output format".to_owned()),
                _ => None,
            },
            status: match current_phase {
                AgentChatPhase::Thinking => AgentChatStepStatus::Pending,
                AgentChatPhase::Permission | AgentChatPhase::Options => {
                    AgentChatStepStatus::Current
                }
                _ => AgentChatStepStatus::Complete,
            },
        },
        AgentChatStep {
            id: "make".to_owned(),
            label: "Prepare a sample result".to_owned(),
            detail: None,
            status: match current_phase {
                AgentChatPhase::Working => AgentChatStepStatus::Current,
                AgentChatPhase::Error => AgentChatStepStatus::Error,
                _ => AgentChatStepStatus::Pending,
            },
        },
    ];
    let format_options = vec![
        AgentChatOption {
            value: "brief".to_owned(),
            label: "A short brief".to_owned(),
            description: Some("Three useful points to move forward.".to_owned()),
            disabled: false,
        },
        AgentChatOption {
            value: "plan".to_owned(),
            label: "A thoughtful plan".to_owned(),
            description: Some("A few steps, with a little more context.".to_owned()),
            disabled: false,
        },
    ];
    let error_banner: Option<Element> = (current_phase == AgentChatPhase::Error)
        .then(|| rsx! { "Demo interruption. Your request is saved; retry to continue." });
    let on_retry = (current_phase == AgentChatPhase::Error).then_some(retry);

    rsx! {
        div { class: "v-agent-chat-demo",
            div { class: "v-agent-chat-demo__tools",
                p { "Interactive demo · runs locally" }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    style: "min-height:44px",
                    disabled: active,
                    onclick: move |_| {
                        start.call(("Create a brief, then show me the retry state.".to_owned(), true));
                    },
                    "Try an error"
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    style: "min-height:44px",
                    aria_label: "Reset demo",
                    onclick: move |_| reset.call(()),
                    Icon { icon: icons::ROTATE_CCW, size: IconSize::Sm }
                    "Reset"
                }
            }
            AgentChat {
                AgentChatHeader {
                    title: rsx! { "A little room to think" },
                    description: rsx! { "Cojeev · your working companion" },
                    status,
                    status_label: current_phase.status_label(),
                }
                AgentChatThread {
                    MotionPresence { present: is_empty,
                        MotionSurface {
                            preset: PresencePreset::Fade,
                            class: "v-agent-chat-demo__welcome",
                            p { "Bring a half-formed thought. Try a conversation, make a choice, and explore how a permission request feels." }
                            div { class: "v-agent-chat-demo__suggestions",
                                for prompt in [
                                    "Turn my notes into a clear next step",
                                    "Help me make room for a new idea",
                                ] {
                                    Button {
                                        key: "{prompt}",
                                        variant: ButtonVariant::Secondary,
                                        onclick: move |_| start.call((prompt.to_owned(), false)),
                                        "{prompt}"
                                        Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                    }
                                }
                            }
                        }
                    }
                    for entry in messages.read().iter() {
                        AgentChatMessage {
                            key: "{entry.id}",
                            from: entry.from,
                            author: if entry.from == AgentChatMessageFrom::User { "You" } else { "Cojeev" },
                            p { "{entry.text}" }
                        }
                    }
                    if active || current_phase == AgentChatPhase::Error {
                        AgentChatMessage {
                            meta: rsx! { "Demo workflow" },
                            p { "{workflow_copy}" }
                            AgentChatProgress { steps }
                            MotionPresence { present: is_decision,
                                MotionSurface {
                                    preset: PresencePreset::Rise,
                                    class: "v-agent-chat-demo__decision",
                                    div {
                                        tabindex: "-1",
                                        style: "outline:none",
                                        onmounted: move |_event: MountedEvent| {
                                            #[cfg(target_arch = "wasm32")]
                                            {
                                                use wasm_bindgen::JsCast;
                                                if let Some(el) = _event
                                                    .data()
                                                    .downcast::<web_sys::Element>()
                                                    .and_then(|e| {
                                                        e.clone()
                                                            .dyn_into::<web_sys::HtmlElement>()
                                                            .ok()
                                                    })
                                                {
                                                    let _ = el.focus();
                                                }
                                            }
                                        },
                                        AgentChatPermission {
                                            title: rsx! { "Use the selected context?" },
                                            description: rsx! { "In a connected app, this would grant access to only the files listed below. This demo does not read them." },
                                            scope: rsx! { "{scope_text}" },
                                            decision: permission(),
                                            on_decision: move |choice| {
                                                permission.set(choice);
                                                if choice == AgentChatPermissionDecision::Allowed {
                                                    phase.set(AgentChatPhase::Options);
                                                } else {
                                                    let next_gen = run_gen.peek().wrapping_add(1);
                                                    run_gen.set(next_gen);
                                                    phase.set(AgentChatPhase::Denied);
                                                    push_message.call((
                                                        AgentChatMessageFrom::Agent,
                                                        "Permission denied. I did not use the selected context. You can send another request whenever you like.".to_owned(),
                                                    ));
                                                }
                                            },
                                        }
                                        MotionPresence { present: is_options,
                                            MotionSurface {
                                                preset: PresencePreset::Rise,
                                                style: "margin-top:20px",
                                                AgentChatOptions {
                                                    title: "Choose the shape of the answer",
                                                    options: format_options,
                                                    value: Some(format()),
                                                    on_value_change: move |next: Option<String>| {
                                                        if let Some(value) = next {
                                                            format.set(value);
                                                        }
                                                    },
                                                    on_confirm: move |_| {
                                                        let next_gen =
                                                            run_gen.peek().wrapping_add(1);
                                                        run_gen.set(next_gen);
                                                        phase.set(AgentChatPhase::Working);
                                                    },
                                                }
                                            }
                                        }
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            style: "margin-top:8px;min-height:44px",
                                            onclick: move |_| stop.call(()),
                                            "Cancel request"
                                        }
                                    }
                                }
                            }
                        }
                    }
                    MotionPresence { present: is_complete,
                        MotionSurface {
                            preset: PresencePreset::Scale,
                            r#as: move |slot: Slot| rsx! {
                                AgentState {
                                    size: AgentStateSize::Sm,
                                    status: AgentStatus::Complete,
                                    label: "Ready to review",
                                    description: "Your sample result is above.",
                                    attributes: slot.attributes,
                                }
                            },
                            children: rsx! {},
                        }
                    }
                }
                AgentChatComposer {
                    value: draft,
                    on_value_change: move |next| draft.set(next),
                    on_send: move |_| {
                        let text = draft.peek().clone();
                        start.call((text, false));
                    },
                    status,
                    disabled: is_decision,
                    on_stop: move |_| stop.call(()),
                    attachments,
                    on_attach: move |files: Vec<DropzoneFile>| {
                        let mut list = attachments.write();
                        for file in files {
                            let next_id = sequence.peek().wrapping_add(1);
                            sequence.set(next_id);
                            let kb = file.size.div_ceil(1024).max(1);
                            list.push(AgentChatAttachment {
                                id: next_id.to_string(),
                                name: file.name,
                                r#type: None,
                                detail: Some(format!("{kb} KB · stays on this device")),
                            });
                        }
                    },
                    on_remove_attachment: move |id: String| {
                        attachments.write().retain(|file| file.id != id);
                    },
                    error: error_banner,
                    on_retry,
                    hint: rsx! { "Interactive demo · no AI connection, uploads, or file changes" },
                }
            }
        }
    }
}

fn agent_status_description(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "A little space for your next idea.",
        AgentStatus::Thinking => "Connecting the useful pieces.",
        AgentStatus::Working => "Taking the next step, with you in control.",
        AgentStatus::NeedsInput => "One choice before we continue.",
        AgentStatus::Complete => "Everything is ready to review.",
        AgentStatus::Error => "Something interrupted this step. You can try again.",
    }
}

fn agent_status_button_label(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Idle",
        AgentStatus::Thinking => "Thinking",
        AgentStatus::Working => "Working",
        AgentStatus::NeedsInput => "Your decision",
        AgentStatus::Complete => "Complete",
        AgentStatus::Error => "Error",
    }
}

#[component]
fn AgentStateDemo(status: AgentStatus, size: AgentStateSize) -> Element {
    let mut current_status = use_signal(move || status);
    let mut last_status = use_hook(|| CopyValue::new(status));
    use_effect(use_reactive(&status, move |next_status| {
        if next_status != *last_status.peek() {
            last_status.set(next_status);
            ariadyne_ui::hooks::set_if_changed(current_status, next_status);
        }
    }));
    let active = current_status();
    rsx! {
        div { class: "v-agent-state-demo",
            AgentState {
                status: active,
                size,
                description: agent_status_description(active),
            }
            div {
                class: "v-agent-state-demo__controls",
                role: "group",
                aria_label: "Preview agent state",
                for &state in AgentStatus::ALL {
                    Button {
                        key: "{state.as_str()}",
                        size: ButtonSize::Sm,
                        variant: if state == active { ButtonVariant::Default } else { ButtonVariant::Secondary },
                        style: "min-height:44px",
                        aria_pressed: if state == active { "true" } else { "false" },
                        onclick: move |_| current_status.set(state),
                        "{agent_status_button_label(state)}"
                    }
                }
            }
            p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                "Interactive demo · Select a state to explore its movement."
            }
        }
    }
}

#[component]
fn AspectRatioDemo(variant: AspectRatioVariant) -> Element {
    let mut square = use_signal(|| false);
    rsx! {
        AspectRatio { variant: variant, ratio: if square() { 1.0 } else { 16.0 / 9.0 },
            div { style: "display:grid;place-items:center;height:100%;font-family:var(--font-display);font-size:var(--fs-title)", if square() { "1 : 1" } else { "16 : 9" } }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| square.toggle(), if square() { "Use 16:9" } else { "Use 1:1" } }
        }
    }
}

#[component]
fn AssemblyPartDemo(tone: AssemblyPartTone) -> Element {
    let mut wide = use_signal(|| false);
    let mut presses = use_signal(|| 0);
    let mut settled = use_signal(|| false);
    let count = presses();
    rsx! {
        div { style: "width:100%;max-width:360px",
            style {
                "[data-assembly-part='example-button'][data-assembly-released='false']:focus-visible > .v-assembly-content {{ outline: 2px solid currentColor; outline-offset: 4px; }}"
            }
            Button { variant: ButtonVariant::Secondary, onclick: move |_| { settled.set(false); wide.toggle(); }, "Reshape the same button" }
            div { style: "position:relative;height:150px",
                AssemblyPart {
                    identity: "example-button",
                    tone,
                    rect: if wide() { AssemblyRect::new(12.0, 24.0, 212.0, 56.0) } else { AssemblyRect::new(12.0, 24.0, 88.0, 88.0).with_rotate(-12.0) },
                    contour: if wide() { AssemblyContour::Rounded } else { AssemblyContour::Shape(SignatureShape::CloverSoft) },
                    release: wide() && settled(),
                    interactive: settled(),
                    on_rest: move |_| settled.set(true),
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            variant: ButtonVariant::Accent,
                            aria_label: "Press count: {count}",
                            onclick: move |_| presses += 1,
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    },
                    span { class: "v-assembly-content", style: "display:grid;justify-items:center",
                        Icon { icon: icons::STAR }
                        "{count}"
                    }
                }
            }
        }
    }
}

#[component]
fn AttachmentDemo() -> Element {
    let mut present = use_signal(|| true);
    let mut restore_focus = use_signal(|| false);
    let focus_after_action = move |event: MountedEvent| async move {
        if *restore_focus.peek() {
            restore_focus.set(false);
            let _ = event.data().set_focus(true).await;
        }
    };
    rsx! {
        div { style: "width:100%;text-align:start",
            if present() {
                Attachment {
                    AttachmentType { "TXT" }
                    AttachmentName { "weekly-notes.txt" AttachmentMeta { "Local example · plain text" } }
                    AttachmentActions {
                        a {
                            class: "v-ibtn",
                            "data-slot": "attachment-action",
                            href: "data:text/plain;charset=utf-8,A%20little%20room%20to%20think.%0AThree%20ideas%20for%20the%20week%3A%20read%2C%20walk%2C%20make.",
                            download: "weekly-notes.txt",
                            aria_label: "Download weekly notes",
                            Icon { icon: icons::DOWNLOAD }
                        }
                        AttachmentAction {
                            aria_label: "Remove attachment",
                            attributes: vec![dioxus::html::events::onmounted(focus_after_action)],
                            onclick: move |_| { restore_focus.set(true); present.set(false); },
                            Icon { icon: icons::X }
                        }
                    }
                }
            } else {
                Button {
                    attributes: vec![dioxus::html::events::onmounted(focus_after_action)],
                    onclick: move |_| { restore_focus.set(true); present.set(true); },
                    "Restore attachment"
                }
            }
        }
    }
}

const AVATAR_PEOPLE: [(&str, &str); 4] = [
    ("Mira Sen", "Design"),
    ("Dev Patel", "Engineering"),
    ("Ira Shah", "Research"),
    ("Noor Ali", "Writing"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AvatarLayout {
    Portrait,
    Identity,
    Participants,
}

impl AvatarLayout {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Portrait => "portrait",
            Self::Identity => "identity",
            Self::Participants => "participants",
        }
    }

    fn from_str(value: &str) -> Self {
        match value {
            "identity" => Self::Identity,
            "participants" => Self::Participants,
            _ => Self::Portrait,
        }
    }
}

fn avatar_initials(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if letters.is_empty() {
        "?".to_owned()
    } else {
        letters
    }
}

fn encode_svg_component(input: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut out = String::with_capacity(input.len() + 64);
    for &byte in input.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    out
}

fn theme_token_value(resolved: &ResolvedTheme, primary: &str, fallback: &str) -> String {
    resolved
        .token(primary)
        .or_else(|| resolved.token(fallback))
        .unwrap_or("currentColor")
        .to_owned()
}

fn portrait_data_uri(resolved: &ResolvedTheme, index: usize) -> String {
    let blue = theme_token_value(resolved, "--v-blue", "--v-ink");
    let pink = theme_token_value(resolved, "--v-pink", "--v-ink");
    let olive = theme_token_value(resolved, "--v-olive", "--v-ink");
    let yellow = theme_token_value(resolved, "--v-yellow", "--v-ink");
    let ink = theme_token_value(resolved, "--v-ink", "--v-text");
    let paper = theme_token_value(resolved, "--v-paper", "--v-canvas");
    let inset = theme_token_value(resolved, "--v-inset", "--v-beige");
    let canvas = theme_token_value(resolved, "--v-canvas", "--v-paper");
    let (bg, wave, bloom) = match index % 3 {
        0 => (
            resolved.token("--v-pink-soft").unwrap_or(&paper),
            &blue,
            &pink,
        ),
        1 => (
            resolved.token("--v-olive-soft").unwrap_or(&canvas),
            &yellow,
            &blue,
        ),
        _ => (
            resolved.token("--v-blue-soft").unwrap_or(&inset),
            &pink,
            &olive,
        ),
    };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="160" viewBox="0 0 160 160"><rect width="160" height="160" fill="{bg}"/><path d="M-20 166C4 60 73 154 181 40L180 180Z" fill="{wave}"/><path d="M34 90C0 59 49 27 85 42C102 8 140 33 127 76C165 92 141 144 105 123C77 164 30 139 34 90Z" fill="{bloom}"/><path d="M43 113C67 75 102 101 121 60" fill="none" stroke="{ink}" stroke-width="2"/><circle cx="52" cy="48" r="6" fill="{ink}"/></svg>"#
    );
    format!("data:image/svg+xml,{}", encode_svg_component(&svg))
}

#[allow(clippy::too_many_arguments)]
fn render_demo_avatar(
    person: &str,
    src: Option<String>,
    show_image: bool,
    variant: AvatarVariant,
    size: AvatarSize,
    shape: AvatarShape,
    small: bool,
) -> Element {
    let resolved_size = if small { AvatarSize::Default } else { size };
    let class =
        (!small && size == AvatarSize::Default).then_some("v-identity-example__avatar-medium");
    rsx! {
        Avatar {
            variant,
            shape,
            size: resolved_size,
            class,
            role: "img",
            aria_label: person,
            if let Some(src) = src.filter(|_| show_image) {
                AvatarImage { src, alt: "" }
            }
            AvatarFallback { "{avatar_initials(person)}" }
        }
    }
}

#[component]
fn AvatarDemo(
    variant: AvatarVariant,
    size: AvatarSize,
    shape: AvatarShape,
    compact: bool,
) -> Element {
    let mut layout = use_signal(|| AvatarLayout::Portrait);
    let mut name = use_signal(|| "Mira Sen".to_owned());
    let mut art = use_signal(|| 0_usize);
    let mut show_image = use_signal(|| true);
    let mut expanded = use_signal(|| false);
    let mut profile = use_signal(|| false);

    let resolved = use_theme()
        .map(|ctx| (ctx.resolved)())
        .or_else(|| resolve_theme(&paper_theme(), ThemeMode::Light, 60.0).ok());

    let current_layout = if compact {
        AvatarLayout::Portrait
    } else {
        layout()
    };
    let current_name = name();
    let display_name = if current_name.is_empty() {
        "Your name".to_owned()
    } else {
        current_name.clone()
    };
    let profile_name = if current_name.is_empty() {
        "this member".to_owned()
    } else {
        current_name.clone()
    };
    let participants_lead = if current_name.is_empty() {
        "You".to_owned()
    } else {
        current_name.clone()
    };
    let art_index = art();
    let portrait_for = |offset: usize| {
        resolved
            .as_ref()
            .map(|theme| portrait_data_uri(theme, art_index + offset))
    };
    let edit_placement = if size == AvatarSize::Sm {
        "beside"
    } else {
        "badge"
    };
    let roster: Vec<(String, &'static str)> = AVATAR_PEOPLE
        .iter()
        .enumerate()
        .map(|(index, (person, role))| {
            let label = if index == 0 {
                current_name.clone()
            } else {
                (*person).to_owned()
            };
            (label, *role)
        })
        .collect();
    let editable = rsx! {
        AvatarWrapper { "data-edit-placement": edit_placement,
            {render_demo_avatar(&current_name, portrait_for(0), show_image(), variant, size, shape, false)}
            AvatarEdit {
                aria_label: "Change artwork",
                onclick: move |_| {
                    art.set(art().wrapping_add(1));
                    show_image.set(true);
                },
                Icon { icon: icons::REFRESH }
            }
        }
    };
    let copy = rsx! {
        div { class: "v-identity-example__copy",
            span { class: "v-identity-example__eyebrow", "Studio member · Design" }
            strong { class: "v-identity-example__name", "{display_name}" }
            p { "Making everyday things feel considered." }
        }
    };
    let status_text = if show_image() {
        format!("Local preview · Artwork {}", (art_index % 3) + 1)
    } else {
        "Local preview · Initials fallback".to_owned()
    };

    rsx! {
        section {
            class: "v-identity-example",
            style: "container-type:inline-size",
            aria_label: "Identity example",
            if !compact {
                ToggleGroup {
                    mode: ToggleGroupMode::Single,
                    value: Some(current_layout.as_str().to_owned()),
                    aria_label: "Layout",
                    on_value_change: move |next: Option<String>| {
                        if let Some(value) = next {
                            layout.set(AvatarLayout::from_str(&value));
                        }
                    },
                    ToggleGroupItem { value: "portrait", "Portrait" }
                    ToggleGroupItem { value: "identity", "Identity" }
                    ToggleGroupItem { value: "participants", "Participants" }
                }
            }
            div { class: "v-identity-example__surface",
                match current_layout {
                    AvatarLayout::Portrait => rsx! {
                        div { class: "v-identity-example__portrait",
                            span { class: "v-identity-example__eyebrow", "A little face for your work" }
                            div { class: "v-identity-example__art", {editable} }
                            {copy}
                        }
                    },
                    AvatarLayout::Identity => rsx! {
                        div { class: "v-identity-example__row",
                            {editable}
                            {copy}
                        }
                        div { class: "v-identity-example__detail",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                style: "min-height:44px",
                                aria_expanded: if profile() { "true" } else { "false" },
                                aria_controls: "avatar-demo-profile",
                                onclick: move |_| profile.toggle(),
                                if profile() { "Hide profile" } else { "View profile" }
                                Icon { icon: icons::CHEVRON_DOWN }
                            }
                            if profile() {
                                p { id: "avatar-demo-profile",
                                    "A sample profile for {profile_name}. Interested in typography, small interactions and quieter interfaces. This detail stays local to the example."
                                }
                            }
                        }
                    },
                    AvatarLayout::Participants => rsx! {
                        div { class: "v-identity-example__participants",
                            div { class: "v-identity-example__copy",
                                span { class: "v-identity-example__eyebrow", "Shared notebook · 04 people" }
                                strong { class: "v-identity-example__name", "Good work has company." }
                                p { "{participants_lead}, Dev, Ira and Noor are in this example." }
                            }
                            AvatarGroup { aria_label: "Participant portraits",
                                for (index, (person, _)) in roster.iter().take(3).enumerate() {
                                    {render_demo_avatar(person, portrait_for(index), show_image(), variant, size, shape, false)}
                                }
                            }
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                style: "justify-self:start;min-height:44px",
                                aria_expanded: if expanded() { "true" } else { "false" },
                                aria_controls: "avatar-demo-roster",
                                onclick: move |_| expanded.toggle(),
                                if expanded() { "Hide participants" } else { "Show all participants" }
                                Icon { icon: icons::CHEVRON_DOWN }
                            }
                            if expanded() {
                                ul {
                                    class: "v-identity-example__roster",
                                    id: "avatar-demo-roster",
                                    aria_label: "Participants",
                                    for (index, (person, role)) in roster.iter().enumerate() {
                                        li { key: "{index}",
                                            {render_demo_avatar(person, portrait_for(index), show_image(), variant, size, shape, true)}
                                            span {
                                                strong {
                                                    if person.is_empty() { "Your name" } else { "{person}" }
                                                }
                                                small { "{role}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
            div { class: "v-identity-example__controls",
                Field {
                    FieldLabel { "Display name" }
                    FieldControl {
                        r#as: move |slot: Slot| rsx! {
                            Input {
                                maxlength: "80",
                                value: name,
                                oninput: move |event: FormEvent| name.set(event.value()),
                                attributes: slot.attributes,
                            }
                        },
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    style: "min-height:44px",
                    onclick: move |_| show_image.toggle(),
                    if show_image() { "Show initials" } else { "Show artwork" }
                }
            }
            p { class: "v-identity-example__eyebrow", role: "status", "{status_text}" }
            if !compact {
                div { class: "v-identity-example__copy",
                    span { class: "v-identity-example__eyebrow",
                        "Also included · square and hexagon primitives"
                    }
                    div { class: "v-identity-example__legacy",
                        Avatar {
                            variant: AvatarVariant::Square,
                            role: "img",
                            aria_label: "Square avatar",
                            AvatarFallback { "MS" }
                        }
                        AvatarHexGroup {
                            aria_label: "Hexagonal group",
                            style: "--c:var(--v-blue)",
                            AvatarHex { "DP" }
                            AvatarHex { "IS" }
                            AvatarHex { "NA" }
                        }
                        small { "Shape and accent are independent controls above." }
                    }
                }
            }
        }
    }
}

#[component]
fn BentoBuilderDemo(variant: BentoVariant) -> Element {
    rsx! {
        BentoBuilder { initial_variant: variant }
    }
}

fn editorial_bento_layout() -> BentoLayout {
    BentoLayout {
        columns: 6,
        rows: 4,
        seed: 17,
        tiles: vec![
            BentoTile {
                id: "tile-1".into(),
                x: 0,
                y: 0,
                width: 2,
                height: 2,
                label: "Make room for ideas".into(),
            },
            BentoTile {
                id: "tile-2".into(),
                x: 2,
                y: 0,
                width: 1,
                height: 2,
                label: "In progress".into(),
            },
            BentoTile {
                id: "tile-3".into(),
                x: 3,
                y: 0,
                width: 3,
                height: 2,
                label: "A little perspective".into(),
            },
            BentoTile {
                id: "tile-4".into(),
                x: 0,
                y: 2,
                width: 2,
                height: 2,
                label: "Things worth keeping".into(),
            },
            BentoTile {
                id: "tile-5".into(),
                x: 2,
                y: 2,
                width: 2,
                height: 2,
                label: "Next chapter".into(),
            },
            BentoTile {
                id: "tile-6".into(),
                x: 4,
                y: 2,
                width: 2,
                height: 2,
                label: "Stay curious".into(),
            },
        ],
    }
}

#[component]
fn BentoGridDemo(variant: BentoVariant, compact: bool) -> Element {
    if compact && variant == BentoVariant::Interlock {
        let viewport_attributes = vec![
            Attribute::new("aria-label", "Interlock layout preview", None, false),
            Attribute::new(
                "style",
                "max-height: none; padding: 4px 4px 16px; height: auto;",
                None,
                false,
            ),
        ];
        rsx! {
            ScrollArea {
                variant: ScrollAreaVariant::Plain,
                style: "--h: none;",
                viewport_attributes,
                viewport_wrapper: move |viewport| rsx! {
                    {viewport}
                    ScrollBar { orientation: ScrollOrientation::Horizontal }
                },
                div { class: "embed-bento-interlock-canvas",
                    BentoGrid { layout: editorial_bento_layout(), variant }
                }
            }
            p { class: "embed-status",
                "Scroll sideways on narrow screens to view the interlocked paths."
            }
        }
    } else if compact {
        rsx! {
            BentoGrid { layout: editorial_bento_layout(), variant }
        }
    } else {
        rsx! {
            BentoBuilder { initial_variant: variant }
        }
    }
}

#[component]
fn BubbleDemo(variant: BubbleContentVariant) -> Element {
    let mut liked = use_signal(|| false);
    let mut typing = use_signal(|| true);
    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0",
            Bubble {
                BubbleRow {
                    variant: if variant == BubbleContentVariant::Me { BubbleRowVariant::Me } else { BubbleRowVariant::Default },
                    div { style: "display:grid;gap:4px;min-width:0",
                        BubbleContent { variant, "Small steps leave room for good ideas." }
                        BubbleReaction {
                            aria_label: if liked() { "Remove appreciation" } else { "Appreciate this thought" },
                            aria_pressed: if liked() { "true" } else { "false" },
                            onclick: move |_| liked.toggle(),
                            span { aria_hidden: "true", "♥" }
                            if liked() { "1" } else { "0" }
                        }
                    }
                }
                MotionPresence { present: typing,
                    MotionSurface { preset: PresencePreset::Rise,
                        BubbleRow { BubbleContent { BubbleTyping { label: "Typing preview" } } }
                    }
                }
            }
            Button { variant: ButtonVariant::Secondary, aria_pressed: if typing() { "true" } else { "false" }, onclick: move |_| typing.toggle(), if typing() { "Hide typing preview" } else { "Show typing preview" } }
        }
    }
}

#[allow(deprecated)]
#[component]
fn CompactDashboardDemo() -> Element {
    rsx! {
        div { style: "display:grid;gap:4px;min-width:0",
            Meta { "Historical sample · use WorkSidePanel for a compact task list." }
            CompactDashboard {}
        }
    }
}

#[component]
fn ConversationPanelDemo() -> Element {
    rsx! {
        ConversationPanel { name: "Studio chat" }
    }
}

#[derive(Clone, PartialEq)]
struct NoteRow {
    title: &'static str,
    collection: &'static str,
    updated: &'static str,
}

#[component]
fn DataTableDemo(appearance: TableAppearance) -> Element {
    let title_cell = use_callback(|row: NoteRow| rsx! { strong { "{row.title}" } });
    let coll_cell = use_callback(|row: NoteRow| rsx! { "{row.collection}" });
    let upd_cell = use_callback(|row: NoteRow| rsx! { "{row.updated}" });
    let title_sort = use_callback(|row: NoteRow| DataTableSortValue::Text(row.title.to_owned()));
    let coll_sort =
        use_callback(|row: NoteRow| DataTableSortValue::Text(row.collection.to_owned()));
    let rows = vec![
        NoteRow {
            title: "Coastal field notes",
            collection: "Journal",
            updated: "Today",
        },
        NoteRow {
            title: "Spring damping curve",
            collection: "Motion",
            updated: "Yesterday",
        },
        NoteRow {
            title: "Warm paper tokens",
            collection: "Palette",
            updated: "2 days ago",
        },
        NoteRow {
            title: "Contour extrusion",
            collection: "WebGL",
            updated: "4 days ago",
        },
        NoteRow {
            title: "Keyboard focus ring",
            collection: "A11y",
            updated: "1 week ago",
        },
        NoteRow {
            title: "Typography scale",
            collection: "Editorial",
            updated: "2 weeks ago",
        },
    ];
    rsx! {
        DataTable {
            appearance: appearance,
            caption: "Studio notebooks",
            data: rows,
            columns: vec![
                DataTableColumn::new("title", "Title", title_cell).sort_value(title_sort),
                DataTableColumn::new("collection", "Collection", coll_cell).sort_value(coll_sort),
                DataTableColumn::new("updated", "Updated", upd_cell),
            ],
            page_size: 4,
        }
    }
}

#[component]
fn DirectionDemo() -> Element {
    let mut rtl = use_signal(|| true);
    rsx! {
        div { style: "display:grid;gap:20px;width:100%",
            Button {
                variant: ButtonVariant::Secondary,
                onclick: move |_| rtl.toggle(),
                if rtl() { "Direction: right to left" } else { "Direction: left to right" }
            }
            Direction { dir: if rtl() { Direction::Rtl } else { Direction::Ltr },
                Card {
                    lang: if rtl() { "ar" } else { "en" },
                    Title { if rtl() { "مساحة للأفكار" } else { "Room for ideas" } }
                    Body { if rtl() { "كل خطوة صغيرة تصنع فرقاً." } else { "Every small step makes a difference." } }
                    Button { Icon { icon: if rtl() { icons::ARROW_LEFT } else { icons::ARROW_RIGHT } } if rtl() { "متابعة" } else { "Continue" } }
                }
            }
        }
    }
}

#[component]
fn FocusSessionDemo(duration: f64) -> Element {
    let initial_minutes = duration as u32 / 60;
    let mut minutes = use_signal(|| initial_minutes);
    let mut receipt = use_signal(|| "Choose a duration, then begin when you are ready.".to_owned());
    let selected = minutes();
    rsx! {
        div { style: "display:grid;gap:20px;width:100%;max-width:440px;margin-inline:auto;min-width:0",
            ToggleGroup {
                mode: ToggleGroupMode::Single,
                value: Some(selected.to_string()),
                aria_label: "Session duration",
                style: "justify-content:center;flex-wrap:wrap",
                on_value_change: move |next: Option<String>| {
                    if let Some(value) = next.and_then(|value| value.parse::<u32>().ok()) {
                        minutes.set(value);
                        receipt.set(format!("A fresh {value}-minute session is ready."));
                    }
                },
                for value in [1u32, 5, 15, 25].into_iter().filter(|&value| value != 1 || initial_minutes == 1) {
                    ToggleGroupItem {
                        key: "{value}",
                        value: value.to_string(),
                        aria_label: if value == 1 { "1 minute".to_owned() } else { format!("{value} minutes") },
                        "{value} min"
                    }
                }
            }
            FocusSession {
                key: "{selected}",
                name: "Make room for one good idea",
                description: "One task. A little uninterrupted time.",
                duration_seconds: f64::from(selected * 60),
                on_action: move |event: OrganismAction| {
                    let message = match event.action {
                        OrganismActionKind::Start => "Your local focus session has started.",
                        OrganismActionKind::Pause => "Paused. Your remaining time is kept here.",
                        OrganismActionKind::Reset => "A fresh session is ready.",
                        OrganismActionKind::Complete => "Session complete. Take a little break.",
                        _ => return,
                    };
                    receipt.set(message.to_owned());
                },
            }
            Meta { "{receipt}" }
            Meta { "Local timer demo. Changing the duration starts a fresh session; reloading clears it." }
        }
    }
}

#[component]
fn InviteCardDemo() -> Element {
    rsx! {
        div { style: "width:100%;max-width:440px;margin-inline:auto",
            InviteCard {
                name: "Open studio",
                invite_date: "Friday, 18 September",
                invite_time: "15:00–16:00",
                invite_location: "Print room",
            }
        }
    }
}
