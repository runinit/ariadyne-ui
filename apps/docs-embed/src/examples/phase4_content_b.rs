use super::EmbedConfig;
use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

fn item_variant(value: &str) -> ItemVariant {
    match value {
        "selected" => ItemVariant::Selected,
        "flat" => ItemVariant::Flat,
        _ => ItemVariant::Default,
    }
}

fn item_appearance(value: &str) -> ItemAppearance {
    match value {
        "cover" => ItemAppearance::Cover,
        "detail" => ItemAppearance::Detail,
        _ => ItemAppearance::Ledger,
    }
}

fn linear_modal_variant(value: &str) -> LinearModalVariant {
    match value {
        "compact" => LinearModalVariant::Compact,
        "centered" => LinearModalVariant::Centered,
        _ => LinearModalVariant::Card,
    }
}

fn marker_variant(value: &str) -> MarkerVariant {
    match value {
        "ok" => MarkerVariant::Ok,
        "danger" => MarkerVariant::Danger,
        _ => MarkerVariant::Default,
    }
}

fn message_variant(value: &str) -> MessageVariant {
    match value {
        "me" => MessageVariant::Me,
        _ => MessageVariant::Default,
    }
}

fn milestone_presentation(value: &str) -> MilestonePresentation {
    match value {
        "sequence" => MilestonePresentation::Sequence,
        "review" => MilestonePresentation::Review,
        _ => MilestonePresentation::Journey,
    }
}

fn motion_drawer_variant(value: &str) -> MotionDrawerVariant {
    match value {
        "floating" => MotionDrawerVariant::Floating,
        "stack" => MotionDrawerVariant::Stack,
        "bottom" => MotionDrawerVariant::Bottom,
        _ => MotionDrawerVariant::Default,
    }
}

fn motion_drawer_side(value: &str) -> MotionDrawerSide {
    match value {
        "start" => MotionDrawerSide::Start,
        _ => MotionDrawerSide::End,
    }
}

fn organism_kind(value: &str) -> OrganismKind {
    match value {
        "side-panel" => OrganismKind::SidePanel,
        "dock" => OrganismKind::Dock,
        "chat" => OrganismKind::Chat,
        "focus" => OrganismKind::Focus,
        "invite" => OrganismKind::Invite,
        "dashboard" => OrganismKind::Dashboard,
        _ => OrganismKind::Profile,
    }
}

fn resizable_orientation(value: &str) -> ResizableOrientation {
    match value {
        "vertical" => ResizableOrientation::Vertical,
        _ => ResizableOrientation::Horizontal,
    }
}

fn sheet_side(value: &str) -> SheetSide {
    match value {
        "start" => SheetSide::Start,
        _ => SheetSide::End,
    }
}

fn swapy_variant(value: &str) -> SwapyVariant {
    match value {
        "grid" => SwapyVariant::Grid,
        _ => SwapyVariant::List,
    }
}

fn table_appearance(value: &str) -> TableAppearance {
    match value {
        "rich" => TableAppearance::Rich,
        "comparison" => TableAppearance::Comparison,
        _ => TableAppearance::Ledger,
    }
}

fn tooltip_appearance(value: &str) -> TooltipAppearance {
    match value {
        "shortcut" => TooltipAppearance::Shortcut,
        "annotation" => TooltipAppearance::Annotation,
        _ => TooltipAppearance::Callout,
    }
}

pub(super) fn render(name: &str, config: &EmbedConfig, compact: bool) -> Element {
    let wide = matches!(
        name,
        "item"
            | "linear-modal"
            | "message"
            | "message-scroller"
            | "milestone-path"
            | "organism-assembly"
            | "organism-composition"
            | "resizable"
            | "swapy"
            | "table"
            | "tree"
            | "typography"
            | "work-side-panel"
    );
    let max_width = if compact { "320px" } else { "640px" };
    let class = if wide {
        "embed-demo embed-demo--wide"
    } else {
        "embed-demo"
    };
    rsx! {
        div {
            class: "{class}",
            style: "max-width:{max_width}",
            Demo { key: "{name}-{config.revision}", name: name.to_owned(), config: config.clone() }
        }
    }
}

// The parent keys each demo by slug so its hooks stay in a fixed order.
#[component]
fn Demo(name: String, config: EmbedConfig) -> Element {
    match name.as_str() {
        "item" => {
            let variant = item_variant(&config.variant);
            let appearance = item_appearance(&config.appearance);
            let mut saved = use_signal(|| false);

            rsx! {
                Item {
                    variant, appearance, radius: config.radius,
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
            }
        }
        "kbd" => {
            let mac = config.appearance != "windows";

            rsx! {
                p { "Open search with " Kbd { if mac { "Command" } else { "Ctrl" } } " + " Kbd { "K" } "." }
            }
        }
        "linear-modal" => {
            let variant = linear_modal_variant(&config.variant);
            rsx! {
                LinearModal {
                    title: "Evening light", description: "Open the colour study",
                    src: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 300 160'%3E%3Crect width='300' height='160' fill='%237e94ac'/%3E%3Ccircle cx='200' cy='90' r='46' fill='%23ffd78c'/%3E%3C/svg%3E",
                    alt: "A gold sun against a blue sky", variant,
                    p { "A warm circle balances the cool evening sky." }
                }
            }
        }
        "marker" => {
            let variant = marker_variant(&config.variant);
            let label = match variant {
                MarkerVariant::Ok => "Saved at 10:30",
                MarkerVariant::Danger => "Sync failed at 10:30",
                MarkerVariant::Default => "Today at 10:30",
            };

            rsx! {
                Marker { variant, "{label}" }
            }
        }
        "message" => {
            let variant = message_variant(&config.variant);
            let sender = if variant == MessageVariant::Me {
                "You"
            } else {
                "Sam"
            };

            rsx! {
                Message { variant,
                    MessageContent {
                        div { class: "v-bubble", "Meet at the library?" }
                        MessageDescription { "{sender} · 10:30" }
                    }
                }
            }
        }
        "message-scroller" => {
            let mut count = use_signal(|| 8usize);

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
                div { class: "embed-actions",
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| count += 1, "Add message" }
                }
            }
        }
        "milestone-path" => {
            let variant = milestone_presentation(&config.variant);
            let items = vec![
                Milestone::complete("draft", rsx! { "Draft" }),
                Milestone::current("review", rsx! { "Review" }),
                Milestone::upcoming("publish", rsx! { "Publish" }),
            ];

            rsx! {
                MilestonePath { items, presentation: Some(variant) }
            }
        }
        "motion-drawer" => {
            let variant = motion_drawer_variant(&config.variant);
            let appearance = motion_drawer_side(&config.appearance);
            let panels = (variant == MotionDrawerVariant::Stack).then(|| {
                vec![
                    MotionDrawerPanel::new(
                        "0",
                        "Overview",
                        rsx! { p { "A quiet starting point for the things you collect, connect and make." } },
                    ),
                    MotionDrawerPanel::new(
                        "1",
                        "Shapes",
                        rsx! { p { "A small family of shapes gives familiar tools a little character." } },
                    ),
                    MotionDrawerPanel::new(
                        "2",
                        "Motion",
                        rsx! { p { "Movement shows what changed and helps your attention follow along." } },
                    ),
                ]
            });
            rsx! {
                MotionDrawer {
                    title: "Field notes", trigger_label: "Browse notes", variant, side: appearance,
                    description: "Notes from the coast",
                    panels,
                    p { "The tide turned just before noon." }
                }
            }
        }
        "organism-assembly" => {
            let variant = organism_kind(&config.variant);
            rsx! {
                OrganismAssembly { key: "{config.variant}", default_value: variant }
            }
        }
        "organism-composition" => {
            let variant = organism_kind(&config.variant);
            rsx! {
                OrganismComposition { kind: variant, assembled: true }
            }
        }
        "profile-card" => {
            rsx! {
                ProfileCard { name: "Mira Chen", initials: "MC", description: "Field illustrator" }
            }
        }
        "resizable" => {
            let variant = resizable_orientation(&config.variant);
            rsx! {
                ResizablePanelGroup { orientation: variant, style: "height:180px;min-width:0",
                    ResizablePanel { default_size: "40%", min_size: "25%", "Index" }
                    ResizableHandle { aria_label: "Resize index" }
                    ResizablePanel { min_size: "25%", "Notes" }
                }
            }
        }
        "sheet" => {
            let appearance = sheet_side(&config.appearance);
            rsx! {
                Sheet {
                    SheetTrigger {
                        r#as: move |slot: Slot| rsx! {
                            Button { attributes: slot.attributes, {slot.children} }
                        },
                        "Open reading list"
                    }
                    SheetContent { side: appearance, show_close_button: true,
                        SheetHeader { SheetTitle { "Reading list" } }
                        SheetDescription { "Two essays saved for later reading." }
                        SheetFooter { SheetClose { "Done" } }
                    }
                }
            }
        }
        "swapy" => {
            let variant = swapy_variant(&config.variant);
            let items = ["Plan", "Draft", "Review"]
                .into_iter()
                .map(|label| SwapyItem {
                    id: label.into(),
                    label: label.into(),
                    content: rsx! { "{label}" },
                })
                .collect::<Vec<_>>();

            rsx! {
                Swapy { items, variant: variant }
            }
        }
        "table" => {
            let variant = table_appearance(&config.variant);
            rsx! {
                TableContainer {
                    Table { appearance: variant,
                        TableCaption { "Library loans" }
                        TableHeader { TableRow {
                            TableHead { scope: "col", "Reader" }
                            TableHead { scope: "col", "Collection" }
                            TableHead { scope: "col", numeric: true, "Books" }
                        } }
                        TableBody {
                            for (reader, focus, books) in [
                                ("Sam Patel", "Typography", 3),
                                ("Mira Chen", "Printmaking", 5),
                                ("Ana Lee", "Motion craft", 4),
                                ("Devon Ross", "Color theory", 2),
                            ] {
                                TableRow { key: "{reader}",
                                    TableCell { "{reader}" }
                                    TableCell { "{focus}" }
                                    TableCell { numeric: true, "{books}" }
                                }
                            }
                        }
                    }
                }
            }
        }
        "tooltip" => {
            let appearance = tooltip_appearance(&config.appearance);
            rsx! {
                Tooltip {
                    TooltipTrigger {
                        r#as: move |slot: Slot| rsx! {
                            Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, attributes: slot.attributes, {slot.children} }
                        },
                        "Reading time"
                    }
                    TooltipContent { appearance, "Estimated at 200 words per minute" }
                }
            }
        }
        "tree" => {
            let mut expanded = use_signal(|| vec!["notes".to_string()]);
            let mut selected = use_signal(|| None::<String>);
            let nodes = vec![TreeNode {
                children: Some(vec![
                    TreeNode::file("index", "Index.md"),
                    TreeNode::file("map", "Map.svg"),
                ]),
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
            }
        }
        "typography" => {
            let lead = config.appearance != "body";

            rsx! {
                Typography {
                    Caps { "Field journal" }
                    SectionTitle { "A morning walk" }
                    if lead { Lead { "Mist settled over the river." } }
                    else { Body { "Mist settled over the river." } }
                    Identifier { "entry-07" }
                }
            }
        }
        "work-side-panel" => {
            rsx! {
                WorkSidePanel {
                    name: "Publication",
                    items: vec![OrganismItem::new("edit", "Edit draft"), OrganismItem::new("send", "Send proof")],
                }
            }
        }
        _ => rsx! {},
    }
}
