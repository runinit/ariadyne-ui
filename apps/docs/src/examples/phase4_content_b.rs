//! Live content and layout examples.

use super::{ComponentGuide, ExtraControl, PreviewConfig};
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
            variants: &["default", "ok", "danger"],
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
            description: "Open a workspace from the edge of the screen, in a floating panel or as a bottom tray.",
            variants: &["default", "floating", "bottom"],
            sizes: &[],
            configurable_radius: false,
            extra_controls: &[ExtraControl {
                key: "appearance",
                label: "Edge",
                options: &["end", "start"],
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
                "profile",
                "side-panel",
                "dock",
                "chat",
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
            variants: &["horizontal", "vertical"],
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
            ],
            artwork_shape: "cloud-3",
        },
        "swapy" => &ComponentGuide {
            name: "swapy",
            description: "Reorder cards with a drag handle or keyboard controls.",
            variants: &["list", "grid"],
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
            variants: &[],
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
        "bottom" => "Bottom",
        _ => "Default",
    }
}

fn motion_drawer_side(value: &str) -> &'static str {
    match value {
        "start" => "Start",
        _ => "End",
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
        "item" => r##"let mut saved = use_signal(|| false);

rsx! {
    Item {
        variant: VAR, appearance: APP, RADIUS
        onclick: move |_| saved.toggle(),
        aria_pressed: if saved() { "true" } else { "false" },
        ItemContent {
            r#as: |slot: ariadyne_ui::Slot| rsx! { span { ..slot.attributes, {slot.children} } },
            ItemTitle {
                r#as: |slot: ariadyne_ui::Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                "Field notes"
            }
            ItemDescription {
                r#as: |slot: ariadyne_ui::Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                if saved() { "Saved" } else { "Save to library" }
            }
        }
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
    MarkerVariant::Ok => "Saved at 10:30",
    MarkerVariant::Danger => "Sync failed at 10:30",
    MarkerVariant::Default => "Today at 10:30",
};

rsx! {
    Marker { variant: VAR, "{label}" }
}"##
            .replace("VAR", &format!("MarkerVariant::{}", marker_variant(&config.variant))),
        "message" => r##"let sender = if VAR == MessageVariant::Me { "You" } else { "Sam" };

rsx! {
    Message { variant: VAR,
        MessageContent {
            div { class: "v-bubble", "Meet at the library?" }
            MessageDescription { "{sender} · 10:30" }
        }
    }
}"##
            .replace("VAR", &format!("MessageVariant::{}", message_variant(&config.variant))),
        "message-scroller" => r##"let mut count = use_signal(|| 8usize);

rsx! {
    MessageScroller { aria_label: "Reading group", style: "height:180px",
        for i in 1..=count() {
            Message { key: "{i}", MessageContent {
                "Chapter {i} is ready"
                MessageDescription { "Sam · Reading group" }
            } }
        }
        MessageScrollerJump {}
    }
    Button { onclick: move |_| count += 1, "Add message" }
}"##.to_owned(),
        "milestone-path" => r##"let items = vec![
    Milestone::complete("draft", rsx! { "Draft" }),
    Milestone::current("review", rsx! { "Review" }),
    Milestone::upcoming("publish", rsx! { "Publish" }),
];

rsx! {
    MilestonePath { items, presentation: Some(VAR) }
}"##
            .replace("VAR", &format!("MilestonePresentation::{}", milestone_presentation(&config.variant))),
        "motion-drawer" => r##"rsx! {
    MotionDrawer {
        title: "Field notes", trigger_label: "Browse notes", variant: VAR, side: APP,
        description: "Notes from the coast",
        p { "The tide turned just before noon." }
    }
}"##
            .replace("VAR", &format!("MotionDrawerVariant::{}", motion_drawer_variant(&config.variant)))
            .replace("APP", &format!("MotionDrawerSide::{}", motion_drawer_side(&config.appearance))),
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
    ResizablePanelGroup { orientation: VAR, style: "height:180px;min-width:0",
        ResizablePanel { default_size: "40%", min_size: "25%", "Index" }
        ResizableHandle { aria_label: "Resize index" }
        ResizablePanel { min_size: "25%", "Notes" }
    }
}"##
            .replace("VAR", &format!("ResizableOrientation::{}", resizable_orientation(&config.variant))),
        "sheet" => r##"rsx! {
    Sheet {
        SheetTrigger {
            style: "display:inline-flex;align-items:center;min-height:36px;padding:0.25rem 0.75rem",
            "Open reading list"
        }
        SheetContent { side: APP, show_close_button: true,
            SheetHeader { SheetTitle { "Reading list" } }
            SheetDescription { "Two essays saved for later." }
            SheetFooter { SheetClose { "Done" } }
        }
    }
}"##
            .replace("APP", &format!("SheetSide::{}", sheet_side(&config.appearance))),
        "swapy" => r##"let items = ["Plan", "Draft", "Review"].into_iter().map(|label| SwapyItem {
    id: label.into(), label: label.into(), content: rsx! { "{label}" },
}).collect::<Vec<_>>();

rsx! {
    Swapy { items, variant: VAR }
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
        "tree" => r##"let mut expanded = use_signal(|| vec!["notes".to_string()]);
let mut selected = use_signal(|| None::<String>);
let nodes = vec![TreeNode {
    children: Some(vec![TreeNode::file("index", "Index.md"), TreeNode::file("map", "Map.svg")]),
    ..TreeNode::folder("notes", "Notes")
}];

rsx! {
    Tree {
        aria_label: "Notebook", nodes, expanded_ids: expanded, selected_id: selected,
        on_expanded_change: move |(id, open): (String, bool)| {
            expanded.set(if open { vec![id] } else { Vec::new() });
        },
        on_selection_change: move |id| selected.set(Some(id)),
    }
}"##.to_owned(),
        "typography" => r##"let lead = APP;

rsx! {
    Typography {
        Caps { "Field journal" }
        SectionTitle { "A morning walk" }
        if lead { Lead { "Mist settled over the river." } }
        else { Body { "Mist settled over the river." } }
        Identifier { "entry-07" }
    }
}"##
            .replace("APP", &format!("{}", config.appearance != "body")),
        "work-side-panel" => r##"rsx! {
    WorkSidePanel {
        name: "Publication",
        items: vec![OrganismItem::new("edit", "Edit draft"), OrganismItem::new("send", "Send proof")],
    }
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
