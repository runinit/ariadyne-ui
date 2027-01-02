//! Task-oriented public hooks index with live interactive demos.

use crate::{
    pages::component::DocsIntroArtwork,
    route::{Route, route_slot},
};
use ariadyne_ui::{
    Slot,
    hooks::{ClipboardStatus, PressHoldState, use_clipboard, use_media_query, use_press_hold},
    ui::{
        AnimatedIcon, Badge, BadgeSize, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink,
        BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, Button, ButtonSize, ButtonType,
        ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardTitle, CardVariant,
        CopyButton, Display, IconSize, PatternBackground, PatternBackgroundVariant, Progress,
        ProgressSize, ReadingTrail, ReadingTrailItem, Separator, ShapeArtworkTone, Stat,
        StatVariant, Stats, Table, TableBody, TableCell, TableContainer, TableHead, TableHeader,
        TableRow, icons,
    },
};
use dioxus::prelude::*;

const SAMPLE_CLIPBOARD_SNIPPET: &str =
    r#"let narrow = ariadyne_ui::hooks::use_media_query("(max-width: 768px)");"#;

struct HookEntry {
    name: &'static str,
    import_path: &'static str,
    feature: &'static str,
    targets: &'static str,
    cleanup: &'static str,
}

struct HookGroup {
    id: &'static str,
    title: &'static str,
    summary: &'static str,
    hooks: &'static [HookEntry],
}

const HOOK_GROUPS: &[HookGroup] = &[
    HookGroup {
        id: "media-environment",
        title: "Media & Environment",
        summary: "Subscribe to CSS media queries with SSR-safe defaults and automatic listener teardown.",
        hooks: &[HookEntry {
            name: "use_media_query",
            import_path: "ariadyne_ui::hooks::use_media_query",
            feature: "none",
            targets: "wasm32 live · SSR returns false",
            cleanup: "Drops previous MediaQueryList listener on query change and on unmount.",
        }],
    },
    HookGroup {
        id: "clipboard-gestures",
        title: "Clipboard & Gestures",
        summary: "Handle asynchronous clipboard writes and cancellable timed confirmation gestures.",
        hooks: &[
            HookEntry {
                name: "use_clipboard",
                import_path: "ariadyne_ui::hooks::use_clipboard",
                feature: "none",
                targets: "wasm32 live · SSR sets Error",
                cleanup: "Generation counter discards stale writes; cancels auto-reset timer and clears trigger on drop.",
            },
            HookEntry {
                name: "use_press_hold",
                import_path: "ariadyne_ui::hooks::use_press_hold",
                feature: "none",
                targets: "wasm32 timed · SSR transitions only",
                cleanup: "Cancels completion and progress timers on cancel, reset, or drop; skips tick loop under reduced motion.",
            },
        ],
    },
    HookGroup {
        id: "theme-presentation",
        title: "Theme & Presentation",
        summary: "Read resolved theme scopes, portal presentation snapshots, and persisted workspace presets.",
        hooks: &[
            HookEntry {
                name: "use_theme",
                import_path: "ariadyne_ui::theme::use_theme",
                feature: "none",
                targets: "wasm32 & SSR",
                cleanup: "Stateless context lookup; no DOM resources allocated.",
            },
            HookEntry {
                name: "use_theme_scope_presentation",
                import_path: "ariadyne_ui::theme::use_theme_scope_presentation",
                feature: "none",
                targets: "wasm32 & SSR",
                cleanup: "Stateless snapshot derived from use_theme(); no listeners allocated.",
            },
            HookEntry {
                name: "use_persisted_preset",
                import_path: "ariadyne_ui::theme::use_persisted_preset",
                feature: "none",
                targets: "wasm32 persisted · SSR inherits",
                cleanup: "Reads localStorage once after mount; falls back to mount-only state when storage is unavailable.",
            },
        ],
    },
    HookGroup {
        id: "overlays-focus",
        title: "Overlays & Focus",
        summary: "Coordinate ref-counted scroll locks, top-layer popovers, anchor positioning, and modal Escape/Tab layers.",
        hooks: &[
            HookEntry {
                name: "use_scroll_lock",
                import_path: "ariadyne_ui::motion::use_scroll_lock",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Holds a ref-counted ScrollLockGuard on document.body while active; releases on deactivate or drop.",
            },
            HookEntry {
                name: "use_body_pointer_events_none",
                import_path: "ariadyne_ui::motion::use_body_pointer_events_none",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Holds a ref-counted BodyPointerEventsGuard while active; safe across nested modals.",
            },
            HookEntry {
                name: "use_overlay_layer",
                import_path: "ariadyne_ui::motion::use_overlay_layer",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Unregisters OverlayLayerGuard from the shared LIFO stack when deactivated or dropped.",
            },
            HookEntry {
                name: "use_overlay_position",
                import_path: "ariadyne_ui::motion::use_overlay_position",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Delegates to use_overlay_position_anchor; clears observers and listeners on unmount.",
            },
            HookEntry {
                name: "use_overlay_position_anchor",
                import_path: "ariadyne_ui::motion::use_overlay_position_anchor",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Removes scroll/resize listeners, observers, and top-layer state when anchor or element changes or drops.",
            },
            HookEntry {
                name: "use_top_layer",
                import_path: "ariadyne_ui::motion::use_top_layer",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Exits popover=\"manual\" top layer when deactivated or when TopLayerGuard drops.",
            },
        ],
    },
    HookGroup {
        id: "motion-animation",
        title: "Motion & Animation",
        summary: "Attach morphing outlines, travelling selection surfaces, presence transitions, and opt-in depth tilt.",
        hooks: &[
            HookEntry {
                name: "use_morph",
                import_path: "ariadyne_ui::motion::use_morph",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Owned by Mount guard; detaches pointer listeners and morph driver on unmount.",
            },
            HookEntry {
                name: "use_flow_press",
                import_path: "ariadyne_ui::motion::use_flow_press",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Owned by Mount guard; removes press listeners and stops springs on unmount.",
            },
            HookEntry {
                name: "use_flow_group",
                import_path: "ariadyne_ui::motion::use_flow_group",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Owned by Mount guard; disconnects group observers and shared surface driver on unmount.",
            },
            HookEntry {
                name: "use_flow_appearance",
                import_path: "ariadyne_ui::motion::use_flow_appearance",
                feature: "none",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Drops FlowPresence driver when element changes or unmounts; settles immediately under reduced motion.",
            },
            HookEntry {
                name: "use_depth",
                import_path: "ariadyne_ui::motion::use_depth",
                feature: "none",
                targets: "wasm32 live · SSR quiet",
                cleanup: "Drops Depth tilt/lift driver on remount or unmount; syncs with reduced motion settings.",
            },
        ],
    },
    HookGroup {
        id: "component-context",
        title: "Component Context & Streaming",
        summary: "Read enclosing widget contexts, coordinate command motion, drive streaming intervals, and bind WebGL shaders.",
        hooks: &[
            HookEntry {
                name: "use_direction",
                import_path: "ariadyne_ui::ui::use_direction",
                feature: "primitives",
                targets: "wasm32 & SSR",
                cleanup: "Stateless context lookup defaulting to Direction::Ltr.",
            },
            HookEntry {
                name: "use_sidebar",
                import_path: "ariadyne_ui::ui::use_sidebar",
                feature: "primitives",
                targets: "wasm32 & SSR",
                cleanup: "Stateless context lookup; panics if called outside Sidebar or SidebarProvider.",
            },
            HookEntry {
                name: "use_carousel",
                import_path: "ariadyne_ui::ui::use_carousel",
                feature: "organisms",
                targets: "wasm32 & SSR",
                cleanup: "Stateless context lookup; panics if called outside Carousel.",
            },
            HookEntry {
                name: "use_command_results_motion",
                import_path: "ariadyne_ui::ui::use_command_results_motion",
                feature: "overlays",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Cancels active opacity lane and removes observer when mounted results container unmounts.",
            },
            HookEntry {
                name: "use_stream_interval",
                import_path: "ariadyne_ui::blocks::use_stream_interval",
                feature: "primitives",
                targets: "wasm32 live · SSR no-op",
                cleanup: "Clears interval timer on pause, hidden tab, reduced motion, or unmount.",
            },
            HookEntry {
                name: "use_living_shader",
                import_path: "ariadyne_ui::ui::living_shader::use_living_shader",
                feature: "webgl",
                targets: "wasm32 WebGL · SSR Pending",
                cleanup: "Tears down shader handle, observers, and frame loop on unmount.",
            },
        ],
    },
];

fn total_hooks() -> usize {
    HOOK_GROUPS.iter().map(|group| group.hooks.len()).sum()
}

fn clipboard_badge_variant(status: ClipboardStatus) -> BadgeVariant {
    match status {
        ClipboardStatus::Idle => BadgeVariant::Default,
        ClipboardStatus::Copying => BadgeVariant::BlueSoft,
        ClipboardStatus::Copied => BadgeVariant::OliveSoft,
        ClipboardStatus::Error => BadgeVariant::Danger,
    }
}

fn clipboard_status_label(status: ClipboardStatus) -> &'static str {
    match status {
        ClipboardStatus::Idle => "Idle",
        ClipboardStatus::Copying => "Copying",
        ClipboardStatus::Copied => "Copied",
        ClipboardStatus::Error => "Error",
    }
}

fn hold_badge_variant(state: PressHoldState) -> BadgeVariant {
    match state {
        PressHoldState::Idle => BadgeVariant::Default,
        PressHoldState::Holding => BadgeVariant::YellowSoft,
        PressHoldState::Completed => BadgeVariant::OliveSoft,
        PressHoldState::Cancelled => BadgeVariant::Danger,
    }
}

fn hold_state_label(state: PressHoldState) -> &'static str {
    match state {
        PressHoldState::Idle => "Idle",
        PressHoldState::Holding => "Holding",
        PressHoldState::Completed => "Completed",
        PressHoldState::Cancelled => "Cancelled",
    }
}

fn is_activation_key(key: &Key) -> bool {
    *key == Key::Enter || matches!(key, Key::Character(ch) if ch == " ")
}

/// Public hooks reference organized by task with live interactive playgrounds.
#[component]
pub(crate) fn Hooks() -> Element {
    let narrow_viewport = use_media_query("(max-width: 768px)");
    let clipboard = use_clipboard(Some(2000));
    let mut completed_count = use_signal(|| 0u32);
    let mut last_method = use_signal(|| "None yet");
    let on_hold_complete = use_callback(move |()| {
        completed_count += 1;
        last_method.set("Press and hold");
    });
    let hold = use_press_hold(900, on_hold_complete);

    let clip_status = (clipboard.status)();
    let hold_state = (hold.state)();
    let hold_progress_pct = ((hold.progress)() * 100.0).clamp(0.0, 100.0);
    let hold_pct_label = hold_progress_pct.round() as u32;
    let completions = completed_count();
    let method = last_method();
    let hook_count = total_hooks();
    let group_count = HOOK_GROUPS.len();

    let mut toc_items = vec![ReadingTrailItem {
        id: "hooks-playground".to_string(),
        label: rsx! { "Playground" },
        description: None,
    }];
    for group in HOOK_GROUPS {
        toc_items.push(ReadingTrailItem {
            id: group.id.to_string(),
            label: rsx! { "{group.title}" },
            description: None,
        });
    }

    rsx! {
        div { class: "docs-page-grid",
            article { class: "docs-article launch-guide",
                header { class: "docs-intro",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| route_slot(Route::Landing {}, slot, None),
                                    "Home"
                                }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "Hooks" } }
                        }
                    }
                    Badge { variant: BadgeVariant::PinkSoft, "Public hooks reference" }
                    Display { "Reactive primitives for browsers and SSR." }
                    p {
                        "Every public hook in ariadyne-ui organized by task, showing its exact import path, minimum Cargo feature, target behavior, and cleanup contract."
                    }
                    Stats {
                        Stat { variant: StatVariant::Ul,
                            small { "Documented hooks" }
                            strong { "{hook_count}" }
                        }
                        Stat { variant: StatVariant::Ul,
                            small { "Task groups" }
                            strong { "{group_count}" }
                        }
                        Stat { variant: StatVariant::Ul,
                            small { "SSR fallbacks" }
                            strong { "Zero panics" }
                        }
                        Stat { variant: StatVariant::Ul,
                            small { "Reduced motion" }
                            strong { "Respected" }
                        }
                    }
                    DocsIntroArtwork { seed: "hooks".to_string(), tone: ShapeArtworkTone::Olive }
                }

                div { class: "launch-prose",
                    Separator { decorative: true, class: "docs-section-sep" }
                    section { aria_labelledby: "hooks-playground",
                        h2 { id: "hooks-playground", "Live interactive playground" }
                        p {
                            "Exercise the three foundation utility hooks directly in the browser. Outside wasm32, each hook renders its safe resting state."
                        }
                        div { class: "docs-demo-mat",
                            PatternBackground { variant: PatternBackgroundVariant::Dots, spacing: 24.0, opacity: 0.12 }
                            div { class: "wf-stack",
                                Card { variant: CardVariant::Default, class: "wf-card",
                                    CardHeader {
                                        div {
                                            div { class: "docs-card-kicker",
                                                AnimatedIcon { icon: icons::MONITOR, size: IconSize::Sm }
                                                CardTitle { "use_media_query" }
                                            }
                                            CardDescription { "Tracks (max-width: 768px) after hydration and drops its listener when the query changes or unmounts." }
                                        }
                                        Badge {
                                            variant: if narrow_viewport() { BadgeVariant::OliveSoft } else { BadgeVariant::Default },
                                            size: BadgeSize::Sm,
                                            if narrow_viewport() { "Matches" } else { "Does not match" }
                                        }
                                    }
                                    CardContent {
                                        div { class: "wf-row", role: "status", aria_live: "polite",
                                            code { "(max-width: 768px)" }
                                            span { class: "wf-status-line",
                                                if narrow_viewport() {
                                                    "Viewport is currently 768 px wide or narrower."
                                                } else {
                                                    "Viewport is currently wider than 768 px (SSR defaults to false)."
                                                }
                                            }
                                        }
                                    }
                                }

                                Card { variant: CardVariant::Default, class: "wf-card",
                                    CardHeader {
                                        div {
                                            div { class: "docs-card-kicker",
                                                AnimatedIcon { icon: icons::CLIPBOARD, size: IconSize::Sm }
                                                CardTitle { "use_clipboard" }
                                            }
                                            CardDescription { "Writes via navigator.clipboard.writeText with a hidden-textarea fallback and auto-resets after 2 000 ms." }
                                        }
                                        Badge {
                                            variant: clipboard_badge_variant(clip_status),
                                            size: BadgeSize::Sm,
                                            "{clipboard_status_label(clip_status)}"
                                        }
                                    }
                                    CardContent { class: "wf-stack",
                                        code { "{SAMPLE_CLIPBOARD_SNIPPET}" }
                                        div { class: "wf-row", onmounted: clipboard.mount,
                                            Button {
                                                r#type: ButtonType::Button,
                                                variant: ButtonVariant::Accent,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| clipboard.copy.call(SAMPLE_CLIPBOARD_SNIPPET.to_string()),
                                                AnimatedIcon { icon: icons::COPY, size: IconSize::Sm }
                                                "Copy snippet"
                                            }
                                            CopyButton {
                                                code: SAMPLE_CLIPBOARD_SNIPPET.to_string(),
                                                variant: ButtonVariant::Secondary,
                                                size: ButtonSize::Sm,
                                            }
                                            Button {
                                                r#type: ButtonType::Button,
                                                variant: ButtonVariant::Outline,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| clipboard.reset.call(()),
                                                "Reset status"
                                            }
                                            span { class: "wf-status-line", role: "status", aria_live: "polite",
                                                "Status: {clipboard_status_label(clip_status)}"
                                            }
                                        }
                                    }
                                }

                                Card { variant: CardVariant::Default, class: "wf-card",
                                    CardHeader {
                                        div {
                                            div { class: "docs-card-kicker",
                                                AnimatedIcon { icon: icons::HAND, size: IconSize::Sm }
                                                CardTitle { "use_press_hold" }
                                            }
                                            CardDescription { "Hold for 900 ms with pointer, Space, or Enter. Under reduced motion, progress jumps to 100% upon completion." }
                                        }
                                        Badge {
                                            variant: hold_badge_variant(hold_state),
                                            size: BadgeSize::Sm,
                                            "{hold_state_label(hold_state)}"
                                        }
                                    }
                                    CardContent { class: "wf-stack",
                                        Progress {
                                            value: Some(hold_progress_pct),
                                            max: 100.0,
                                            size: ProgressSize::Sm,
                                            aria_label: "Press and hold confirmation progress",
                                        }
                                        div { class: "wf-row",
                                            div {
                                                class: "docs-hold-target",
                                                onpointerdown: move |_| hold.start.call(()),
                                                onpointerup: move |_| hold.cancel.call(()),
                                                onpointerleave: move |_| hold.cancel.call(()),
                                                onpointercancel: move |_| hold.cancel.call(()),
                                                onfocusout: move |_| hold.cancel.call(()),
                                                onkeydown: move |event: KeyboardEvent| {
                                                    if is_activation_key(&event.key()) {
                                                        event.prevent_default();
                                                        hold.start.call(());
                                                    }
                                                },
                                                onkeyup: move |event: KeyboardEvent| {
                                                    if is_activation_key(&event.key()) {
                                                        hold.cancel.call(());
                                                    }
                                                },
                                                Button {
                                                    r#type: ButtonType::Button,
                                                    variant: ButtonVariant::Accent,
                                                    size: ButtonSize::Sm,
                                                    AnimatedIcon { icon: icons::HAND, size: IconSize::Sm }
                                                    "Hold 900 ms to confirm"
                                                }
                                            }
                                            Button {
                                                r#type: ButtonType::Button,
                                                variant: ButtonVariant::Secondary,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| {
                                                    completed_count += 1;
                                                    last_method.set("Instant confirmation");
                                                },
                                                "Confirm without holding"
                                            }
                                            Button {
                                                r#type: ButtonType::Button,
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                onclick: move |_| hold.reset.call(()),
                                                "Reset hold"
                                            }
                                        }
                                        div { class: "wf-status-line", role: "status", aria_live: "polite",
                                            if hold_state == PressHoldState::Cancelled {
                                                "Cancelled before 900 ms — hold again or use Confirm without holding."
                                            } else {
                                                "State: {hold_state_label(hold_state)} · Progress: {hold_pct_label}% · Completions: {completions} · Last method: {method}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    for group in HOOK_GROUPS {
                        div { key: "{group.id}", style: "display:contents",
                            Separator { decorative: true, class: "docs-section-sep" }
                            section { aria_labelledby: "{group.id}",
                            h2 { id: "{group.id}", "{group.title}" }
                            p { "{group.summary}" }
                            TableContainer {
                                Table {
                                    TableHeader {
                                        TableRow {
                                            TableHead { "Hook" }
                                            TableHead { "Import path" }
                                            TableHead { "Feature" }
                                            TableHead { "Targets" }
                                            TableHead { "Lifetime & cleanup" }
                                        }
                                    }
                                    TableBody {
                                        for entry in group.hooks {
                                            TableRow { key: "{entry.name}",
                                                TableCell {
                                                    code { "{entry.name}" }
                                                }
                                                TableCell {
                                                    code { "{entry.import_path}" }
                                                }
                                                TableCell {
                                                    Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{entry.feature}" }
                                                }
                                                TableCell { "{entry.targets}" }
                                                TableCell { "{entry.cleanup}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        }
                    }
                }
            }
            aside { class: "docs-contents",
                ReadingTrail { items: toc_items, offset: 64.0 }
            }
        }
    }
}
