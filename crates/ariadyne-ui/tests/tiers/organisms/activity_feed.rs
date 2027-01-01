//! Markup contract tests for `ActivityFeed`.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_entries() -> Vec<ActivityEntry> {
    vec![
        ActivityEntry {
            id: "e1".into(),
            title: "Added a useful detail".into(),
            description: Some("Make the next action obvious.".into()),
            actor: Some(ActivityActor::new("Mira Shah")),
            timestamp: Some("10:42".into()),
            date_time: Some("2026-10-07T10:42:00+05:30".into()),
            group: Some("Today".into()),
            badge: Some(ActivityBadge::new("Note").with_variant(BadgeVariant::YellowSoft)),
            content: None,
        },
        ActivityEntry {
            id: "e2".into(),
            title: "Gave the final step more room".into(),
            description: None,
            actor: Some(ActivityActor::new(" Mira Shah ")),
            timestamp: Some("10:31".into()),
            date_time: Some("2026-10-07T10:31:00+05:30".into()),
            group: Some("Today".into()),
            badge: None,
            content: None,
        },
        ActivityEntry {
            id: "e3".into(),
            title: "Refined copy".into(),
            description: None,
            actor: Some(ActivityActor::new("Mira Shah")),
            timestamp: Some("09:40".into()),
            date_time: Some("2026-10-07T09:40:00+05:30".into()),
            group: Some("Today".into()),
            badge: None,
            content: None,
        },
        ActivityEntry {
            id: "e4".into(),
            title: "Saved opening draft".into(),
            description: None,
            actor: Some(ActivityActor::new("Arun Rao")),
            timestamp: Some("09:35".into()),
            date_time: Some("2026-10-07T09:35:00+05:30".into()),
            group: Some("Today".into()),
            badge: Some(ActivityBadge::new("Draft").with_variant(BadgeVariant::OliveSoft)),
            content: None,
        },
        ActivityEntry {
            id: "e5".into(),
            title: "Collected starting notes".into(),
            description: None,
            actor: None,
            timestamp: Some("16:12".into()),
            date_time: Some("2026-10-06T16:12:00+05:30".into()),
            group: Some("Yesterday".into()),
            badge: None,
            content: None,
        },
    ]
}

#[test]
fn default_thread_variant_renders_ordered_list_brand_star_and_pagination() {
    let html = common::render(|| {
        rsx! {
            ActivityFeed {
                title: "History",
                description: "Workspace updates.",
                entries: sample_entries(),
                initial_visible: 3,
                page_size: 2,
            }
        }
    });

    assert!(html.starts_with("<section"), "{html}");
    assert!(html.contains(r#"data-slot="activity-feed""#), "{html}");
    assert!(html.contains(r#"data-variant="thread""#), "{html}");
    assert!(
        html.contains(r#"aria-labelledby="activity-feed-title-"#),
        "{html}"
    );
    assert!(html.contains(r#"aria-label="5 activities""#), "{html}");
    assert!(html.contains(r#"role="list""#), "{html}");
    assert!(
        html.contains(r#"class="v-activity-feed__thread""#),
        "{html}"
    );
    assert!(!html.contains("data-first"), "thread has no runs: {html}");
    assert!(
        !html.contains("<details"),
        "thread has no disclosures: {html}"
    );
    assert!(html.contains("Show 2 more"), "{html}");
    assert!(html.contains("3 of 5"), "{html}");
    assert!(
        html.contains(r#"datetime="2026-10-07T10:42:00+05:30""#),
        "{html}"
    );
    assert!(!html.contains(r#"data-activity-entry="e4""#), "{html}");
}

#[test]
fn ledger_and_bursts_variants_group_and_render_brand_star() {
    let ledger = common::render(|| {
        rsx! {
            ActivityFeed {
                aria_label: "Ledger history",
                variant: ActivityFeedVariant::Ledger,
                entries: sample_entries(),
            }
        }
    });
    assert!(ledger.contains(r#"data-variant="ledger""#), "{ledger}");
    assert!(
        ledger.contains(r#"aria-label="Ledger history""#),
        "{ledger}"
    );
    assert!(ledger.contains(r#"data-brand="""#), "{ledger}");
    assert!(
        ledger.contains(r#"class="v-activity-feed__run-name""#),
        "{ledger}"
    );
    assert!(ledger.contains(r#"data-first="true""#), "{ledger}");
    assert!(ledger.contains(r#"data-last="true""#), "{ledger}");
    assert!(ledger.contains(r#"data-day-end="true""#), "{ledger}");
    assert!(
        !ledger.contains(r#"class="v-activity-feed__thread""#),
        "{ledger}"
    );

    let bursts = common::render(|| {
        rsx! {
            ActivityFeed {
                variant: ActivityFeedVariant::Bursts,
                entries: sample_entries(),
            }
        }
    });
    assert!(bursts.contains(r#"data-variant="bursts""#), "{bursts}");
    assert!(bursts.contains(r#"aria-label="Activity""#), "{bursts}");
    assert!(bursts.contains(r#"data-burst="true""#), "{bursts}");
    assert!(bursts.contains("2 updates"), "{bursts}");
    assert!(bursts.contains("<details"), "{bursts}");
    assert!(bursts.contains("<summary"), "{bursts}");
}

#[test]
fn empty_state_caller_attributes_and_overrides_work() {
    let default_empty = common::render(|| {
        rsx! {
            ActivityFeed {
                entries: Vec::<ActivityEntry>::new(),
                class: "custom-feed",
                id: "my-feed",
            }
        }
    });
    assert!(default_empty.contains("No activity yet"), "{default_empty}");
    assert!(
        default_empty.contains("Updates appear here as they are added."),
        "{default_empty}"
    );
    assert!(default_empty.contains(r#"id="my-feed""#), "{default_empty}");
    assert!(
        default_empty.contains("v-activity-feed custom-feed"),
        "{default_empty}"
    );
    assert!(
        default_empty.contains(r#"role="status""#),
        "{default_empty}"
    );

    let custom_empty = common::render(|| {
        rsx! {
            ActivityFeed {
                aria_labelledby: "external-heading",
                entries: Vec::<ActivityEntry>::new(),
                empty: Some(rsx! { p { "Nothing here" } }),
            }
        }
    });
    assert!(custom_empty.contains("Nothing here"), "{custom_empty}");
    assert!(!custom_empty.contains("No activity yet"), "{custom_empty}");
    assert!(
        custom_empty.contains(r#"aria-labelledby="external-heading""#),
        "{custom_empty}"
    );
    assert!(
        !custom_empty.contains(r#"aria-label="Activity""#),
        "{custom_empty}"
    );
}

#[test]
fn bursts_group_short_and_cross_offset_timestamps_consistently() {
    for (first_dt, second_dt) in [
        ("2026-10-07T10:00:00+05", "2026-10-07T10:10:00+05"),
        ("2026-10-07T10:00:00+05", "2026-10-07T05:10:00Z"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(first_dt, second_dt): (&'static str, &'static str)| {
                let entries = vec![
                    ActivityEntry {
                        id: "e1".into(),
                        title: "First update".into(),
                        description: None,
                        actor: Some(ActivityActor::new("Mira Shah")),
                        timestamp: Some("10:00".into()),
                        date_time: Some(first_dt.into()),
                        group: Some("Today".into()),
                        badge: None,
                        content: None,
                    },
                    ActivityEntry {
                        id: "e2".into(),
                        title: "Second update".into(),
                        description: None,
                        actor: Some(ActivityActor::new("Mira Shah")),
                        timestamp: Some("10:10".into()),
                        date_time: Some(second_dt.into()),
                        group: Some("Today".into()),
                        badge: None,
                        content: None,
                    },
                ];
                rsx! {
                    ActivityFeed {
                        variant: ActivityFeedVariant::Bursts,
                        entries,
                    }
                }
            },
            (first_dt, second_dt),
        );
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(
            html.contains(r#"data-burst="true""#),
            "{first_dt}/{second_dt}: {html}"
        );
        assert!(html.contains("2 updates"), "{first_dt}/{second_dt}: {html}");
    }
}
