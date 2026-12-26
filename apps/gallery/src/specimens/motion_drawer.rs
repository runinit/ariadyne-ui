use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const CHAPTERS: &[(&str, &str)] = &[
    (
        "Overview",
        "A quiet starting point for the things you collect, connect and make.",
    ),
    (
        "Shapes",
        "A small family of shapes gives familiar tools a little character.",
    ),
    (
        "Motion",
        "Movement shows what changed and helps your attention follow along.",
    ),
];

#[component]
pub fn Specimen() -> Element {
    let mut default_open = use_signal(|| false);
    let mut selected_chapter = use_signal(|| 0usize);
    let mut floating_open = use_signal(|| false);
    let mut pinned = use_signal(|| false);
    let mut notifications = use_signal(|| false);
    let mut stack_open = use_signal(|| false);
    let mut stack_tab = use_signal(|| "0".to_string());
    let mut stack_legacy_open = use_signal(|| false);
    let mut bottom_open = use_signal(|| false);
    let mut layout = use_signal(|| "Notebook");
    let mut rtl_open = use_signal(|| false);
    let mut plain_open = use_signal(|| false);
    let mut outer_open = use_signal(|| false);
    let mut inner_open = use_signal(|| false);

    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center";
    let plain_trigger = "padding:8px 14px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);cursor:pointer";
    let surface = "display:grid;align-content:start;gap:8px;width:100%;min-width:0;padding:16px 20px;border:1px solid var(--v-border);border-radius:var(--r-card-sm);background:var(--v-paper)";
    let receipt = format!(
        "Chapter: {} · Note {} · Layout: {} · Stack: {}",
        CHAPTERS[selected_chapter()].0,
        if pinned() { "pinned" } else { "unpinned" },
        layout(),
        match stack_tab().as_str() {
            "1" => "Shapes",
            "2" => "Archive",
            _ => "Overview",
        }
    );

    let panels = vec![
        MotionDrawerPanel::new(
            "0",
            "Overview",
            rsx! {
                div { style: "display:grid;gap:12px",
                    p { style: "margin:0;line-height:1.5;color:var(--v-text-2)",
                        "A quiet starting point for the things you collect, connect and make."
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            selected_chapter.set(0);
                            stack_open.set(false);
                        },
                        "Open overview"
                    }
                }
            },
        ),
        MotionDrawerPanel::new(
            "1",
            "Shapes",
            rsx! {
                div { style: "display:grid;gap:12px",
                    p { style: "margin:0;line-height:1.5;color:var(--v-text-2)",
                        "A small family of shapes gives familiar tools a little character."
                    }
                    Button {
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        onclick: move |_| {
                            selected_chapter.set(1);
                            stack_open.set(false);
                        },
                        "Open shapes"
                    }
                }
            },
        )
        .with_icon(rsx! { Icon { icon: icons::BOOK_OPEN, size: IconSize::Sm, "aria-hidden": "true" } }),
        MotionDrawerPanel::new(
            "2",
            "Archive",
            rsx! { p { style: "margin:0", "Archived panel remains mounted." } },
        )
        .disabled(true),
    ];

    rsx! {
        div { style: "display:grid;gap:16px;width:100%;min-width:0",
            div { style: row,
                MotionDrawer {
                    id: "drawer-default",
                    open: Some(default_open()),
                    on_open_change: move |next| default_open.set(next),
                    variant: MotionDrawerVariant::Default,
                    title: "Chapters",
                    trigger_label: "Explore chapters",
                    width: 300.0,
                    nav { "aria-label": "Example chapters", style: "display:grid;gap:8px;padding-block:8px",
                        for (index, (name, _)) in CHAPTERS.iter().enumerate() {
                            a {
                                key: "{name}",
                                href: "#chapter-{index}",
                                aria_current: (selected_chapter() == index).then_some("page"),
                                style: if selected_chapter() == index { "font-weight:600" } else { "font-weight:400" },
                                onclick: move |event: MouseEvent| {
                                    event.prevent_default();
                                    selected_chapter.set(index);
                                    default_open.set(false);
                                },
                                "{name}"
                            }
                        }
                    }
                }

                MotionDrawer {
                    id: "drawer-floating",
                    open: Some(floating_open()),
                    on_open_change: move |next| floating_open.set(next),
                    variant: MotionDrawerVariant::Floating,
                    width: 360.0,
                    title: "A small thought",
                    description: "Keep this note close. Changes appear in the summary.",
                    trigger_label: "Open quick actions",
                    button_opening_variants: ButtonOpeningVariant::Stay,
                    div { style: "display:grid;gap:10px",
                        Button {
                            variant: ButtonVariant::Ghost,
                            shape: ButtonShape::Card,
                            "aria-pressed": if pinned() { "true" } else { "false" },
                            onclick: move |_| pinned.set(!pinned()),
                            Icon { icon: icons::BOOKMARK, size: IconSize::Sm, "aria-hidden": "true" }
                            if pinned() { "Unpin note" } else { "Pin note" }
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            shape: ButtonShape::Card,
                            "aria-pressed": if notifications() { "true" } else { "false" },
                            onclick: move |_| notifications.set(!notifications()),
                            Icon { icon: icons::BELL, size: IconSize::Sm, "aria-hidden": "true" }
                            if notifications() { "Notifications on" } else { "Notifications off" }
                        }
                        Button {
                            variant: ButtonVariant::Secondary,
                            onclick: move |_| floating_open.set(false),
                            "Done"
                        }
                    }
                }

                MotionDrawer {
                    id: "drawer-stack",
                    open: Some(stack_open()),
                    on_open_change: move |next| stack_open.set(next),
                    variant: MotionDrawerVariant::Stack,
                    width: 540.0,
                    title: "The field guide",
                    description: "Each chapter has its own card. Choose one to bring it forward.",
                    trigger_label: "Choose a chapter",
                    button_opening_variants: ButtonOpeningVariant::Push,
                    value: Some(stack_tab()),
                    on_value_change: move |next| stack_tab.set(next),
                    panels: Some(panels),
                    ""
                }

                MotionDrawer {
                    id: "drawer-stack-legacy",
                    open: Some(stack_legacy_open()),
                    on_open_change: move |next| stack_legacy_open.set(next),
                    variant: MotionDrawerVariant::Stack,
                    width: 480.0,
                    title: "Layered sheets",
                    description: "Classic decorative stack backplates.",
                    trigger_label: "Open sheets",
                    button_opening_variants: ButtonOpeningVariant::Stay,
                    p { style: "margin:0;line-height:1.5;color:var(--v-text-2)",
                        "Two decorative sheets rest behind this surface."
                    }
                }

                MotionDrawer {
                    id: "drawer-bottom",
                    open: Some(bottom_open()),
                    on_open_change: move |next| bottom_open.set(next),
                    variant: MotionDrawerVariant::Bottom,
                    width: 640.0,
                    title: "Make room for your ideas",
                    description: "Choose how these notes sit together.",
                    trigger_label: "Change layout",
                    button_opening_variants: ButtonOpeningVariant::Stay,
                    div { role: "group", "aria-label": "Note layout", style: "display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:10px",
                        for choice in ["Notebook", "Cards", "Focus"] {
                            Button {
                                key: "{choice}",
                                shape: ButtonShape::Card,
                                variant: if layout() == choice { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                "aria-pressed": if layout() == choice { "true" } else { "false" },
                                onclick: move |_| {
                                    layout.set(choice);
                                    bottom_open.set(false);
                                },
                                "{choice}"
                            }
                        }
                    }
                }

                DirectionProvider { dir: TextDirection::Rtl,
                    MotionDrawer {
                        id: "drawer-rtl",
                        open: Some(rtl_open()),
                        on_open_change: move |next| rtl_open.set(next),
                        side: MotionDrawerSide::Start,
                        title: "القائمة",
                        description: "تفتح من الحافة اليمنى في اتجاه اليمين إلى اليسار.",
                        trigger_label: "RTL start",
                        p { style: "margin:0;line-height:1.6", "محتوى اللوحة." }
                    }
                }

                MotionDrawer {
                    id: "drawer-plain",
                    open: Some(plain_open()),
                    on_open_change: move |next| plain_open.set(next),
                    variant: MotionDrawerVariant::Default,
                    title: "Chapters",
                    description: "Opened from a plain trigger to isolate drawer spring motion.",
                    width: 300.0,
                    trigger: move |slot: ariadyne_ui::Slot| rsx! {
                        button { style: plain_trigger, ..slot.attributes, "Plain trigger" }
                    },
                    p { style: "margin:0;line-height:1.5;color:var(--v-text-2)",
                        "Plain trigger drawer body."
                    }
                }

                MotionDrawer {
                    id: "drawer-nested",
                    open: Some(outer_open()),
                    on_open_change: move |next| outer_open.set(next),
                    title: "Outer drawer",
                    description: "Press Escape inside the inner drawer to close only one layer.",
                    trigger_label: "Nested drawers",
                    button_opening_variants: ButtonOpeningVariant::Stay,
                    div { style: "display:grid;gap:12px",
                        p { style: "margin:0;color:var(--v-text-2);line-height:1.5",
                            "Open the second drawer from inside this panel."
                        }
                        MotionDrawer {
                            id: "drawer-nested-inner",
                            open: Some(inner_open()),
                            on_open_change: move |next| inner_open.set(next),
                            variant: MotionDrawerVariant::Floating,
                            side: MotionDrawerSide::End,
                            title: "Inner drawer",
                            description: "Only this layer should close on Escape.",
                            trigger_label: "Open inner",
                            button_opening_variants: ButtonOpeningVariant::Stay,
                            Button {
                                variant: ButtonVariant::Secondary,
                                onclick: move |_| inner_open.set(false),
                                "Close inner"
                            }
                        }
                    }
                }
            }

            section { "aria-label": "Drawer status", style: surface,
                span { style: "font-size:var(--fs-meta);color:var(--v-text-3);letter-spacing:0.06em",
                    "MOTION DRAWER"
                }
                p { role: "status", style: "margin:0;line-height:1.5;color:var(--v-text-2)",
                    "{receipt}"
                }
            }
        }
    }
}
