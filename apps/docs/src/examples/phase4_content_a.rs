//! Live examples and Rust source for content components from Accordion through InviteCard.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
use ariadyne_ui::{
    Slot,
    ui::{
        Align, Avatar, AvatarFallback, AvatarShape, AvatarVariant, Button, ButtonSize,
        ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger, Drawer, DrawerClose,
        DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, DrawerTrigger,
        HoverCard, HoverCardAppearance, HoverCardContent, HoverCardTrigger, Icon, Side, icons,
    },
};
use dioxus::prelude::*;
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "accordion" => &ComponentGuide {
            name: "accordion",
            description: "Organizes related sections into expandable panels so readers can open the details they need.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["faq", "chapters", "editorial"],
            }],
            usage: &[
                "Pair each AccordionTrigger with AccordionContent in an item with a stable value. Enable collapsible to let readers close the last open item.",
            ],
            accessibility: &[
                "Use meaningful trigger text and preserve the supplied trigger and content parts for keyboard navigation and expanded-state relationships.",
            ],
            related: &["collapsible", "tabs"],
            rust_exports: &[
                "Accordion",
                "AccordionContent",
                "AccordionIndicator",
                "AccordionItem",
                "AccordionTrigger",
                "AccordionAppearance",
                "AccordionMode",
                "AccordionOrientation",
                "Direction",
            ],
            artwork_shape: "daisy-12",
        },
        "action-dock" => &ComponentGuide {
            name: "action-dock",
            description: "Groups frequently used actions in a compact dock with a local selection state.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass up to four OrganismItem values to customize the dock. Listen to on_action to connect the native controls to your application.",
            ],
            accessibility: &[
                "Keep native button labels and focus indicators visible. Return the dock to its assembled state before using the actions.",
            ],
            related: &["organism-assembly", "organism-composition"],
            rust_exports: &["ActionDock"],
            artwork_shape: "cloud-3",
        },
        "activity-feed" => &ComponentGuide {
            name: "activity-feed",
            description: "Shows a chronological list of updates as a thread, ledger or grouped bursts.",
            variants: &["thread", "ledger", "bursts"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Provide entries in display order with stable IDs. Use group for date headings and initial_visible to reveal longer histories in steps.",
            ],
            accessibility: &[
                "A semantic ordered list preserves chronology in every look. Show more announces the new count and moves focus to the first newly shown entry, opening a closed burst if that entry sits inside one. Arrivals never take focus.",
            ],
            related: &["presence", "button"],
            rust_exports: &[
                "ActivityFeed",
                "ActivityFeedVariant",
                "ActivityActor",
                "ActivityBadge",
                "ActivityEntry",
            ],
            artwork_shape: "ribbon-soft",
        },
        "agent-chat" => &ComponentGuide {
            name: "agent-chat",
            description: "A composable agent conversation with a bounded thread, draft composer, attachments, progress, explicit permissions and choice prompts.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Place the thread and composer inside AgentChat. Keep the draft in a signal and append messages on send. This example keeps the conversation local.",
                "For a choice prompt, pass an Option<String> signal to AgentChatOptions as value and update it in on_value_change. None means no choice is selected.",
            ],
            accessibility: &[
                "The thread is a keyboard-reachable live log and follows only while the reader stays near its end.",
            ],
            related: &[
                "agent-state",
                "message-scroller",
                "attachment",
                "questionnaire",
            ],
            rust_exports: &[
                "AgentChat",
                "AgentChatAside",
                "AgentChatComposer",
                "AgentChatHeader",
                "AgentChatLayout",
                "AgentChatMain",
                "AgentChatMessage",
                "AgentChatOptions",
                "AgentChatPermission",
                "AgentChatProgress",
                "AgentChatThread",
                "AgentChatMessageFrom",
                "AgentChatAttachment",
                "AgentChatPermissionDecision",
                "AgentChatOption",
                "AgentChatStepStatus",
                "AgentChatStep",
            ],
            artwork_shape: "squircle",
        },
        "agent-state" => &ComponentGuide {
            name: "agent-state",
            description: "Shows an agent’s current activity with a changing shape and a readable status label.",
            variants: &[],
            sizes: &["md", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Status",
                options: &["thinking", "working", "needs-input", "error", "complete"],
            }],
            usage: &[
                "Map AgentStatus to the actual task state. Use description to tell the reader what is happening or what they need to do next.",
            ],
            accessibility: &[
                "Visible labels accompany color and shape. Provide a precise label for your workflow.",
            ],
            related: &["agent-chat", "progress", "spinner"],
            rust_exports: &["AgentState", "AgentStatus", "AgentStateSize"],
            artwork_shape: "pebble-soft",
        },
        "aspect-ratio" => &ComponentGuide {
            name: "aspect-ratio",
            description: "Keeps a media container at a chosen width-to-height ratio as its available width changes.",
            variants: &["pink", "default", "yellow", "blue", "olive"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Set ratio to width divided by height. The frame follows its container while the content keeps the chosen proportions.",
            ],
            accessibility: &[
                "Provide appropriate alternative text, captions, and controls on the media itself. The ratio wrapper adds no content description.",
            ],
            related: &["card", "carousel", "skeleton"],
            rust_exports: &["AspectRatio", "AspectRatioVariant"],
            artwork_shape: "clover-soft",
        },
        "assembly-part" => &ComponentGuide {
            name: "assembly-part",
            description: "Moves a persistent element between shapes and positions without replacing its native content.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "tone",
                label: "Tone",
                options: &["pink", "blue", "olive", "yellow"],
            }],
            usage: &[
                "Keep identity stable as the target rectangle changes. Position the part inside a relative container and wait for on_rest before enabling interaction.",
            ],
            accessibility: &[
                "Settled parts retain native keyboard behaviour. Moving parts are inert until placed.",
            ],
            related: &["organism-composition", "shape", "presence"],
            rust_exports: &[
                "AssemblyPart",
                "AssemblyPartTone",
                "AssemblyRect",
                "AssemblyContour",
            ],
            artwork_shape: "flower-5",
        },
        "attachment" => &ComponentGuide {
            name: "attachment",
            description: "Presents a file name, type, metadata, and nearby actions as a compact attachment row.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Group the type, name and metadata in an Attachment. Place file-specific controls inside AttachmentActions and handle removal in your own state.",
            ],
            accessibility: &[
                "Give each action a clear accessible name and keep the file name readable without depending on its type icon.",
            ],
            related: &["dropzone", "message", "bubble"],
            rust_exports: &[
                "Attachment",
                "AttachmentAction",
                "AttachmentActions",
                "AttachmentMeta",
                "AttachmentName",
                "AttachmentType",
            ],
            artwork_shape: "sunburst-24",
        },
        "avatar" => &ComponentGuide {
            name: "avatar",
            description: "Represents a person with a portrait or fallback initials in a choice of shapes.",
            variants: &[
                "default", "square", "pink", "yellow", "olive", "blue", "ink",
            ],
            sizes: &["default", "sm", "lg"],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Shape",
                options: &["circle", "rounded", "pebble"],
            }],
            usage: &[
                "Put AvatarFallback inside Avatar for initials. Add AvatarImage when a portrait is available and choose the shape independently of the color.",
            ],
            accessibility: &[
                "Give meaningful images descriptive alt text. Use empty alt text when adjacent text already identifies the person.",
            ],
            related: &["item", "message", "hover-card"],
            rust_exports: &[
                "Avatar",
                "AvatarEdit",
                "AvatarFallback",
                "AvatarGroup",
                "AvatarHex",
                "AvatarHexGroup",
                "AvatarImage",
                "AvatarMore",
                "AvatarWrapper",
                "AvatarVariant",
                "AvatarSize",
                "AvatarShape",
                "AvatarImageLoadingStatus",
            ],
            artwork_shape: "crescent",
        },
        "bento-builder" => &ComponentGuide {
            name: "bento-builder",
            description: "Edits a tiled layout with snapping, content swaps, undo and export.",
            variants: &["classic", "interlock"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Start from the built-in layout or provide initial_layout. Capture BentoBuilderValue through on_value_change to reuse the edited layout and variant in BentoGrid.",
            ],
            accessibility: &[
                "Use the labelled Swap with control as an alternative to dragging. Escape cancels a drag and Undo restores the last edit.",
            ],
            related: &["bento-grid", "resizable", "aspect-ratio"],
            rust_exports: &["BentoBuilder", "BentoBuilderValue"],
            artwork_shape: "star-4",
        },
        "bento-grid" => &ComponentGuide {
            name: "bento-grid",
            description: "Renders a complete grid of separate cards or interlocking tiles.",
            variants: &["classic", "interlock"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Cover every cell of a 2–8 by 2–8 grid exactly once. Keep tile IDs stable and change the seed to reshape shared edges in Interlock mode.",
            ],
            accessibility: &[
                "Keep labels short and preserve reading order when cards stack below 600px.",
            ],
            related: &["bento-builder", "aspect-ratio", "resizable", "card"],
            rust_exports: &["BentoGrid", "BentoTile", "BentoLayout", "BentoVariant"],
            artwork_shape: "aster-9",
        },
        "bubble" => &ComponentGuide {
            name: "bubble",
            description: "Groups conversational content and timestamps into visually distinct message bubbles.",
            variants: &["default", "me", "tail"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Place each message in BubbleRow and BubbleContent. Use BubbleTime for a timestamp and BubbleReaction for a response that can be toggled.",
            ],
            accessibility: &[
                "Keep messages in a meaningful reading order and include sender and time text when needed. Bubble styling does not create a live region.",
            ],
            related: &["message", "message-scroller", "attachment"],
            rust_exports: &[
                "Bubble",
                "BubbleContent",
                "BubbleGap",
                "BubbleReaction",
                "BubbleRow",
                "BubbleTime",
                "BubbleTyping",
                "BubbleRowVariant",
                "BubbleContentVariant",
            ],
            artwork_shape: "daisy-12",
        },
        "compact-dashboard" => &ComponentGuide {
            name: "compact-dashboard",
            description: "Provides the historical CompactDashboard name for the WorkSidePanel task list.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "CompactDashboard is deprecated. Use WorkSidePanel for new task lists. Both expose the same composition controls and local task state.",
            ],
            accessibility: &[
                "Preserve native keyboard controls and expose task completion in text.",
            ],
            related: &["organism-assembly", "organism-composition"],
            rust_exports: &["CompactDashboard", "WorkSidePanel"],
            artwork_shape: "cloud-3",
        },
        "conversation-panel" => &ComponentGuide {
            name: "conversation-panel",
            description: "Combines a message history and local reply controls in a compact conversation.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Use ConversationPanel for a ready-made conversation. Handle on_state_change to retain the local thread or on_action to connect a service.",
            ],
            accessibility: &[
                "Keep the composer keyboard accessible and mark example replies as local.",
            ],
            related: &["organism-assembly", "organism-composition"],
            rust_exports: &["ConversationPanel"],
            artwork_shape: "ribbon-soft",
        },
        "data-table" => &ComponentGuide {
            name: "data-table",
            description: "Displays records with client-side filtering, sortable columns, and paginated rows.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["ledger", "rich", "comparison"],
            }],
            usage: &[
                "Build columns with DataTableColumn::new. Supply sort_value for sortable headers and page_size to limit the number of visible rows.",
            ],
            accessibility: &[
                "Supply a caption and clear column headers. Sortable headers expose their direction with aria-sort.",
            ],
            related: &["table", "pagination", "empty"],
            rust_exports: &[
                "DataTable",
                "DataTableEmpty",
                "DataTableFilterButton",
                "DataTableFilters",
                "DataTablePagination",
                "DataTableViewport",
                "DataTableSortDirection",
                "DataTableSort",
                "DataTableSortValue",
                "DataTableColumn",
                "DataTableFilter",
                "TableAppearance",
            ],
            artwork_shape: "squircle",
        },
        "direction" => &ComponentGuide {
            name: "direction",
            description: "Sets a text direction for a subtree and shares it with direction-aware primitives.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Set dir to Direction::Ltr or Direction::Rtl for a region of text. Use DirectionProvider to share direction without a wrapper and use_direction to read it in descendants.",
            ],
            accessibility: &[
                "Set direction to match the content and provide the appropriate lang attribute separately. Direction does not identify the language.",
            ],
            related: &["typography", "navigation-menu", "tabs"],
            rust_exports: &[
                "Direction",
                "DirectionProvider",
                "resolve_direction",
                "use_direction",
            ],
            artwork_shape: "pebble-soft",
        },
        "drawer" => &ComponentGuide {
            name: "drawer",
            description: "Presents dialog content in a drawer surface while keeping the current page underneath.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Open a secondary task from DrawerTrigger. Group its title and description in DrawerContent and put the close action in DrawerFooter.",
            ],
            accessibility: &[
                "Provide DrawerTitle and an accessible close action, and retain the dialog primitives for focus management.",
            ],
            related: &["sheet", "dialog", "sidebar"],
            rust_exports: &[
                "Drawer",
                "DrawerClose",
                "DrawerContent",
                "DrawerDescription",
                "DrawerFooter",
                "DrawerHeader",
                "DrawerOverlay",
                "DrawerPortal",
                "DrawerTitle",
                "DrawerTrigger",
            ],
            artwork_shape: "clover-soft",
        },
        "focus-session" => &ComponentGuide {
            name: "focus-session",
            description: "Runs a local countdown with start, pause, reset and progress controls.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "secondary",
                label: "Seconds",
                options: &["300", "900", "1500", "60"],
            }],
            usage: &[
                "Set duration_seconds to a value from 1 to 86400. Use on_action to respond to start, pause, reset and completion events.",
            ],
            accessibility: &[
                "Native buttons support keyboard activation. Remaining time and progress stay available as readable values.",
            ],
            related: &[
                "organism-composition",
                "assembly-part",
                "progress",
                "button",
            ],
            rust_exports: &["FocusSession"],
            artwork_shape: "flower-5",
        },
        "hover-card" => &ComponentGuide {
            name: "hover-card",
            description: "Shows a short preview when a reader hovers over or focuses a link.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["preview", "identity", "media"],
            }],
            usage: &[
                "Attach HoverCardTrigger to a focusable target. Keep the preview short and put the complete information at the linked destination.",
            ],
            accessibility: &[
                "Treat hover-card content as supplementary. Use a Popover or Dialog when users must interact with or reliably access the content.",
            ],
            related: &["popover", "tooltip", "avatar"],
            rust_exports: &[
                "HoverCard",
                "HoverCardContent",
                "HoverCardPortal",
                "HoverCardTrigger",
                "HoverCardAppearance",
            ],
            artwork_shape: "sunburst-24",
        },
        "invite-card" => &ComponentGuide {
            name: "invite-card",
            description: "Displays event details, participants and a reversible local RSVP.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Set invite_date, invite_time and invite_location to describe the event. The RSVP stays local unless you handle on_action or store the state.",
            ],
            accessibility: &[
                "Event details are text. Native RSVP buttons remain keyboard accessible and expose their current selection.",
            ],
            related: &["organism-composition", "assembly-part", "avatar", "button"],
            rust_exports: &["InviteCard"],
            artwork_shape: "crescent",
        },
        _ => return None,
    })
}

fn activity_feed_variant(value: &str) -> &'static str {
    match value {
        "ledger" => "Ledger",
        "bursts" => "Bursts",
        _ => "Thread",
    }
}

fn agent_status(value: &str) -> &'static str {
    match value {
        "working" => "Working",
        "needs-input" => "NeedsInput",
        "error" => "Error",
        "complete" => "Complete",
        _ => "Thinking",
    }
}

fn agent_state_size(value: &str) -> &'static str {
    match value {
        "sm" => "Sm",
        "lg" => "Lg",
        _ => "Md",
    }
}

fn aspect_ratio_variant(value: &str) -> &'static str {
    match value {
        "default" => "Default",
        "yellow" => "Yellow",
        "blue" => "Blue",
        "olive" => "Olive",
        _ => "Pink",
    }
}

fn assembly_part_tone(value: &str) -> &'static str {
    match value {
        "blue" => "Blue",
        "olive" => "Olive",
        "yellow" => "Yellow",
        _ => "Pink",
    }
}

fn avatar_variant(value: &str) -> &'static str {
    match value {
        "square" => "Square",
        "pink" => "Pink",
        "yellow" => "Yellow",
        "olive" => "Olive",
        "blue" => "Blue",
        "ink" => "Ink",
        _ => "Default",
    }
}

fn avatar_size(value: &str) -> &'static str {
    match value {
        "sm" => "Sm",
        "lg" => "Lg",
        _ => "Default",
    }
}

fn avatar_shape(value: &str) -> &'static str {
    match value {
        "rounded" => "Rounded",
        "pebble" => "Pebble",
        _ => "Circle",
    }
}

fn bento_variant(value: &str) -> &'static str {
    match value {
        "interlock" => "Interlock",
        _ => "Classic",
    }
}

fn bubble_content_variant(value: &str) -> &'static str {
    match value {
        "me" => "Me",
        "tail" => "Tail",
        _ => "Default",
    }
}

fn table_appearance(value: &str) -> &'static str {
    match value {
        "rich" => "Rich",
        "comparison" => "Comparison",
        _ => "Ledger",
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

fn hover_card_appearance(value: &str) -> &'static str {
    match value {
        "identity" => "Identity",
        "media" => "Media",
        _ => "Preview",
    }
}

fn hover_card_appearance_value(value: &str) -> HoverCardAppearance {
    match value {
        "identity" => HoverCardAppearance::Identity,
        "media" => HoverCardAppearance::Media,
        _ => HoverCardAppearance::Preview,
    }
}

/// Renders viewport-fixed drawer and hover-card examples inline so overlays span the real viewport.
pub(super) fn render_inline(name: &str, config: &PreviewConfig, compact: bool) -> Option<Element> {
    let _ = compact;
    match name {
        "drawer" => Some(rsx! { DrawerDemo {} }),
        "hover-card" => Some(rsx! {
            HoverCardDemo { appearance: hover_card_appearance_value(&config.appearance) }
        }),
        _ => None,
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

const HOVER_CARD_NOTES: [&str; 4] = [
    "Look for the detail that earns its place. A line can connect ideas; a colour can help you find the next action.",
    "Leave enough room around the important thing. Quiet space is part of the composition, not an unfinished area.",
    "Motion should answer a gesture or explain a change. The text and the target should stay easy to follow.",
    "Keep the same meaning in light and dark. A mark, a label and a clear state should tell the same story.",
];

fn hover_card_detail(appearance: HoverCardAppearance, long: bool) -> Element {
    rsx! {
        div { class: "v-hovercard-detail",
            match appearance {
                HoverCardAppearance::Identity => rsx! {
                    div { class: "v-hovercard-detail__top",
                        Avatar { variant: AvatarVariant::Pink, shape: AvatarShape::Pebble,
                            AvatarFallback { "MS" }
                        }
                        div {
                            h3 { "Mira Sen" }
                            span { class: "v-hovercard-detail__meta", "Design · Sample author" }
                        }
                    }
                    p { "Collecting useful little discoveries about type, motion and everyday interfaces." }
                },
                HoverCardAppearance::Preview => rsx! {
                    span { class: "v-hovercard-detail__meta", "Excerpt · 01 / 12" }
                    h3 { "Make room for the small things." }
                    p { class: "v-hovercard-detail__excerpt",
                        "A useful interface does not need to shout. One considered detail can make the next step feel obvious."
                    }
                },
                HoverCardAppearance::Media => rsx! {
                    svg {
                        class: "v-hovercard-detail__art",
                        view_box: "0 0 320 160",
                        role: "img",
                        "aria-label": "An abstract notebook study with a pink flower and a winding ink line",
                        rect { width: "320", height: "160", fill: "var(--v-blue-soft)" }
                        path { d: "M-10 150Q70 40 160 112T340 30V170H-10Z", fill: "var(--v-olive-soft)" }
                        path {
                            d: "M75 90C39 87 38 55 65 47C58 12 98 1 109 30C140 10 161 44 138 63C169 82 146 115 121 99C107 133 72 119 75 90Z",
                            fill: "var(--v-pink)",
                        }
                        path {
                            d: "M28 131C104 59 169 160 280 35",
                            stroke: "var(--v-text)",
                            "stroke-width": "2",
                            fill: "none",
                        }
                        circle { cx: "248", cy: "51", r: "7", fill: "var(--v-yellow)" }
                    }
                    h3 { "A little field study" }
                    p { "Authored shapes, one ink line and room to breathe." }
                },
            }
            if long {
                for (index, note) in HOVER_CARD_NOTES.iter().enumerate() {
                    p { key: "{index}", "{note}" }
                }
            }
            div { class: "v-hovercard-detail__footer",
                span { class: "v-hovercard-detail__meta", "12 sample notes" }
                span { class: "v-hovercard-detail__meta", "Local preview" }
            }
        }
    }
}

#[component]
fn HoverCardDemo(appearance: HoverCardAppearance) -> Element {
    let mut open = use_signal(|| false);
    let mut long = use_signal(|| false);
    let mut read = use_signal(|| false);
    let is_open = open();

    rsx! {
        section { class: "v-hovercard-example", aria_label: "Hover card example",
            span { class: "v-hovercard-detail__meta", "From the studio notebook" }
            h3 { "There is a little more to this." }
            p { "Meet the maker, read an excerpt, or take a closer look. Hover, focus or tap the button—or read the same detail below." }
            HoverCard {
                open,
                on_open_change: move |next| open.set(next),
                HoverCardTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            variant: ButtonVariant::Secondary,
                            aria_expanded: if is_open { "true" } else { "false" },
                            onclick: move |_| open.toggle(),
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    },
                    "About this notebook"
                    Icon { icon: icons::CHEVRON_DOWN }
                }
                HoverCardContent {
                    appearance,
                    side: Side::Bottom,
                    align: Align::Start,
                    aria_label: "Notebook preview",
                    {hover_card_detail(appearance, long())}
                }
            }
            div { class: "v-hovercard-example__actions",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    style: "min-height:44px",
                    onclick: move |_| long.toggle(),
                    if long() { "Use short preview" } else { "Use long preview" }
                }
            }
            Collapsible {
                open: read,
                on_open_change: move |value| {
                    read.set(value);
                    open.set(false);
                },
                CollapsibleTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            style: "min-height:44px",
                            attributes: slot.attributes,
                            {slot.children}
                        }
                    },
                    if read() { "Hide readable preview" } else { "Read preview" }
                    Icon { icon: icons::CHEVRON_DOWN }
                }
                CollapsibleContent {
                    class: "v-hovercard-inline",
                    role: "region",
                    aria_label: "Readable notebook preview",
                    {hover_card_detail(appearance, long())}
                }
            }
        }
    }
}

pub(super) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "accordion" => match config.appearance.as_str() {
            "editorial" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut engaged = use_signal(|| None::<&'static str>);
    rsx! {
        Accordion { appearance: AccordionAppearance::Editorial, collapsible: true, default_value: "local",
            AccordionItem {
                value: "local",
                onpointerenter: move |_| engaged.set(Some("local")),
                onpointerleave: move |_| engaged.set(None),
                onfocusin: move |_| engaged.set(Some("local")),
                onfocusout: move |_| engaged.set(None),
                AccordionTrigger {
                    span { class: "v-acc__index", "aria-hidden": "true", "01" }
                    span { class: "v-acc__summary",
                        span { "Where do my notes live?" }
                        small { "A home for your own ideas" }
                    }
                }
                AccordionContent {
                    div { class: "v-acc__preview", "aria-hidden": "true",
                        ShapeMorph {
                            class: "v-acc__preview-echo",
                            name: SignatureShape::CloverSoft,
                            variant: ShapeMorphVariant::Outline,
                        }
                        ShapeMorph {
                            class: "v-acc__preview-shape",
                            name: if engaged() == Some("local") {
                                SignatureShape::CloverSoft
                            } else {
                                SignatureShape::Cushion
                            },
                        }
                        span { class: "v-acc__preview-letter", "Aa" }
                        span { class: "v-acc__preview-caption", "Your notebook, your rules" }
                    }
                    div { class: "v-acc__detail",
                        span { class: "v-acc__eyebrow", "01 / Ownership" }
                        p { "Keep your own data and choose where it belongs." }
                    }
                }
            }
            AccordionItem {
                value: "compose",
                onpointerenter: move |_| engaged.set(Some("compose")),
                onpointerleave: move |_| engaged.set(None),
                onfocusin: move |_| engaged.set(Some("compose")),
                onfocusout: move |_| engaged.set(None),
                AccordionTrigger {
                    span { class: "v-acc__index", "aria-hidden": "true", "02" }
                    span { class: "v-acc__summary",
                        span { "Can I compose the pieces?" }
                        small { "Small parts, more possibilities" }
                    }
                }
                AccordionContent {
                    div { class: "v-acc__preview", "aria-hidden": "true",
                        ShapeMorph {
                            class: "v-acc__preview-echo",
                            name: SignatureShape::ScallopedSquare,
                            variant: ShapeMorphVariant::Outline,
                        }
                        ShapeMorph {
                            class: "v-acc__preview-shape",
                            name: if engaged() == Some("compose") {
                                SignatureShape::ScallopedSquare
                            } else {
                                SignatureShape::Cushion
                            },
                        }
                        span { class: "v-acc__preview-letter",
                            Icon { icon: icons::LAYERS, feedback: false }
                        }
                        span { class: "v-acc__preview-caption", "Build something of your own" }
                    }
                    div { class: "v-acc__detail",
                        span { class: "v-acc__eyebrow", "02 / Composition" }
                        p { "Each part is a Dioxus component." }
                    }
                }
            }
        }
    }
}"#.to_owned(),
            "chapters" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Accordion { appearance: AccordionAppearance::Chapters, collapsible: true, default_value: "local",
            AccordionItem { value: "local",
                AccordionTrigger {
                    span { class: "v-acc__index", "aria-hidden": "true", "01" }
                    span { class: "v-acc__summary",
                        span { "Where do my notes live?" }
                        small { "A home for your own ideas" }
                    }
                }
                AccordionContent {
                    div { class: "v-acc__detail",
                        span { class: "v-acc__eyebrow", "01 / Ownership" }
                        p { "Keep your own data and choose where it belongs." }
                    }
                }
            }
            AccordionItem { value: "compose",
                AccordionTrigger {
                    span { class: "v-acc__index", "aria-hidden": "true", "02" }
                    span { class: "v-acc__summary",
                        span { "Can I compose the pieces?" }
                        small { "Small parts, more possibilities" }
                    }
                }
                AccordionContent {
                    div { class: "v-acc__detail",
                        span { class: "v-acc__eyebrow", "02 / Composition" }
                        p { "Each part is a Dioxus component." }
                    }
                }
            }
        }
    }
}"#.to_owned(),
            _ => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Accordion { appearance: AccordionAppearance::Faq, collapsible: true, default_value: "local",
            AccordionItem { value: "local",
                AccordionTrigger {
                    span { class: "v-acc__summary",
                        span { "Where do my notes live?" }
                    }
                }
                AccordionContent {
                    div { class: "v-acc__detail",
                        p { "Keep your own data and choose where it belongs." }
                    }
                }
            }
            AccordionItem { value: "compose",
                AccordionTrigger {
                    span { class: "v-acc__summary",
                        span { "Can I compose the pieces?" }
                    }
                }
                AccordionContent {
                    div { class: "v-acc__detail",
                        p { "Each part is a Dioxus component." }
                    }
                }
            }
        }
    }
}"#.to_owned(),
        },
        "action-dock" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut assembled = use_signal(|| true);
    rsx! {
        Button { onclick: move |_| assembled.toggle(), if assembled() { "Scatter" } else { "Assemble" } }
        ActionDock { assembled: assembled() }
    }
}"#.to_owned(),
        "activity-feed" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        ActivityFeed {
            variant: $variant,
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
}"#.replace("$variant", &format!("ActivityFeedVariant::{}", activity_feed_variant(&config.variant))),
        "agent-chat" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "agent-state" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut reset = use_signal(|| false);
    rsx! {
        AgentState { status: if reset() { AgentStatus::Idle } else { $status }, size: $size }
        Button { onclick: move |_| reset.toggle(), if reset() { "Restore status" } else { "Set idle" } }
    }
}"#.replace("$status", &format!("AgentStatus::{}", agent_status(&config.secondary)))
            .replace("$size", &format!("AgentStateSize::{}", agent_state_size(&config.size))),
        "aspect-ratio" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut square = use_signal(|| false);
    rsx! {
        Button { onclick: move |_| square.toggle(), if square() { "Use 16:9" } else { "Use 1:1" } }
        AspectRatio { variant: $variant, ratio: if square() { 1.0 } else { 16.0 / 9.0 },
            div { style: "display:grid;place-items:center;height:100%", if square() { "1:1" } else { "16:9" } }
        }
    }
}"#.replace("$variant", &format!("AspectRatioVariant::{}", aspect_ratio_variant(&config.variant))),
        "assembly-part" => r#"use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
                    tone: $tone,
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
}"#.replace("$tone", &format!("AssemblyPartTone::{}", assembly_part_tone(&config.tone))),
        "attachment" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "avatar" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut alternate = use_signal(|| false);
    rsx! {
        Avatar {
            variant: $variant,
            size: $size,
            shape: $shape,
            role: "img",
            aria_label: if alternate() { "Mira Shah" } else { "Ana Lee" },
            AvatarFallback { if alternate() { "MS" } else { "AL" } }
        }
        Button { onclick: move |_| alternate.toggle(), "Switch profile" }
    }
}"#.replace("$variant", &format!("AvatarVariant::{}", avatar_variant(&config.variant)))
            .replace("$size", &format!("AvatarSize::{}", avatar_size(&config.size)))
            .replace("$shape", &format!("AvatarShape::{}", avatar_shape(&config.secondary))),
        "bento-builder" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        BentoBuilder { initial_variant: $variant }
    }
}"#.replace("$variant", &format!("BentoVariant::{}", bento_variant(&config.variant))),
        "bento-grid" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        BentoGrid {
            variant: $variant,
            layout: BentoLayout {
                columns: 6,
                rows: 4,
                seed: 17,
                tiles: vec![
                    BentoTile { id: "tile-1".into(), x: 0, y: 0, width: 2, height: 2, label: "Make room for ideas".into() },
                    BentoTile { id: "tile-2".into(), x: 2, y: 0, width: 1, height: 2, label: "In progress".into() },
                    BentoTile { id: "tile-3".into(), x: 3, y: 0, width: 3, height: 2, label: "A little perspective".into() },
                    BentoTile { id: "tile-4".into(), x: 0, y: 2, width: 2, height: 2, label: "Things worth keeping".into() },
                    BentoTile { id: "tile-5".into(), x: 2, y: 2, width: 2, height: 2, label: "Next chapter".into() },
                    BentoTile { id: "tile-6".into(), x: 4, y: 2, width: 2, height: 2, label: "Stay curious".into() },
                ],
            },
        }
    }
}"#.replace("$variant", &format!("BentoVariant::{}", bento_variant(&config.variant))),
        "bubble" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut liked = use_signal(|| false);
    let variant = $variant;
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
}"#.replace("$variant", &format!("BubbleContentVariant::{}", bubble_content_variant(&config.variant))),
        "compact-dashboard" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[allow(deprecated)]
#[component]
pub fn Example() -> Element {
    rsx! {
        div { style: "display:grid;gap:4px;min-width:0",
            Meta { "Historical sample · use WorkSidePanel for a compact task list." }
            CompactDashboard {}
        }
    }
}"#.to_owned(),
        "conversation-panel" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        ConversationPanel { name: "Studio chat" }
    }
}"#.to_owned(),
        "data-table" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let cell = use_callback(|name: &'static str| rsx! { "{name}" });
    let sort = use_callback(|name: &'static str| DataTableSortValue::Text(name.to_owned()));
    rsx! {
        DataTable {
            appearance: $appearance,
            caption: "Notebook titles",
            data: vec!["Sketches", "Ideas", "Field notes"],
            columns: vec![DataTableColumn::new("name", "Title", cell).sort_value(sort)],
            page_size: 2,
        }
    }
}"#.replace("$appearance", &format!("TableAppearance::{}", table_appearance(&config.appearance))),
        "direction" => r#"use ariadyne_ui::ui::{Title, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        "drawer" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        Drawer {
            DrawerTrigger { style: "padding:0.6rem 1rem;border:1px solid var(--v-border);border-radius:var(--r-pill);cursor:pointer", "View session" }
            DrawerContent {
                DrawerHeader { DrawerTitle { "Open studio" } }
                DrawerDescription { "Friday at three, in the print room." }
                DrawerFooter { DrawerClose { "Done" } }
            }
        }
    }
}"#.to_owned(),
        "focus-session" => r#"use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let initial_minutes = $duration as u32 / 60;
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
}"#.replace("$duration", &format!("{:?}", duration(&config.secondary))),
        "hover-card" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    rsx! {
        HoverCard {
            HoverCardTrigger {
                href: "avatar",
                style: "display:inline-flex;align-items:center;min-height:36px;padding:0.25rem 0.5rem",
                "Explore Avatar"
            }
            HoverCardContent { appearance: $appearance,
                strong { "Avatar" }
                p { "Show a portrait or fall back to initials." }
            }
        }
    }
}"#.replace("$appearance", &format!("HoverCardAppearance::{}", hover_card_appearance(&config.appearance))),
        "invite-card" => r#"use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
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
}"#.to_owned(),
        _ => String::new(),
    }
}
