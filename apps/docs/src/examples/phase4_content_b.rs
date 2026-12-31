//! Live content and layout examples.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, BodySecondary, Button, ButtonOpeningVariant, ButtonShape, ButtonSize,
        ButtonVariant, Icon, IconSize, LinearModal, LinearModalVariant, Meta, MotionDrawer,
        MotionDrawerPanel, MotionDrawerSide, MotionDrawerVariant, Sheet, SheetClose, SheetContent,
        SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle, SheetTrigger, Title,
        icons,
    },
};
use dioxus::prelude::*;
pub(super) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    Some(match name {
        "item" => &ComponentGuide {
            name: "item",
            description: "A notebook ledger, an illustrated collection or an actionable detail. Three readable arrangements for the things you want to keep together.",
            variants: &["default", "selected", "flat"],
            sizes: &[],
            configurable_radius: true,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Layout",
                options: &["ledger", "cover", "detail"],
            }],
            usage: &[
                "Compose ItemTitle and ItemDescription inside ItemContent. The default row is a button, so render the inner parts as spans with Slot. Keep saved state in a signal.",
            ],
            accessibility: &[
                "Keep each actionable row clearly named and avoid nesting interactive controls inside the default button.",
            ],
            related: &["card", "avatar", "badge"],
            rust_exports: &[
                "Item",
                "ItemContent",
                "ItemDescription",
                "ItemGroup",
                "ItemTitle",
                "ItemTrailing",
                "ItemVariant",
                "ItemAppearance",
                "ItemGroupVariant",
                "ItemTrailingVariant",
            ],
            artwork_shape: "pebble-soft",
        },
        "kbd" => &ComponentGuide {
            name: "kbd",
            description: "Formats a key or key combination as a recognizable keyboard instruction.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Platform",
                options: &["mac", "windows"],
            }],
            usage: &["Place each key in a separate Kbd and describe the action alongside it."],
            accessibility: &[
                "Spell out unfamiliar keys. Kbd formats the instruction only, so register shortcuts separately.",
            ],
            related: &["command", "tooltip", "typography"],
            rust_exports: &["Kbd"],
            artwork_shape: "clover-soft",
        },
        "linear-modal" => &ComponentGuide {
            name: "linear-modal",
            description: "Expand a card into an illustrated detail while keeping the image and title in view.",
            variants: &["card", "compact", "centered"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Supply the image, alternative text, title and summary once. The built-in card button opens the full detail with your children.",
            ],
            accessibility: &[
                "Give the trigger a descriptive title and check that Escape returns focus to it.",
            ],
            related: &["dialog", "card"],
            rust_exports: &["LinearModal", "LinearModalVariant"],
            artwork_shape: "daisy-12",
        },
        "marker" => &ComponentGuide {
            name: "marker",
            description: "Separates or annotates a sequence with a short event, status, or time label.",
            variants: &["ok", "danger", "default"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &["Place a Marker between messages to identify a time or status change."],
            accessibility: &[
                "Write the status in text. Add a live region separately if new events need announcing.",
            ],
            related: &["message", "message-scroller", "separator"],
            rust_exports: &["Marker", "MarkerVariant"],
            artwork_shape: "aster-9",
        },
        "message" => &ComponentGuide {
            name: "message",
            description: "Structures a conversational or activity entry with a main content area and supporting description.",
            variants: &["default", "me"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Group a message and its timestamp in MessageContent. Use MessageVariant::Me for outgoing messages.",
            ],
            accessibility: &["Keep messages in reading order and include sender and time in text."],
            related: &["bubble", "attachment", "message-scroller"],
            rust_exports: &[
                "Message",
                "MessageContent",
                "MessageDescription",
                "MessageVariant",
            ],
            artwork_shape: "sunburst-24",
        },
        "message-scroller" => &ComponentGuide {
            name: "message-scroller",
            description: "Keeps a conversation near its latest content while allowing readers to scroll back without being pulled down.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Put MessageScrollerJump inside the scroller. Scroll up before appending a message to see how the reader’s position is preserved.",
            ],
            accessibility: &[
                "Label the conversation and choose which updates to announce. Avoid reading the entire history on each append.",
            ],
            related: &["message", "bubble", "marker"],
            rust_exports: &["MessageScroller", "MessageScrollerJump"],
            artwork_shape: "cloud-3",
        },
        "milestone-path" => &ComponentGuide {
            name: "milestone-path",
            description: "Track a workflow as a journey, a sequence or a compact review of its checkpoints.",
            variants: &["journey", "sequence", "review"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give each step a stable ID. Update the items from your workflow and mark at most one step current or in need of attention.",
            ],
            accessibility: &[
                "Name each stage and keep its state readable without relying on colour. Give a stalled step a specific recovery action.",
            ],
            related: &["activity-feed", "badge"],
            rust_exports: &[
                "Milestone",
                "MilestoneAction",
                "MilestoneDuration",
                "MilestonePath",
                "MilestonePresentation",
                "MilestoneState",
                "MilestoneStatusLabels",
            ],
            artwork_shape: "ribbon-soft",
        },
        "motion-drawer" => &ComponentGuide {
            name: "motion-drawer",
            description: "Open a workspace from the edge of the screen, in a floating panel, as a card stack or as a bottom tray.",
            variants: &["default", "floating", "stack", "bottom"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Edge",
                options: &["start", "end"],
            }],
            usage: &[
                "Use trigger_label for the launcher and title for the panel. Supply panels for a stack of related views.",
            ],
            accessibility: &[
                "Keep the close control available alongside drag dismissal. Check Escape and focus return with a keyboard.",
            ],
            related: &["sheet", "drawer"],
            rust_exports: &[
                "MotionDrawer",
                "MotionDrawerVariant",
                "MotionDrawerSide",
                "ButtonOpeningVariant",
                "MotionDrawerAnimationConfig",
                "MotionDrawerPanel",
                "MotionDrawerEvent",
            ],
            artwork_shape: "pebble-soft",
        },
        "organism-assembly" => &ComponentGuide {
            name: "organism-assembly",
            description: "An interactive studio that gathers floating shapes into six reusable compositions.",
            variants: &["profile", "side-panel", "dock", "chat", "focus", "invite"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Choose an initial composition with default_value. Use the chooser and replay control to watch the parts separate and return.",
            ],
            accessibility: &[
                "Use arrow keys, Home and End to move through the chooser. Keep the controls visible on small screens.",
            ],
            related: &[
                "organism-composition",
                "assembly-part",
                "focus-session",
                "invite-card",
            ],
            rust_exports: &["OrganismAssembly"],
            artwork_shape: "clover-soft",
        },
        "organism-composition" => &ComponentGuide {
            name: "organism-composition",
            description: "Combine existing ARIADYNE controls into an interactive profile, panel, dock, conversation, timer, invitation or dashboard.",
            variants: &[
                "chat",
                "profile",
                "side-panel",
                "dock",
                "focus",
                "invite",
                "dashboard",
            ],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Choose a layout with kind. Supply items for task views or participants for an invitation. Listen to on_action to connect the controls to your application.",
            ],
            accessibility: &[
                "Keep controls inert during assembly and reachable by keyboard once they arrive.",
            ],
            related: &[
                "organism-assembly",
                "assembly-part",
                "focus-session",
                "invite-card",
            ],
            rust_exports: &[
                "ActionDock",
                "CompactDashboard",
                "ConversationPanel",
                "FocusSession",
                "InviteCard",
                "OrganismComposition",
                "ProfileCard",
                "WorkSidePanel",
                "OrganismKind",
                "OrganismItem",
                "OrganismMessageFrom",
                "OrganismMessage",
                "OrganismRsvp",
                "OrganismParticipant",
                "OrganismState",
                "OrganismActionKind",
                "OrganismAction",
                "AssemblyParticleSeed",
                "AssemblyParticleMotion",
                "AssemblyPartFrame",
            ],
            artwork_shape: "daisy-12",
        },
        "profile-card" => &ComponentGuide {
            name: "profile-card",
            description: "A compact profile with identity, a short introduction and follow-up actions.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Set name, initials and description on the standalone card. Connect on_action to persist follow or save actions.",
            ],
            accessibility: &[
                "Use a readable name beside the initials and keep action buttons keyboard accessible.",
            ],
            related: &["organism-assembly", "organism-composition"],
            rust_exports: &["ProfileCard"],
            artwork_shape: "aster-9",
        },
        "resizable" => &ComponentGuide {
            name: "resizable",
            description: "Divides a region into panels whose relative sizes can be adjusted with a separator.",
            variants: &["vertical", "horizontal"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Alternate panels and handles inside ResizablePanelGroup. Set minimum sizes to protect each pane’s content.",
            ],
            accessibility: &[
                "Keep the focusable separator and label it. Try resizing with the arrow keys.",
            ],
            related: &["scroll-area", "sidebar", "separator"],
            rust_exports: &[
                "ResizableHandle",
                "ResizablePanel",
                "ResizablePanelGroup",
                "ResizableOrientation",
                "ResizeTrigger",
                "PanelConstraints",
                "SeparatorAriaValues",
            ],
            artwork_shape: "sunburst-24",
        },
        "sheet" => &ComponentGuide {
            name: "sheet",
            description: "Opens a side surface for focused secondary content while the current page remains in place.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Side",
                options: &["end", "start"],
            }],
            usage: &[
                "Keep SheetTrigger and SheetContent under the same Sheet. Choose a logical edge with SheetSide so the panel follows reading direction.",
            ],
            accessibility: &[
                "Include SheetTitle and a clear close action. Preserve the built-in focus handling.",
            ],
            related: &["drawer", "dialog", "sidebar"],
            rust_exports: &[
                "Sheet",
                "SheetClose",
                "SheetContent",
                "SheetDescription",
                "SheetFooter",
                "SheetHeader",
                "SheetOverlay",
                "SheetPortal",
                "SheetTitle",
                "SheetTrigger",
                "SheetSide",
                "Direction",
            ],
            artwork_shape: "cloud-3",
        },
        "swapy" => &ComponentGuide {
            name: "swapy",
            description: "Reorder cards with a drag handle or keyboard controls.",
            variants: &["grid", "list"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Give every SwapyItem a stable ID and label. Use order and on_order_change to save a controlled order in a signal.",
            ],
            accessibility: &[
                "Keep the labelled handles available for keyboard reordering and test that focus follows the moved card.",
            ],
            related: &["card", "bento-grid"],
            rust_exports: &["Swapy", "SwapyItem", "SwapyVariant"],
            artwork_shape: "ribbon-soft",
        },
        "table" => &ComponentGuide {
            name: "table",
            description: "Present records as a compact ledger, detailed rows or a side-by-side comparison.",
            variants: &["ledger", "rich", "comparison"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Wrap Table in TableContainer for narrow screens. Use numeric on both the header and cells to align counts.",
            ],
            accessibility: &[
                "Give the table a caption and scope column headers so readers can associate each value with its heading.",
            ],
            related: &["pagination", "chart", "scroll-area"],
            rust_exports: &[
                "Table",
                "TableBody",
                "TableCaption",
                "TableCell",
                "TableContainer",
                "TableFooter",
                "TableHead",
                "TableHeader",
                "TableRow",
                "TableAppearance",
            ],
            artwork_shape: "pebble-soft",
        },
        "tooltip" => &ComponentGuide {
            name: "tooltip",
            description: "Precise ink callouts, useful keyboard hints and small paper annotations. Short explanations that appear where attention already is.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Appearance",
                options: &["callout", "shortcut", "annotation"],
            }],
            usage: &[
                "Mount TooltipProvider once around the app. Pair a focusable trigger with short TooltipContent inside Tooltip.",
            ],
            accessibility: &[
                "Name the trigger independently and keep essential instructions visible even when the hint is closed.",
            ],
            related: &["popover", "hover-card", "icon"],
            rust_exports: &[
                "Tooltip",
                "TooltipContent",
                "TooltipPortal",
                "TooltipProvider",
                "TooltipTrigger",
                "TooltipAppearance",
            ],
            artwork_shape: "clover-soft",
        },
        "tree" => &ComponentGuide {
            name: "tree",
            description: "Browse nested files with independent disclosure and selection controls.",
            variants: &[
                "branch-ledger",
                "loading-branch",
                "empty-branch",
                "failed-branch",
            ],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Keep expanded_ids and selected_id in separate signals. Assign stable IDs and supply children when their folder is ready.",
            ],
            accessibility: &[
                "Name the list and retain its labelled disclosure buttons. Opening a folder and selecting a file are separate actions.",
            ],
            related: &["item", "collapsible", "icon"],
            rust_exports: &["Tree", "TreeNodeKind", "TreeNodeStatus", "TreeNode"],
            artwork_shape: "daisy-12",
        },
        "typography" => &ComponentGuide {
            name: "typography",
            description: "Provides text roles for headings, body copy, metadata, values, and identifiers.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Paragraph",
                options: &["lead", "body"],
            }],
            usage: &[
                "Choose named roles for headings, paragraphs, metadata and identifiers. Compare Lead with Body at the same width.",
            ],
            accessibility: &[
                "Choose heading levels according to the document outline. Preserve paragraph and code semantics when changing appearance.",
            ],
            related: &["label", "card", "code-block"],
            rust_exports: &[
                "Body",
                "BodySecondary",
                "Caps",
                "ControlText",
                "Display",
                "Hero",
                "Identifier",
                "Lead",
                "Meta",
                "SectionTitle",
                "Title",
                "Typography",
                "Value",
            ],
            artwork_shape: "aster-9",
        },
        "work-side-panel" => &ComponentGuide {
            name: "work-side-panel",
            description: "A compact project panel for checking off tasks alongside the main workspace.",
            variants: &[],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[],
            usage: &[
                "Pass a short list of OrganismItem values with stable IDs. Connect on_state_change to keep progress outside the panel.",
            ],
            accessibility: &[
                "Write distinct task labels and keep the native controls available to keyboard users.",
            ],
            related: &["organism-assembly", "organism-composition"],
            rust_exports: &["WorkSidePanel"],
            artwork_shape: "sunburst-24",
        },
        _ => return None,
    })
}

fn item_variant(value: &str) -> &'static str {
    match value {
        "selected" => "Selected",
        "flat" => "Flat",
        _ => "Default",
    }
}

fn item_appearance(value: &str) -> &'static str {
    match value {
        "cover" => "Cover",
        "detail" => "Detail",
        _ => "Ledger",
    }
}

fn linear_modal_variant(value: &str) -> &'static str {
    match value {
        "compact" => "Compact",
        "centered" => "Centered",
        _ => "Card",
    }
}

fn marker_variant(value: &str) -> &'static str {
    match value {
        "ok" => "Ok",
        "danger" => "Danger",
        _ => "Default",
    }
}

fn message_variant(value: &str) -> &'static str {
    match value {
        "me" => "Me",
        _ => "Default",
    }
}

fn milestone_presentation(value: &str) -> &'static str {
    match value {
        "sequence" => "Sequence",
        "review" => "Review",
        _ => "Journey",
    }
}

fn motion_drawer_variant(value: &str) -> &'static str {
    match value {
        "floating" => "Floating",
        "stack" => "Stack",
        "bottom" => "Bottom",
        _ => "Default",
    }
}

fn motion_drawer_side(value: &str) -> &'static str {
    match value {
        "end" => "End",
        _ => "Start",
    }
}

fn organism_kind(value: &str) -> &'static str {
    match value {
        "side-panel" => "SidePanel",
        "dock" => "Dock",
        "chat" => "Chat",
        "focus" => "Focus",
        "invite" => "Invite",
        "dashboard" => "Dashboard",
        _ => "Profile",
    }
}

fn resizable_orientation(value: &str) -> &'static str {
    match value {
        "vertical" => "Vertical",
        _ => "Horizontal",
    }
}

fn sheet_side(value: &str) -> &'static str {
    match value {
        "start" => "Start",
        _ => "End",
    }
}

fn swapy_variant(value: &str) -> &'static str {
    match value {
        "grid" => "Grid",
        _ => "List",
    }
}

fn table_appearance(value: &str) -> &'static str {
    match value {
        "rich" => "Rich",
        "comparison" => "Comparison",
        _ => "Ledger",
    }
}

fn tooltip_appearance(value: &str) -> &'static str {
    match value {
        "shortcut" => "Shortcut",
        "annotation" => "Annotation",
        _ => "Callout",
    }
}

pub(super) fn code(name: &str, config: &PreviewConfig) -> String {
    let body = match name {
        "item" => r##"let mut selected = use_signal(|| 0usize);
let mut kept = use_signal(Vec::<usize>::new);
let notes = [
    ("Morning plan", "A gentle start to the day"),
    ("Colour study", "Shapes and colours to revisit"),
    ("Field notes", "Small observations from outside"),
];
let appearance = APP;
let span_slot = |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } };
let article_slot = |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } };

rsx! {
    section { class: "v-item-example", "data-appearance": match appearance {
        ItemAppearance::Ledger => "ledger", ItemAppearance::Cover => "cover", ItemAppearance::Detail => "detail",
    },
        header { span { "FROM THE NOTEBOOK" } h3 { "Good things, kept together." } }
        ItemGroup { class: "v-item-example__list", "data-morph": "none", "data-flow": "off",
            for (index, (title, description)) in notes.iter().enumerate() {
                {
                    let active = selected() == index;
                    let is_kept = kept().contains(&index);
                    let variant = match VAR {
                        ItemVariant::Selected => ItemVariant::Selected,
                        ItemVariant::Flat if !active => ItemVariant::Flat,
                        _ if active => ItemVariant::Selected,
                        _ => ItemVariant::Default,
                    };
                    let body = rsx! {
                        span { class: "v-item-example__index", aria_hidden: "true", {format!("{:02}", index + 1)} }
                        if appearance == ItemAppearance::Cover {
                            svg { class: "v-item-example__cover", view_box: "0 0 160 110", aria_hidden: "true",
                                rect { width: "160", height: "110", rx: "12", fill: "var(--v-blue-soft)" }
                                circle { cx: "47", cy: "39", r: "23", fill: "var(--v-pink)" }
                                path { d: "M20 94Q65 28 143 70", stroke: "var(--v-text)", fill: "none" }
                            }
                        }
                        ItemContent { r#as: span_slot,
                            ItemTitle { r#as: span_slot, "{title}" }
                            ItemDescription { r#as: span_slot, "{description}" }
                        }
                    };
                    if appearance == ItemAppearance::Detail {
                        rsx! {
                            Item { key: "{title}", r#as: article_slot, appearance, variant, RADIUS
                                div { class: "v-item-example__detail-content", {body} }
                                div { class: "v-item-example__actions",
                                    Button { aria_pressed: if active { "true" } else { "false" },
                                        onclick: move |_| selected.set(index),
                                        if active { "Selected" } else { "Select note" }
                                    }
                                    Button { aria_pressed: if is_kept { "true" } else { "false" },
                                        onclick: move |_| {
                                            let mut list = kept.write();
                                            if let Some(pos) = list.iter().position(|n| *n == index) { list.remove(pos); }
                                            else { list.push(index); }
                                        },
                                        if is_kept { "Kept" } else { "Keep" }
                                    }
                                }
                            }
                        }
                    } else {
                        rsx! {
                            Item { key: "{title}", appearance, variant, RADIUS
                                aria_pressed: if active { "true" } else { "false" },
                                onclick: move |_| selected.set(index),
                                {body}
                            }
                        }
                    }
                }
            }
        }
        p { role: "status", {format!("Selected: {}", notes[selected()].0)} }
    }
}"##
            .replace("VAR", &format!("ItemVariant::{}", item_variant(&config.variant)))
            .replace("APP", &format!("ItemAppearance::{}", item_appearance(&config.appearance)))
            .replace("RADIUS", &config.radius.map(|value| format!("radius: ControlRadius::{value:?},")).unwrap_or_default()),
        "kbd" => r##"let mac = APP;

rsx! {
    p { "Open search with " Kbd { if mac { "Command" } else { "Ctrl" } } " + " Kbd { "K" } "." }
}"##
            .replace("APP", &format!("{}", config.appearance != "windows")),
        "linear-modal" => r##"rsx! {
    LinearModal {
        title: "Evening light", description: "Open the colour study",
        src: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 300 160'%3E%3Crect width='300' height='160' fill='%237e94ac'/%3E%3Ccircle cx='200' cy='90' r='46' fill='%23ffd78c'/%3E%3C/svg%3E",
        alt: "A gold sun against a blue sky", variant: VAR,
        p { "A warm circle balances the cool evening sky." }
    }
}"##
            .replace("VAR", &format!("LinearModalVariant::{}", linear_modal_variant(&config.variant))),
        "marker" => r##"let label = match VAR {
    MarkerVariant::Ok => "All changes saved",
    MarkerVariant::Danger => "Connection needs attention",
    MarkerVariant::Default => "Updated a moment ago",
};

rsx! {
    Marker { variant: VAR, Icon { icon: icons::CHECK, aria_hidden: "true" } span { "{label}" } }
}"##
            .replace("VAR", &format!("MarkerVariant::{}", marker_variant(&config.variant))),
        "message" => r##"let sender = if VAR == MessageVariant::Me { "You" } else { "Ariadyne" };

rsx! {
    Message { variant: VAR,
        Avatar { variant: AvatarVariant::Pink, aria_hidden: "true", AvatarFallback { if VAR == MessageVariant::Me { "You" } else { "AR" } } }
        MessageContent {
            div { class: "v-bubble", "Let’s start with the reading list." }
            MessageDescription { "{sender} · 09:41" }
        }
    }
}"##
            .replace("VAR", &format!("MessageVariant::{}", message_variant(&config.variant))),
        "message-scroller" => r##"use ariadyne_ui::ui::Meta;

let initial = [
    "I made a place for the notes from our walk.",
    "Let’s put the river sketches there, too.",
    "The rough sketches are worth keeping.",
    "I’ll add the first one after lunch.",
];
let mut count = use_signal(|| initial.len());

rsx! {
    div { style: "display:grid;justify-items:start;gap:16px;width:100%;min-width:0;",
        MessageScroller { aria_label: "Field notes conversation", style: "height:240px;width:100%;",
            for index in 0..count() {
                {
                    let note = index + 1;
                    let me = index % 2 == 1;
                    let sender = if me { "You" } else { "Sam" };
                    let text = initial.get(index).map(|text| (*text).to_owned())
                        .unwrap_or_else(|| format!("New thought {note}: keep what matters."));
                    rsx! {
                        Message {
                            key: "{note}",
                            variant: if me { MessageVariant::Me } else { MessageVariant::Default },
                            style: "min-height:64px;",
                            MessageContent {
                                Body { style: "margin:0;", "{text}" }
                                MessageDescription { "{sender} · note {note}" }
                            }
                        }
                    }
                }
            }
            MessageScrollerJump {}
        }
        Button { onclick: move |_| count += 1, "Add a message" }
        Meta { role: "status", "{count()} messages" }
        Meta { "Scroll up before adding a message to try Jump to latest." }
    }
}"##.to_owned(),
        "milestone-path" => r##"struct ProjectStep {
    title: &'static str,
    description: &'static str,
    details: Option<&'static str>,
    steps: &'static [&'static str],
}

let project = [
    ProjectStep {
        title: "Find the right question",
        description: "Gather the notes and constraints.",
        details: Some("Three notes and one constraint shaped the brief."),
        steps: &[],
    },
    ProjectStep {
        title: "Make a first version",
        description: "Make the open questions easier to see.",
        details: None,
        steps: &["Sketch the outline", "Write the draft", "Tidy the wording"],
    },
    ProjectStep {
        title: "Invite a fresh perspective",
        description: "Make room for feedback.",
        details: Some("Two people read it; one question changed the ending."),
        steps: &[],
    },
    ProjectStep {
        title: "Bring it into the day",
        description: "Keep what is useful.",
        details: None,
        steps: &[],
    },
];
let total = project.len();

let now = || {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::UNIX_EPOCH
            .elapsed()
            .unwrap_or_default()
            .as_secs_f64()
            * 1000.0
    }
};
let seeded_progress = || vec![252_000.0];
let seeded_timer = move || (83_000.0, Some(now()));
let mut completed = use_signal(seeded_progress);
let mut timer = use_signal(seeded_timer);
let mut selected = use_signal(|| None::<(String, usize)>);
let mut run = use_signal(|| 0usize);
#[cfg(target_arch = "wasm32")]
let mut root = use_signal(|| None::<web_sys::Element>);

let sample_elapsed = move || {
    let (elapsed, started_at) = *timer.peek();
    elapsed + started_at.map_or(0.0, |start| (now() - start).max(0.0))
};
let retry = use_callback(move |()| {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;

        let index = completed.peek().len();
        let selector = format!(
            "[data-milestone-id='milestone-{index}'] [data-slot='milestone-path-title'] button"
        );
        // Move focus within the row before its retry button is removed.
        if let Some(title) = root
            .peek()
            .as_ref()
            .and_then(|el| el.query_selector(&selector).ok().flatten())
            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = title.focus();
        }
    }
    timer.write().1 = Some(now());
});

let progress = completed.read();
let cur = progress.len();
let finished = cur == total;
let (elapsed_ms, started_at) = timer();
let is_failed = !finished && started_at.is_none();

let items: Vec<Milestone> = project
    .iter()
    .enumerate()
    .map(|(index, def)| {
        let steps: Vec<Milestone> = def
            .steps
            .iter()
            .enumerate()
            .map(|(step, title)| {
                let id = format!("milestone-{index}-{step}");
                if index < cur || (index == cur && step == 0) {
                    Milestone::complete(id, rsx! { "{title}" })
                } else if index == cur && step == 1 && !is_failed {
                    Milestone::current(id, rsx! { "{title}" })
                } else {
                    Milestone::upcoming(id, rsx! { "{title}" })
                }
            })
            .collect();

        let id = format!("milestone-{index}");
        let mut item = if let Some(&elapsed_ms) = progress.get(index) {
            let mut m = Milestone::complete(id, rsx! { "{def.title}" });
            m.duration = Some(MilestoneDuration::Frozen { elapsed_ms });
            m
        } else if index > cur {
            Milestone::upcoming(id, rsx! { "{def.title}" })
        } else if is_failed {
            let mut m = Milestone::needs(
                id,
                rsx! { "{def.title}" },
                MilestoneAction {
                    label: "Try again".to_string(),
                    on_action: retry,
                },
            );
            m.meta = Some(rsx! { "The draft could not be saved." });
            m.duration = Some(MilestoneDuration::Frozen { elapsed_ms });
            m
        } else {
            let mut m = Milestone::current(id, rsx! { "{def.title}" });
            m.duration = started_at.map(|started_at| MilestoneDuration::Running {
                started_at,
                elapsed_ms: Some(elapsed_ms),
            });
            m
        };
        item.description = Some(rsx! { "{def.description}" });
        item.details = def.details.map(|text| rsx! { "{text}" });
        item.steps = steps;
        item
    })
    .collect();

let selection = selected();
let selected_detail = selection.as_ref().and_then(|(id, revision)| {
    items
        .iter()
        .flat_map(|item| std::iter::once(item).chain(&item.steps))
        .find(|item| item.id == *id)
        .map(|item| (item.title.clone(), item.description.clone(), *revision))
});
debug_assert_eq!(selection.is_some(), selected_detail.is_some());
let selected_title = selected_detail.as_ref().map(|(title, _, _)| title.clone());
rsx! {
    div {
        onmounted: move |event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            root.set(event.data().downcast::<web_sys::Element>().cloned());
            #[cfg(not(target_arch = "wasm32"))]
            let _ = event;
        },
        for (run_id, items) in [(run(), items)] {
            MilestonePath {
                key: "{run_id}",
                title: Some(rsx! { "From a thought to a useful thing" }),
                description: Some(rsx! { "Four moments in a small creative project." }),
                presentation: Some(VAR),
                items,
                on_milestone_select: move |id: String| {
                    let revision = selected.peek().as_ref().map_or(0, |(_, revision)| revision + 1);
                    selected.set(Some((id, revision)));
                },
            }
        }
        for (title, description, revision) in selected_detail.into_iter() {
            div {
                key: "{revision}",
                tabindex: "-1",
                role: "region",
                aria_label: "Selected milestone",
                onmounted: move |event: MountedEvent| async move {
                    let _ = event.data().set_focus(true).await;
                },
                strong { {title} }
                if let Some(description) = description {
                    p { {description} }
                }
                Meta { "Selection opens this local detail; it does not change progress." }
            }
        }
        div {
            Button {
                disabled: is_failed,
                onclick: move |_| {
                    let index = completed.peek().len();
                    if index == total {
                        completed.set(Vec::new());
                        timer.set((0.0, Some(now())));
                        selected.set(None);
                        run += 1;
                    } else {
                        completed.write().push(sample_elapsed());
                        timer.set((0.0, (index + 1 < total).then(now)));
                    }
                },
                if finished {
                    "Start again"
                } else {
                    "Complete this milestone"
                }
            }
            Button {
                variant: ButtonVariant::Secondary,
                disabled: finished || is_failed,
                onclick: move |_| timer.set((sample_elapsed(), None)),
                "Fail this step"
            }
            Button {
                variant: ButtonVariant::Ghost,
                onclick: move |_| {
                    completed.set(seeded_progress());
                    timer.set(seeded_timer());
                    selected.set(None);
                    run += 1;
                },
                "Reset"
            }
            Meta { role: "status",
                "{cur} of {total} completed"
                if let Some(title) = selected_title {
                    " · Selected: "
                    {title}
                }
            }
        }
    }
}"##
            .replace("VAR", &format!("MilestonePresentation::{}", milestone_presentation(&config.variant))),
        "motion-drawer" => {
            if config.variant == "stack" {
                r##"let mut open = use_signal(|| false);
let mut selected = use_signal(|| Some("0".to_string()));

rsx! {
    MotionDrawer {
        open,
        on_open_change: move |v| open.set(v),
        variant: MotionDrawerVariant::Stack,
        side: APP,
        width: Some(540.0),
        title: "The field guide",
        description: "Each chapter has its own card. Choose one to bring it forward.",
        trigger_label: "Choose a chapter",
        button_opening_variants: ButtonOpeningVariant::Push,
        value: selected(),
        on_value_change: move |v| selected.set(v),
        panels: Some(vec![
            MotionDrawerPanel::new("0", "Overview", rsx! { p { "A quiet starting point." } }),
            MotionDrawerPanel::new("1", "Shapes", rsx! { p { "Soft corners and organic contours." } }),
            MotionDrawerPanel::new("2", "Motion", rsx! { p { "Springs that show what changed." } }),
        ]),
    }
}"##
                .replace("APP", &format!("MotionDrawerSide::{}", motion_drawer_side(&config.appearance)))
            } else if config.variant == "default" {
                r##"use ariadyne_ui::ui::{Meta, Title};

let mut open = use_signal(|| false);
let mut selected = use_signal(|| 0usize);
let chapters = ["Overview", "Shapes", "Motion", "Principles"];
let chapter = chapters[selected()];

rsx! {
    MotionDrawer {
        open,
        on_open_change: move |value| open.set(value),
        variant: MotionDrawerVariant::Default,
        side: APP,
        title: "Chapters",
        trigger_label: "Explore chapters",
        width: Some(300.0),
        nav { aria_label: "Example chapters", style: "display:grid;gap:6px;padding-block:8px;",
            for (index, name) in chapters.iter().enumerate() {
                Button {
                    key: "{name}",
                    variant: ButtonVariant::Ghost,
                    shape: ButtonShape::Card,
                    style: if selected() == index {
                        "justify-content:flex-start;width:100%;font-weight:600;"
                    } else {
                        "justify-content:flex-start;width:100%;font-weight:400;"
                    },
                    aria_current: (selected() == index).then_some("page"),
                    onclick: move |_| {
                        selected.set(index);
                        open.set(false);
                    },
                    "{name}"
                }
            }
        }
    }
    section { aria_label: "Selected chapter",
        Meta { "THE FIELD GUIDE" }
        Title { "{chapter}" }
        Meta { role: "status", "{chapter} is open." }
    }
}"##
                .replace("APP", &format!("MotionDrawerSide::{}", motion_drawer_side(&config.appearance)))
            } else if config.variant == "floating" {
                r##"let mut open = use_signal(|| false);
let mut pinned = use_signal(|| false);
let mut notifications = use_signal(|| false);
rsx! {
    MotionDrawer {
        open, on_open_change: move |v| open.set(v),
        variant: MotionDrawerVariant::Floating, side: APP,
        title: "A small thought", trigger_label: "Open quick actions",
        Button { aria_pressed: if pinned() { "true" } else { "false" },
            onclick: move |_| pinned.toggle(), if pinned() { "Unpin note" } else { "Pin note" }
        }
        Button { aria_pressed: if notifications() { "true" } else { "false" },
            onclick: move |_| notifications.toggle(), "Notifications"
        }
        Button { onclick: move |_| open.set(false), "Done" }
    }
    p { role: "status", {format!("Note {} · Notifications {}.", if pinned() { "pinned" } else { "unpinned" }, if notifications() { "on" } else { "off" })} }
}"##
                .replace("APP", &format!("MotionDrawerSide::{}", motion_drawer_side(&config.appearance)))
            } else {
                r##"let mut open = use_signal(|| false);
let mut layout = use_signal(|| "Notebook");
rsx! {
    MotionDrawer {
        open, on_open_change: move |v| open.set(v),
        variant: MotionDrawerVariant::Bottom, side: APP,
        title: "Make room for your ideas", trigger_label: "Change layout",
        div { role: "group", aria_label: "Note layout",
            for name in ["Notebook", "Cards", "Focus"] {
                Button { key: "{name}", aria_pressed: if layout() == name { "true" } else { "false" },
                    onclick: move |_| { layout.set(name); open.set(false); }, "{name}"
                }
            }
        }
    }
    p { role: "status", "{layout()} layout selected." }
}"##
                .replace("APP", &format!("MotionDrawerSide::{}", motion_drawer_side(&config.appearance)))
            }
        }
        "organism-assembly" => r##"rsx! {
    OrganismAssembly { default_value: VAR }
}"##
            .replace("VAR", &format!("OrganismKind::{}", organism_kind(&config.variant))),
        "organism-composition" => r##"rsx! {
    OrganismComposition { kind: VAR, assembled: true }
}"##
            .replace("VAR", &format!("OrganismKind::{}", organism_kind(&config.variant))),
        "profile-card" => r##"rsx! {
    ProfileCard { name: "Mira Chen", initials: "MC", description: "Field illustrator" }
}"##.to_owned(),
        "resizable" => r##"rsx! {
    ResizablePanelGroup { orientation: VAR, style: "height:280px;min-width:0",
        ResizablePanel { default_size: "35%", min_size: "20%",
            div { style: "padding:20px", strong { "Notes" } p { "Morning pages" } p { "Reading list" } }
        }
        ResizableHandle { aria_label: "Resize notebook panels" }
        ResizablePanel { default_size: "65%", min_size: "25%",
            div { style: "padding:20px", strong { "Room to think" } p { "Drag the handle, or focus it and use the arrow keys, to adjust your space." } }
        }
    }
}"##
            .replace("VAR", &format!("ResizableOrientation::{}", resizable_orientation(&config.variant))),
        "sheet" => r##"use ariadyne_ui::ui::Meta;
use ariadyne_ui::Slot;
let side = APP;
let mut open = use_signal(|| false);
let mut saved = use_signal(|| false);
rsx! {
    div { style: "display:grid;justify-items:start;gap:12px;",
        Sheet { open, on_open_change: move |v| open.set(v),
            SheetTrigger {
                r#as: move |slot: Slot| rsx! {
                    Button { attributes: slot.attributes, {slot.children} }
                },
                "Open reading list"
            }
            SheetContent { side,
                SheetHeader {
                    div { style: "display:grid;gap:4px;",
                        SheetTitle { "Reading list" }
                        SheetDescription { "Two essays saved for later reading." }
                    }
                    SheetClose {
                        r#as: move |slot: Slot| rsx! {
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Ghost,
                                aria_label: "Close reading list",
                                attributes: slot.attributes,
                                {slot.children}
                            }
                        },
                        AnimatedIcon { icon: icons::X, size: IconSize::Sm }
                        "Close"
                    }
                }
                div { style: "display:grid;gap:10px;",
                    BodySecondary { style: "margin:0;", "1. Soft corners and tactile surfaces" }
                    BodySecondary { style: "margin:0;", "2. Physics that match human attention" }
                }
                SheetFooter {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| saved.toggle(),
                        if saved() { "Marked read" } else { "Mark all read" }
                    }
                    SheetClose {
                        r#as: move |slot: Slot| rsx! {
                            Button {
                                variant: ButtonVariant::Default,
                                size: ButtonSize::Sm,
                                attributes: slot.attributes,
                                {slot.children}
                            }
                        },
                        "Done"
                    }
                }
            }
        }
        Meta { role: "status", aria_live: "polite",
            if saved() { "All essays marked read." } else { "2 essays unread." }
        }
    }
}"##
            .replace("APP", &format!("SheetSide::{}", sheet_side(&config.appearance))),
        "swapy" => r##"let mut order = use_signal(Vec::<String>::new);
let items = [
    ("Collect", SignatureShape::Daisy12, ShapeArtworkTone::Pink),
    ("Connect", SignatureShape::CloverSoft, ShapeArtworkTone::Olive),
    ("Continue", SignatureShape::PebbleSoft, ShapeArtworkTone::Blue),
    ("Grow", SignatureShape::Petal7, ShapeArtworkTone::Yellow),
].into_iter().map(|(label, name, tone)| SwapyItem {
    id: label.into(), label: label.into(),
    content: rsx! { ShapeArtwork { name, tone, width: "100", height: "100", aria_hidden: "true" } },
}).collect::<Vec<_>>();

rsx! {
    div { style: "display:grid;gap:16px;width:100%",
        Swapy { items, variant: VAR, order, on_order_change: move |next| order.set(next) }
        Button { variant: ButtonVariant::Secondary, onclick: move |_| order.set(vec!["Collect".into(), "Connect".into(), "Continue".into(), "Grow".into()]), "Restore original order" }
    }
}"##
            .replace("VAR", &format!("SwapyVariant::{}", swapy_variant(&config.variant))),
        "table" => r##"rsx! {
    TableContainer {
        Table { appearance: VAR,
            TableCaption { "Library loans" }
            TableHeader { TableRow {
                TableHead { scope: "col", "Reader" }
                TableHead { scope: "col", numeric: true, "Books" }
            } }
            TableBody {
                for (reader, books) in [("Sam", 3), ("Mira", 5)] {
                    TableRow { key: "{reader}",
                        TableCell { "{reader}" }
                        TableCell { numeric: true, "{books}" }
                    }
                }
            }
        }
    }
}"##
            .replace("VAR", &format!("TableAppearance::{}", table_appearance(&config.variant))),
        "tooltip" => r##"rsx! {
    TooltipProvider {
        Tooltip {
            TooltipTrigger {
                style: "display:inline-flex;align-items:center;min-height:36px;padding:0.25rem 0.75rem",
                "Reading time"
            }
            TooltipContent { appearance: APP, "Estimated at 200 words per minute" }
        }
    }
}"##
            .replace("APP", &format!("TooltipAppearance::{}", tooltip_appearance(&config.appearance))),
        "tree" => match config.variant.as_str() {
            "loading-branch" => r##"let mut expanded = use_signal(|| vec!["notes".to_string(), "inbox".to_string()]);
let mut selected = use_signal(|| Some("welcome".to_string()));
let nodes = vec![
    TreeNode {
        children: Some(vec![TreeNode::file("welcome", "welcome.md")]),
        ..TreeNode::folder("notes", "Notes")
    },
    TreeNode {
        status: TreeNodeStatus::Loading,
        message: Some("Waiting for this example to supply notes…".to_string()),
        ..TreeNode::folder("inbox", "Incoming notes")
    },
];

rsx! {
    Tree {
        aria_label: "Loading branch example",
        nodes,
        expanded_ids: expanded,
        selected_id: selected,
        on_expanded_change: move |(id, open): (String, bool)| {
            let mut ids = expanded.write();
            if open {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            } else {
                ids.retain(|v| v != &id);
            }
        },
        on_selection_change: move |id| selected.set(Some(id)),
    }
}"##.to_owned(),
            "empty-branch" => r##"let mut expanded = use_signal(|| vec!["notes".to_string(), "inbox".to_string()]);
let mut selected = use_signal(|| Some("welcome".to_string()));
let nodes = vec![
    TreeNode {
        children: Some(vec![TreeNode::file("welcome", "welcome.md")]),
        ..TreeNode::folder("notes", "Notes")
    },
    TreeNode {
        children: Some(Vec::new()),
        ..TreeNode::folder("inbox", "Empty archive")
    },
];

rsx! {
    Tree {
        aria_label: "Empty branch example",
        nodes,
        expanded_ids: expanded,
        selected_id: selected,
        on_expanded_change: move |(id, open): (String, bool)| {
            let mut ids = expanded.write();
            if open {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            } else {
                ids.retain(|v| v != &id);
            }
        },
        on_selection_change: move |id| selected.set(Some(id)),
    }
}"##.to_owned(),
            "failed-branch" => r##"let mut expanded = use_signal(|| vec!["notes".to_string(), "inbox".to_string()]);
let mut selected = use_signal(|| Some("welcome".to_string()));
let mut status = use_signal(|| TreeNodeStatus::Error);
let nodes = vec![
    TreeNode {
        children: Some(vec![TreeNode::file("welcome", "welcome.md")]),
        ..TreeNode::folder("notes", "Notes")
    },
    TreeNode {
        status: status(),
        message: match status() {
            TreeNodeStatus::Error => Some("This example has not supplied its references.".to_string()),
            TreeNodeStatus::Loading => Some("Retrying the local example…".to_string()),
            TreeNodeStatus::Idle => None,
        },
        children: (status() == TreeNodeStatus::Idle)
            .then(|| vec![TreeNode::file("source", "source-note.md")]),
        ..TreeNode::folder("inbox", "Remote references")
    },
];

rsx! {
    Tree {
        aria_label: "Failed branch example",
        nodes,
        expanded_ids: expanded,
        selected_id: selected,
        on_expanded_change: move |(id, open): (String, bool)| {
            let mut ids = expanded.write();
            if open {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            } else {
                ids.retain(|v| v != &id);
            }
        },
        on_selection_change: move |id| selected.set(Some(id)),
        on_retry: move |id: String| {
            if id != "inbox" || *status.peek() == TreeNodeStatus::Loading {
                return;
            }
            status.set(TreeNodeStatus::Loading);
            // Replace with your async fetch, then set Idle and supply children.
            status.set(TreeNodeStatus::Idle);
        },
    }
}"##.to_owned(),
            _ => r##"let mut expanded = use_signal(|| vec!["notes".to_string()]);
let mut selected = use_signal(|| Some("index".to_string()));
let nodes = vec![
    TreeNode {
        children: Some(vec![
            TreeNode {
                trailing: Some(rsx! {
                    IconButton {
                        size: IconButtonSize::Sm,
                        aria_label: "More actions for Index.md",
                        Icon { icon: icons::ELLIPSIS, size: IconSize::Sm, feedback: false }
                    }
                }),
                ..TreeNode::file("index", "Index.md")
            },
            TreeNode::file("map", "Map.svg"),
        ]),
        ..TreeNode::folder("notes", "Notes")
    },
    TreeNode {
        disabled: true,
        ..TreeNode::file("locked", "Locked record")
    },
];

rsx! {
    Tree {
        aria_label: "Notebook",
        nodes,
        expanded_ids: expanded,
        selected_id: selected,
        on_expanded_change: move |(id, open): (String, bool)| {
            let mut ids = expanded.write();
            if open {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            } else {
                ids.retain(|v| v != &id);
            }
        },
        on_selection_change: move |id| selected.set(Some(id)),
    }
}"##.to_owned(),
        },
        "typography" => r##"use ariadyne_ui::ui::{Meta, Title};

let lead = APP;
let paragraph = "Mist settled over the river. We followed the bank until the path opened into a meadow.";
let supporting = "A few notes from the walk, written before the details faded.";

rsx! {
    Typography {
        Caps { "Field journal" }
        Hero {
            r#as: move |slot: ariadyne_ui::Slot| rsx! { h3 { ..slot.attributes, {slot.children} } },
            style: "font-size:clamp(36px,8vw,72px);white-space:normal;",
            "A morning walk"
        }
        Display {
            r#as: move |slot: ariadyne_ui::Slot| rsx! { h4 { ..slot.attributes, {slot.children} } },
            "Along the river"
        }
        SectionTitle {
            r#as: move |slot: ariadyne_ui::Slot| rsx! { h5 { ..slot.attributes, {slot.children} } },
            "Things worth keeping"
        }
        Title {
            r#as: move |slot: ariadyne_ui::Slot| rsx! { h6 { ..slot.attributes, {slot.children} } },
            "First light"
        }
        if lead {
            Lead { "{paragraph}" }
            Body { "{supporting}" }
        } else {
            Body { "{paragraph}" }
            Lead { "{supporting}" }
        }
        BodySecondary { "Cloudy, with breaks in the afternoon." }
        ControlText { "Save entry" }
        Meta { "Updated today at 09:41" }
        Value { "128" }
        Identifier { "entry-07" }
    }
}"##
            .replace("APP", &format!("{}", config.appearance != "body")),
        "work-side-panel" => r##"rsx! {
    WorkSidePanel {}
}"##.to_owned(),
_=>return String::new(), };
    let body = body
        .lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "use ariadyne_ui::ui::*;\nuse dioxus::prelude::*;\n\n#[component]\npub fn Example() -> Element {{\n{body}\n}}\n"
    )
}

/// Renders viewport-fixed drawer, sheet, and linear-modal components inline so their top-layer panels span the real viewport.
pub(super) fn render_inline(name: &str, config: &PreviewConfig, compact: bool) -> Option<Element> {
    match name {
        "linear-modal" => {
            let modal_variant = linear_modal_variant_enum(&config.variant);
            Some(rsx! { LinearModalDemo { modal_variant } })
        }
        "motion-drawer" => {
            let side = if config.appearance == "end" {
                MotionDrawerSide::End
            } else {
                MotionDrawerSide::Start
            };
            Some(match config.variant.as_str() {
                "floating" => rsx! { FloatingDrawerExample { side, compact } },
                "stack" => rsx! { StackedDrawerExample { side, compact } },
                "bottom" => rsx! { BottomDrawerExample { side, compact } },
                _ => rsx! { ChapterDrawerExample { side, compact } },
            })
        }
        "sheet" => {
            let side = if config.appearance == "start" {
                SheetSide::Start
            } else {
                SheetSide::End
            };
            Some(rsx! { SheetExample { side } })
        }
        _ => None,
    }
}

fn linear_modal_variant_enum(value: &str) -> LinearModalVariant {
    match value {
        "compact" => LinearModalVariant::Compact,
        "centered" => LinearModalVariant::Centered,
        _ => LinearModalVariant::Card,
    }
}

fn encode_svg_data_uri(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len() + 64);
    out.push_str("data:image/svg+xml,");
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for byte in svg.bytes() {
        let unreserved = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if unreserved {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    out
}

fn linear_study_uris() -> [String; 3] {
    // Keep the illustrated study palette fixed across light and dark themes to match upstream artwork.
    const S0: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 600"><rect width="800" height="600" fill="#aec9d1"/><path d="M0 470Q180 150 370 380T800 290V600H0" fill="#a7b974"/><circle cx="500" cy="210" r="154" fill="#edacc6"/><circle cx="140" cy="90" r="90" fill="#f1d58d"/><path d="M50 500Q270 30 710 480M30 550Q330 90 750 530" fill="none" stroke="#25332d" stroke-width="3"/><path d="M500 110v200M400 210h200" stroke="#25332d" stroke-width="2"/></svg>"##;
    const S1: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 600"><rect width="800" height="600" fill="#eec4ca"/><path d="M110 120Q470 0 620 220T500 540Q140 600 110 120" fill="#adc9d2"/><path d="M-20 480C240-80 520 740 820 70" fill="none" stroke="#25332d" stroke-width="5"/><path d="M-20 510C240-50 520 770 820 100" fill="none" stroke="#25332d" stroke-width="2"/><circle cx="540" cy="375" r="48" fill="#f1d58d"/></svg>"##;
    const S2: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 600"><rect width="800" height="600" fill="#e8d8af"/><path d="M0 0H310Q530 210 310 400T0 600Z" fill="#a7b974"/><path d="M800 0H630Q410 210 630 400T800 600Z" fill="#edacc6"/><path d="M390 0Q620 180 390 400T390 600" fill="none" stroke="#25332d" stroke-width="3"/><circle cx="480" cy="205" r="38" fill="#adc9d2"/></svg>"##;
    [
        encode_svg_data_uri(S0),
        encode_svg_data_uri(S1),
        encode_svg_data_uri(S2),
    ]
}

#[component]
fn LinearModalDemo(modal_variant: LinearModalVariant) -> Element {
    let mut saved = use_signal(Vec::<usize>::new);
    let mode = match modal_variant {
        LinearModalVariant::Centered => "centered",
        LinearModalVariant::Compact => "compact",
        LinearModalVariant::Card => "card",
    };
    let titles = [
        "Room for good ideas",
        "A line worth following",
        "The space between",
    ];
    let alts = [
        "Pink sun and olive hills crossed by fine ink contours",
        "A blue pebble with two looping ink lines and a yellow point",
        "Olive and pink edges framing an open middle and a fine ink line",
    ];
    let images = linear_study_uris();
    let saved_list = saved();
    let saved_count = saved_list.len();

    let render_detail = |index: usize| {
        let is_saved = saved_list.contains(&index);
        let eyebrow = format!("Notebook study ·0{}", index + 1);
        rsx! {
            LinearModal {
                title: titles[index].to_string(),
                eyebrow: Some(eyebrow),
                description: "A quiet place to collect, connect and continue.".to_string(),
                src: images[index].clone(),
                alt: alts[index].to_string(),
                variant: modal_variant,
                p {
                    "Some ideas arrive as fragments. Give them somewhere to land, and a small thread to follow back."
                }
                p { "One clear subject. Two fine lines. Enough space for the next thought." }
                div { style: "display:flex;gap:16px;align-items:center;flex-wrap:wrap;padding:12px 0",
                    Button {
                        variant: ButtonVariant::Accent,
                        aria_pressed: if is_saved { "true" } else { "false" },
                        onclick: move |_| {
                            let mut next = saved.write();
                            if let Some(pos) = next.iter().position(|&v| v == index) {
                                next.remove(pos);
                            } else {
                                next.push(index);
                            }
                        },
                        Icon { icon: icons::BOOKMARK }
                        if is_saved { "Remove study" } else { "Keep this study" }
                    }
                    span { role: "status",
                        if is_saved {
                            "Kept locally in this example."
                        } else {
                            "A local notebook study."
                        }
                    }
                }
            }
        }
    };

    rsx! {
        div {
            class: "v-linear-example",
            "data-mode": mode,
            style: "width:100%;max-width:48rem;box-sizing:border-box;",
            header {
                span { class: "v-dialog-example__eyebrow", "From a glimpse to the whole story" }
                h3 { "A closer look, without losing your place." }
                p {
                    "Open the study. Follow the image and title into the detail, then close to return."
                }
            }
            {render_detail(0)}
            p { role: "status",
                if saved_count > 0 {
                    "{saved_count} "
                    if saved_count == 1 { "study" } else { "studies" }
                    " kept. Your collection stays when you change the view."
                } else {
                    "Open a study to keep it in this sample collection."
                }
            }
        }
    }
}

struct DrawerChapter {
    name: &'static str,
    summary: &'static str,
    detail: &'static str,
    time: &'static str,
}

const DRAWER_CHAPTERS: &[DrawerChapter] = &[
    DrawerChapter {
        name: "Overview",
        summary: "A quiet starting point for the things you collect, connect and make.",
        detail: "Find your way around the library and choose a place to begin.",
        time: "2 min",
    },
    DrawerChapter {
        name: "Shapes",
        summary: "A small family of shapes gives familiar tools a little character.",
        detail: "Explore soft corners, expressive silhouettes and useful combinations.",
        time: "4 min",
    },
    DrawerChapter {
        name: "Motion",
        summary: "Movement shows what changed and helps your attention follow along.",
        detail: "See how entrances, transitions and direct manipulation work together.",
        time: "3 min",
    },
    DrawerChapter {
        name: "Principles",
        summary: "Clear controls, useful feedback and room to make things your own.",
        detail: "Build around readable content, predictable actions and accessible choices.",
        time: "5 min",
    },
];

const DRAWER_FRAME_STYLE: &str =
    "display:grid;justify-items:start;gap:20px;width:100%;min-width:0;";
const DRAWER_SURFACE_STYLE: &str = "display:grid;align-content:start;gap:12px;width:100%;min-width:0;min-height:152px;padding:22px;border:1px solid var(--v-border);border-radius:var(--r-card-sm);background:var(--v-paper);box-sizing:border-box;";
const DRAWER_RECEIPT_STYLE: &str =
    "display:block;min-height:24px;margin:0;color:var(--v-text-2);line-height:1.5;";

#[component]
fn ChapterDrawerExample(side: MotionDrawerSide, compact: bool) -> Element {
    let mut selected = use_signal(|| 0usize);
    let mut open = use_signal(|| false);
    let chapter = &DRAWER_CHAPTERS[selected()];
    rsx! {
        div { style: DRAWER_FRAME_STYLE,
            MotionDrawer {
                open,
                on_open_change: move |v| open.set(v),
                variant: MotionDrawerVariant::Default,
                side,
                title: "Chapters",
                trigger_label: "Explore chapters",
                width: Some(300.0),
                nav { aria_label: "Example chapters", style: "display:grid;gap:6px;padding-block:8px;",
                    for (index, item) in DRAWER_CHAPTERS.iter().enumerate() {
                        Button {
                            key: "{item.name}",
                            variant: ButtonVariant::Ghost,
                            shape: ButtonShape::Card,
                            style: if selected() == index {
                                "justify-content:flex-start;width:100%;font-weight:600;"
                            } else {
                                "justify-content:flex-start;width:100%;font-weight:400;"
                            },
                            aria_current: (selected() == index).then_some("page"),
                            onclick: move |_| {
                                selected.set(index);
                                open.set(false);
                            },
                            "{item.name}"
                        }
                    }
                }
            }
            section { aria_label: "Selected chapter", style: DRAWER_SURFACE_STYLE,
                Meta { "THE FIELD GUIDE" }
                Title { style: "margin:0;", "{chapter.name}" }
                if !compact {
                    BodySecondary { style: "margin:0;", "{chapter.summary}" }
                }
                Meta { role: "status", aria_live: "polite", style: DRAWER_RECEIPT_STYLE,
                    "{chapter.name} is open."
                }
            }
        }
    }
}

#[component]
fn FloatingDrawerExample(side: MotionDrawerSide, compact: bool) -> Element {
    let mut open = use_signal(|| false);
    let mut pinned = use_signal(|| false);
    let mut notifications = use_signal(|| false);
    let receipt = format!(
        "Note {} · Notifications {}.",
        if pinned() { "pinned" } else { "unpinned" },
        if notifications() { "on" } else { "off" }
    );
    let action_style = "justify-content:flex-start;width:100%;height:auto;min-height:60px;padding:12px;white-space:normal;text-align:start;";
    rsx! {
        div { style: DRAWER_FRAME_STYLE,
            MotionDrawer {
                open,
                on_open_change: move |v| open.set(v),
                variant: MotionDrawerVariant::Floating,
                side,
                width: Some(360.0),
                title: "A small thought",
                description: "Keep this note close. Changes appear in the example.",
                trigger_label: "Open quick actions",
                button_opening_variants: ButtonOpeningVariant::Stay,
                div { style: "display:grid;gap:10px;",
                    Button {
                        variant: ButtonVariant::Ghost,
                        shape: ButtonShape::Card,
                        aria_pressed: if pinned() { "true" } else { "false" },
                        style: action_style,
                        onclick: move |_| pinned.toggle(),
                        Icon { icon: icons::BOOKMARK, size: IconSize::Sm, aria_hidden: "true" }
                        span { style: "display:grid;flex:1;gap:4px;",
                            span { if pinned() { "Unpin note" } else { "Pin note" } }
                            Meta {
                                if pinned() { "Kept at the top of this example" }
                                else { "Give this thought a little space" }
                            }
                        }
                        if pinned() {
                            Icon { icon: icons::CHECK, size: IconSize::Sm, aria_hidden: "true" }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        shape: ButtonShape::Card,
                        aria_pressed: if notifications() { "true" } else { "false" },
                        style: action_style,
                        onclick: move |_| notifications.toggle(),
                        Icon { icon: icons::BELL, size: IconSize::Sm, aria_hidden: "true" }
                        span { style: "display:grid;flex:1;gap:4px;",
                            span { "Notifications" }
                            Meta {
                                if notifications() { "On for this example" }
                                else { "Off for this example" }
                            }
                        }
                        if notifications() {
                            Icon { icon: icons::CHECK, size: IconSize::Sm, aria_hidden: "true" }
                        }
                    }
                    Meta { role: "status", aria_live: "polite", style: DRAWER_RECEIPT_STYLE, "{receipt}" }
                    Button {
                        variant: ButtonVariant::Secondary,
                        style: "justify-self:start;",
                        onclick: move |_| open.set(false),
                        "Done"
                        Icon { icon: icons::CHECK, size: IconSize::Sm, aria_hidden: "true" }
                    }
                }
            }
            section { aria_label: "Note preferences", style: DRAWER_SURFACE_STYLE,
                div { style: "display:flex;align-items:center;gap:10px;",
                    Icon { icon: icons::BOOKMARK, aria_hidden: "true" }
                    Title { style: "margin:0;", "A small thought" }
                    if pinned() {
                        Meta { "Pinned" }
                    }
                }
                if !compact {
                    BodySecondary { style: "margin:0;", "Good ideas need somewhere to land." }
                }
                Meta { role: "status", aria_live: "polite", style: DRAWER_RECEIPT_STYLE, "{receipt}" }
            }
        }
    }
}

#[component]
fn StackedDrawerExample(side: MotionDrawerSide, compact: bool) -> Element {
    let mut open = use_signal(|| false);
    let mut selected = use_signal(|| 0usize);
    let mut reading = use_signal(|| 0usize);
    let current = &DRAWER_CHAPTERS[reading()];
    let panels: Vec<MotionDrawerPanel> = DRAWER_CHAPTERS
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            MotionDrawerPanel::new(
                index.to_string(),
                chapter.name,
                rsx! {
                    section {
                        aria_label: "{chapter.name} outline",
                        style: "display:grid;align-content:start;gap:18px;min-width:0;",
                        div { style: "display:flex;align-items:center;gap:8px;",
                            Icon { icon: icons::BOOK_OPEN, size: IconSize::Sm, aria_hidden: "true" }
                            Meta { "{chapter.time} read" }
                        }
                        Title { style: "margin:0;", "{chapter.name}" }
                        BodySecondary { style: "margin:0;font-size:14px;", "{chapter.detail}" }
                        BodySecondary { style: "margin:0;font-size:14px;", "{chapter.summary}" }
                        Button {
                            variant: ButtonVariant::Secondary,
                            size: ButtonSize::Sm,
                            style: "justify-self:start;",
                            onclick: move |_| {
                                reading.set(index);
                                open.set(false);
                            },
                            "Open selected"
                            Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm, aria_hidden: "true" }
                        }
                        Meta { role: "status", aria_live: "polite", style: DRAWER_RECEIPT_STYLE,
                            "{chapter.name} selected."
                        }
                    }
                },
            )
        })
        .collect();
    rsx! {
        div { style: DRAWER_FRAME_STYLE,
            MotionDrawer {
                open,
                on_open_change: move |v| open.set(v),
                variant: MotionDrawerVariant::Stack,
                side,
                width: Some(540.0),
                title: "The field guide",
                description: "Each chapter has its own card. Choose one to bring it forward.",
                trigger_label: "Choose a chapter",
                button_opening_variants: ButtonOpeningVariant::Push,
                value: Some(selected().to_string()),
                on_value_change: move |val: Option<String>| {
                    if let Some(val) = val
                        && let Ok(idx) = val.parse::<usize>()
                        && idx < DRAWER_CHAPTERS.len()
                    {
                        selected.set(idx);
                    }
                },
                panels: Some(panels),
            }
            section { aria_label: "Current chapter", style: DRAWER_SURFACE_STYLE,
                Meta { {format!("THE FIELD GUIDE / {:02}", reading() + 1)} }
                Title { style: "margin:0;", "{current.name}" }
                if !compact {
                    BodySecondary { style: "margin:0;", "{current.summary}" }
                }
                Meta { role: "status", aria_live: "polite", style: DRAWER_RECEIPT_STYLE,
                    "Reading {current.name}."
                }
            }
        }
    }
}

#[component]
fn BottomDrawerExample(side: MotionDrawerSide, compact: bool) -> Element {
    let mut open = use_signal(|| false);
    let mut layout = use_signal(|| "Notebook");
    let layouts = [
        ("Notebook", icons::BOOK_OPEN, "Read in a simple list"),
        ("Cards", icons::LAYOUT_GRID, "See ideas side by side"),
        ("Focus", icons::EYE, "Give one idea the room"),
    ];
    let all_notes = [
        "A place to begin",
        "A shape to explore",
        "A thread to follow",
    ];
    let notes = if layout() == "Focus" {
        &all_notes[..1]
    } else {
        &all_notes[..]
    };
    let grid_cols = if layout() == "Cards" {
        "repeat(auto-fit, minmax(120px, 1fr))"
    } else {
        "minmax(0, 1fr)"
    };
    rsx! {
        div { style: DRAWER_FRAME_STYLE,
            MotionDrawer {
                open,
                on_open_change: move |v| open.set(v),
                variant: MotionDrawerVariant::Bottom,
                side,
                width: Some(640.0),
                title: "Make room for your ideas",
                description: "Choose how these notes sit together.",
                trigger_label: "Change layout",
                button_opening_variants: ButtonOpeningVariant::Stay,
                div {
                    role: "group",
                    aria_label: "Note layout",
                    style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:10px;",
                    for (name, icon, caption) in layouts {
                        Button {
                            key: "{name}",
                            shape: ButtonShape::Card,
                            variant: if layout() == name { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            aria_pressed: if layout() == name { "true" } else { "false" },
                            style: "min-height:84px;min-width:0;height:auto;padding:12px;flex-direction:column;align-items:flex-start;justify-content:flex-start;gap:8px;text-align:start;white-space:normal;",
                            onclick: move |_| {
                                layout.set(name);
                                open.set(false);
                            },
                            span { style: "display:flex;align-items:center;flex-wrap:wrap;gap:8px;",
                                Icon { icon, size: IconSize::Sm, aria_hidden: "true" }
                                span { "{name}" }
                            }
                            Meta { style: "font-size:11px;line-height:1.4;color:inherit;", "{caption}" }
                        }
                    }
                }
            }
            section {
                aria_label: "Notes layout preview",
                style: format!(
                    "{DRAWER_SURFACE_STYLE}min-height:{}px;",
                    if compact { 180 } else { 210 }
                ),
                Meta { {layout().to_ascii_uppercase()} }
                div {
                    "data-notes-layout": layout().to_ascii_lowercase(),
                    style: format!(
                        "display:grid;grid-template-columns:{grid_cols};gap:{}px;min-height:84px;align-content:start;",
                        if layout() == "Cards" { 10 } else { 8 }
                    ),
                    for (index, note) in notes.iter().enumerate() {
                        div {
                            key: "{note}",
                            style: if layout() == "Cards" {
                                "display:flex;gap:10px;align-items:center;min-width:0;min-height:84px;padding:10px;border:1px solid var(--v-border);border-radius:10px;"
                            } else {
                                "display:flex;gap:10px;align-items:center;min-width:0;min-height:24px;"
                            },
                            if layout() == "Notebook" {
                                Meta { {format!("{:02}", index + 1)} }
                            }
                            span {
                                style: format!(
                                    "font-size:{}px;line-height:1.45;overflow-wrap:anywhere;",
                                    if layout() == "Focus" { 22 } else { 13 }
                                ),
                                "{note}"
                            }
                        }
                    }
                }
                Meta { role: "status", aria_live: "polite", style: DRAWER_RECEIPT_STYLE,
                    "{layout()} layout selected."
                }
            }
        }
    }
}

#[component]
fn SheetExample(side: SheetSide) -> Element {
    let mut open = use_signal(|| false);
    let mut saved = use_signal(|| false);
    rsx! {
        div { style: "display:grid;justify-items:start;gap:12px;",
            Sheet { open, on_open_change: move |v| open.set(v),
                SheetTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button { attributes: slot.attributes, {slot.children} }
                    },
                    "Open reading list"
                }
                SheetContent { side,
                    SheetHeader {
                        div { class: "docs-motion-heading",
                            SheetTitle { "Reading list" }
                            SheetDescription { "Two essays saved for later reading." }
                        }
                        SheetClose {
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Ghost,
                                    aria_label: "Close reading list",
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            AnimatedIcon { icon: icons::X, size: IconSize::Sm }
                            "Close"
                        }
                    }
                    div { style: "display:grid;gap:10px;",
                        BodySecondary { style: "margin:0;", "1. Soft corners and tactile surfaces" }
                        BodySecondary { style: "margin:0;", "2. Physics that match human attention" }
                    }
                    SheetFooter {
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| saved.toggle(),
                            if saved() { "Marked read" } else { "Mark all read" }
                        }
                        SheetClose {
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    variant: ButtonVariant::Default,
                                    size: ButtonSize::Sm,
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            "Done"
                        }
                    }
                }
            }
            Meta { role: "status", aria_live: "polite",
                if saved() { "All essays marked read." } else { "2 essays unread." }
            }
        }
    }
}
