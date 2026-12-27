use super::EmbedConfig;
use ariadyne_ui::{Slot, ui::*};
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
        "300" => 300.0,
        "1500" => 1500.0,
        _ => 60.0,
    }
}

fn hover_card_appearance(value: &str) -> HoverCardAppearance {
    match value {
        "identity" => HoverCardAppearance::Identity,
        "media" => HoverCardAppearance::Media,
        _ => HoverCardAppearance::Preview,
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let wide = matches!(
        name,
        "accordion"
            | "activity-feed"
            | "agent-chat"
            | "aspect-ratio"
            | "attachment"
            | "bento-builder"
            | "bento-grid"
            | "compact-dashboard"
            | "conversation-panel"
            | "data-table"
            | "focus-session"
            | "invite-card"
    );
    let max_width = if matches!(name, "bento-builder" | "bento-grid") {
        "100%"
    } else if compact {
        "22rem"
    } else if matches!(name, "data-table" | "agent-chat") {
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
            rsx! { AvatarDemo { variant: avatar_variant(&config.variant), size: avatar_size(&config.size), shape: avatar_shape(&config.secondary) } }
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
        "drawer" => rsx! { DrawerDemo {} },
        "focus-session" => {
            rsx! { FocusSessionDemo { duration: duration(&config.secondary) } }
        }
        "hover-card" => {
            rsx! { HoverCardDemo { appearance: hover_card_appearance(&config.appearance) } }
        }
        "invite-card" => rsx! { InviteCardDemo {} },
        _ => return rsx! {},
    };
    // Some compound controls capture their initial appearance and mode in context.
    // BentoBuilder and BentoGrid react to `variant` in place so edits survive Classic/Interlock toggles.
    let demo_key = if matches!(name, "bento-builder" | "bento-grid") {
        format!("{name}-{compact}-{}", config.revision)
    } else {
        format!("{config:?}")
    };
    rsx! {
        div {
            key: "{demo_key}",
            class: "{class}",
            style: "max-width:{max_width}",
            {demo}
        }
    }
}

#[component]
fn AccordionDemo(appearance: AccordionAppearance) -> Element {
    rsx! {
        Accordion { appearance: appearance, collapsible: true, default_value: "hours",
            AccordionItem { value: "hours",
                AccordionTrigger { "When is the studio open?" }
                AccordionContent { "Weekdays from nine to five, with quiet printmaking sessions on Wednesday mornings." }
            }
            AccordionItem { value: "visit",
                AccordionTrigger { "Can I drop in for a critique?" }
                AccordionContent { "Open table critiques run every Friday afternoon at three — bring work in progress." }
            }
            AccordionItem { value: "motion",
                AccordionTrigger { "How does reduced motion behave?" }
                AccordionContent { "Every disclosure settles immediately with zero spring travel when prefers-reduced-motion is active." }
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

#[component]
fn ActivityFeedDemo(variant: ActivityFeedVariant) -> Element {
    rsx! {
        ActivityFeed {
            variant: variant,
            initial_visible: 2,
            entries: vec![
                ActivityEntry {
                    actor: Some(ActivityActor::new("Ana Lee")),
                    timestamp: Some("10:42".into()),
                    date_time: Some("2026-09-08T10:42:00Z".into()),
                    ..ActivityEntry::new("review", "Reviewed the draft")
                },
                ActivityEntry::new("edit", "Updated the cover"),
                ActivityEntry::new("start", "Created a notebook"),
            ],
        }
    }
}

#[component]
fn AgentChatDemo() -> Element {
    let mut draft = use_signal(String::new);
    let mut messages = use_signal(Vec::<String>::new);
    rsx! {
        AgentChat { style: "height:30rem",
            AgentChatHeader { title: rsx! { "Notebook assistant" } }
            AgentChatThread {
                AgentChatMessage { author: "Assistant", "What are you working on?" }
                for (index, message) in messages.read().iter().enumerate() {
                    AgentChatMessage { key: "{index}", from: AgentChatMessageFrom::User, author: "You",
                        "{message}"
                    }
                }
            }
            AgentChatComposer {
                label: "Message the assistant",
                value: draft,
                on_value_change: move |next| draft.set(next),
                on_send: move |_| {
                    let text = draft.peek().trim().to_owned();
                    if !text.is_empty() {
                        messages.write().push(text);
                        draft.set(String::new());
                    }
                },
            }
        }
    }
}

#[component]
fn AgentStateDemo(status: AgentStatus, size: AgentStateSize) -> Element {
    let mut reset = use_signal(|| false);
    rsx! {
        AgentState { status: if reset() { AgentStatus::Idle } else { status }, size: size }
        Button { onclick: move |_| reset.toggle(), if reset() { "Restore status" } else { "Set idle" } }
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
    rsx! {
        div { style: "position:relative;width:220px;height:96px",
            AssemblyPart {
                identity: "sample",
                tone: tone,
                interactive: false,
                rect: if wide() {
                    AssemblyRect::new(20.0, 24.0, 180.0, 48.0)
                } else {
                    AssemblyRect::new(72.0, 10.0, 76.0, 76.0)
                },
                contour: if wide() { AssemblyContour::Rounded } else { AssemblyContour::Circle },
                "A"
            }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| wide.toggle(), "Reshape" }
        }
    }
}

#[component]
fn AttachmentDemo() -> Element {
    let mut present = use_signal(|| true);
    rsx! {
        if present() {
            Attachment {
                AttachmentType { "TXT" }
                AttachmentName { "notes.txt" AttachmentMeta { "12 KB" } }
                AttachmentActions {
                    AttachmentAction {
                        aria_label: "Remove notes.txt",
                        onclick: move |_| present.set(false),
                        Icon { icon: icons::X }
                    }
                }
            }
        } else {
            Button { onclick: move |_| present.set(true), "Restore notes.txt" }
        }
    }
}

#[component]
fn AvatarDemo(variant: AvatarVariant, size: AvatarSize, shape: AvatarShape) -> Element {
    let mut alternate = use_signal(|| false);
    rsx! {
        Avatar {
            variant: variant,
            size: size,
            shape: shape,
            role: "img",
            aria_label: if alternate() { "Mira Shah" } else { "Ana Lee" },
            AvatarFallback { if alternate() { "MS" } else { "AL" } }
        }
        Button { onclick: move |_| alternate.toggle(), "Switch profile" }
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
    rsx! {
        Bubble {
            BubbleRow {
                BubbleContent { variant: variant, "Ana: Shall we meet at nine?" }
                BubbleReaction {
                    aria_label: if liked() { "Like 1" } else { "Like 0" },
                    aria_pressed: if liked() { "true" } else { "false" },
                    onclick: move |_| liked.toggle(),
                    span { aria_hidden: "true", if liked() { "♥" } else { "♡" } }
                    " Like "
                    if liked() { "1" } else { "0" }
                }
            }
            BubbleTime { "08:45" }
        }
    }
}

#[allow(deprecated)]
#[component]
fn CompactDashboardDemo() -> Element {
    rsx! {
        CompactDashboard { name: "Studio tasks" }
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
        Direction { dir: if rtl() { TextDirection::Rtl } else { TextDirection::Ltr },
            if rtl() { p { lang: "ar", "مرحبًا بكم في الاستوديو" } }
            else { p { lang: "en", "Welcome to the studio" } }
        }
        div { class: "embed-actions",
            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| rtl.toggle(), "Switch language" }
        }
    }
}

#[component]
fn DrawerDemo() -> Element {
    rsx! {
        Drawer {
            DrawerTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { attributes: slot.attributes, {slot.children} }
                },
                "View session"
            }
            DrawerContent {
                DrawerHeader { DrawerTitle { "Open studio" } }
                DrawerDescription { "Friday at three, in the print room. Bring drafts and sketches." }
                DrawerFooter { DrawerClose { "Done" } }
            }
        }
    }
}

#[component]
fn FocusSessionDemo(duration: f64) -> Element {
    rsx! {
        FocusSession { name: "Sketch a cover", duration_seconds: duration }
    }
}

#[component]
fn HoverCardDemo(appearance: HoverCardAppearance) -> Element {
    rsx! {
        HoverCard {
            HoverCardTrigger {
                href: "#hover-card-demo",
                style: "display:inline-flex;align-items:center;min-height:36px;padding:0.25rem 0.5rem",
                "Explore Avatar"
            }
            HoverCardContent { appearance: appearance,
                strong { "Avatar" }
                p { "Show a portrait or fall back to initials." }
            }
        }
    }
}

#[component]
fn InviteCardDemo() -> Element {
    rsx! {
        InviteCard {
            name: "Open studio",
            invite_date: "Friday, 18 September",
            invite_time: "15:00–16:00",
            invite_location: "Print room",
        }
    }
}
