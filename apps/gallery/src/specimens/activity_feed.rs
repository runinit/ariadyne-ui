use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn base_entries(on_undo_brief: EventHandler<MouseEvent>) -> Vec<ActivityEntry> {
    vec![
        ActivityEntry {
            id: "note".into(),
            title: "Added a useful detail".into(),
            description: Some("The welcome screen makes the next action obvious.".into()),
            actor: Some(ActivityActor::new("Mira Shah")),
            timestamp: Some("10:42".into()),
            date_time: Some("2026-09-08T10:42:00+05:30".into()),
            group: Some("8 September".into()),
            badge: Some(ActivityBadge::new("Note").with_variant(BadgeVariant::YellowSoft)),
            content: None,
        },
        ActivityEntry {
            id: "review".into(),
            title: "Gave the final step more room".into(),
            description: Some("The flow reads clearly to the last screen.".into()),
            actor: Some(ActivityActor::new("Mira Shah")),
            timestamp: Some("10:31".into()),
            date_time: Some("2026-09-08T10:31:00+05:30".into()),
            group: Some("8 September".into()),
            badge: None,
            content: None,
        },
        ActivityEntry {
            id: "polish".into(),
            title: "Tidied the spacing".into(),
            description: None,
            actor: Some(ActivityActor::new("Mira Shah")),
            timestamp: Some("09:40".into()),
            date_time: Some("2026-09-08T09:40:00+05:30".into()),
            group: Some("8 September".into()),
            badge: None,
            content: None,
        },
        ActivityEntry {
            id: "draft".into(),
            title: "Saved the opening draft".into(),
            description: Some("Ready for a fresh pair of eyes.".into()),
            actor: Some(ActivityActor::new("Arun Rao")),
            timestamp: Some("16:30".into()),
            date_time: Some("2026-09-07T16:30:00+05:30".into()),
            group: Some("7 September".into()),
            badge: Some(ActivityBadge::new("Draft").with_variant(BadgeVariant::OliveSoft)),
            content: None,
        },
        ActivityEntry {
            id: "brief".into(),
            title: "Collected the starting notes".into(),
            description: Some("Audience, tone, and the three goals.".into()),
            actor: None,
            timestamp: Some("16:12".into()),
            date_time: Some("2026-09-07T16:12:00+05:30".into()),
            group: Some("7 September".into()),
            badge: None,
            content: Some(rsx! {
                Button {
                    id: "undo-brief",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    style: "justify-self:start",
                    onclick: on_undo_brief,
                    "Undo"
                }
            }),
        },
    ]
}

#[component]
pub fn Specimen() -> Element {
    let mut look = use_signal(|| ActivityFeedVariant::Thread);
    let mut prepended = use_signal(|| false);
    let mut cleared = use_signal(|| false);
    let mut removed_brief = use_signal(|| false);

    let on_undo_brief = use_callback(move |_: MouseEvent| {
        removed_brief.set(true);
    });

    let entries = use_memo(move || {
        if cleared() {
            return Vec::new();
        }
        let mut items = base_entries(on_undo_brief);
        if removed_brief() {
            items.retain(|e| e.id != "brief");
        }
        if prepended() {
            items.insert(
                0,
                ActivityEntry {
                    id: "fresh".into(),
                    title: "Added an example update".into(),
                    description: Some("Inserted ahead of existing history.".into()),
                    actor: Some(ActivityActor::new("Mira Shah")),
                    timestamp: Some("10:50".into()),
                    date_time: Some("2026-09-08T10:50:00+05:30".into()),
                    group: Some("8 September".into()),
                    badge: Some(ActivityBadge::new("New").with_variant(BadgeVariant::BlueSoft)),
                    content: None,
                },
            );
        }
        items
    });

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center",
                button {
                    id: "look-thread",
                    r#type: "button",
                    "aria-pressed": if look() == ActivityFeedVariant::Thread { "true" } else { "false" },
                    style: "min-height:36px;padding:0 12px;border:1px solid var(--v-border);border-radius:999px;background:var(--v-canvas);color:var(--v-text);font-size:13px;cursor:pointer",
                    onclick: move |_| look.set(ActivityFeedVariant::Thread),
                    "Thread"
                }
                button {
                    id: "look-ledger",
                    r#type: "button",
                    "aria-pressed": if look() == ActivityFeedVariant::Ledger { "true" } else { "false" },
                    style: "min-height:36px;padding:0 12px;border:1px solid var(--v-border);border-radius:999px;background:var(--v-canvas);color:var(--v-text);font-size:13px;cursor:pointer",
                    onclick: move |_| look.set(ActivityFeedVariant::Ledger),
                    "Ledger"
                }
                button {
                    id: "look-bursts",
                    r#type: "button",
                    "aria-pressed": if look() == ActivityFeedVariant::Bursts { "true" } else { "false" },
                    style: "min-height:36px;padding:0 12px;border:1px solid var(--v-border);border-radius:999px;background:var(--v-canvas);color:var(--v-text);font-size:13px;cursor:pointer",
                    onclick: move |_| look.set(ActivityFeedVariant::Bursts),
                    "Bursts"
                }
                button {
                    id: "btn-prepend",
                    r#type: "button",
                    style: "min-height:36px;padding:0 12px;border:1px solid var(--v-border);border-radius:999px;background:var(--v-canvas);color:var(--v-text);font-size:13px;cursor:pointer",
                    onclick: move |_| {
                        cleared.set(false);
                        prepended.set(true);
                    },
                    "Prepend"
                }
                button {
                    id: "btn-clear",
                    r#type: "button",
                    style: "min-height:36px;padding:0 12px;border:1px solid var(--v-border);border-radius:999px;background:var(--v-canvas);color:var(--v-text);font-size:13px;cursor:pointer",
                    onclick: move |_| cleared.set(true),
                    "Clear"
                }
                button {
                    id: "btn-reset",
                    r#type: "button",
                    style: "min-height:36px;padding:0 12px;border:1px solid var(--v-border);border-radius:999px;background:var(--v-canvas);color:var(--v-text);font-size:13px;cursor:pointer",
                    onclick: move |_| {
                        look.set(ActivityFeedVariant::Thread);
                        prepended.set(false);
                        cleared.set(false);
                        removed_brief.set(false);
                    },
                    "Reset"
                }
            }
            ActivityFeed {
                title: "Project updates",
                description: "Recent notes from the workspace.",
                entries,
                variant: look(),
                initial_visible: 3,
                page_size: 2,
            }
        }
    }
}
