//! Markup contract tests for `MilestonePath`, ported from `upstream/tests/milestone-path.test.ts`.

use crate::common;

use ariadyne_ui::ui::{
    Milestone, MilestoneAction, MilestoneDuration, MilestonePath, MilestonePresentation,
    MilestoneStatusLabels, MilestoneTravel,
};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn extract_attr<'a>(fragment: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!(r#" {name}=""#);
    let start = fragment.find(&needle)? + needle.len();
    let rest = &fragment[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn slice_from_milestone<'a>(html: &'a str, id: &str) -> &'a str {
    let needle = format!(r#"data-milestone-id="{id}""#);
    let start = html
        .find(&needle)
        .unwrap_or_else(|| panic!("missing milestone {id} in {html}"));
    &html[start..]
}

#[test]
fn ssr_needs_carries_action_running_waits_for_client_and_upcoming_has_none() {
    let html = render(|| {
        let noop = use_callback(|()| {});
        let mut a = Milestone::complete("a", rsx! { "Plan" });
        a.description = Some(rsx! { "Shape the brief." });
        a.duration = Some(MilestoneDuration::Frozen {
            elapsed_ms: 65_000.0,
        });
        a.details = Some(rsx! { "Two notes" });

        let mut b = Milestone::needs(
            "b",
            rsx! { "Build" },
            MilestoneAction {
                label: "Try again".to_string(),
                on_action: noop,
            },
        );
        b.duration = Some(MilestoneDuration::Frozen {
            elapsed_ms: 3_725_000.0,
        });

        let mut c = Milestone::current("c", rsx! { "Ship" });
        c.duration = Some(MilestoneDuration::Running {
            started_at: 0.0,
            elapsed_ms: None,
        });
        c.steps = vec![
            Milestone::complete("c1", rsx! { "Pack" }),
            Milestone::current("c2", rsx! { "Send" }),
        ];

        let d = Milestone::upcoming("d", rsx! { "Rest" });

        rsx! {
            MilestonePath { items: vec![a, b, c, d] }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="milestone-path""#,
            r#"data-travel="seed""#,
            r#"aria-label="Milestones""#,
            r#"data-slot="milestone-path-provider""#,
            r#"data-slot="milestone-path-list""#,
            r#"role="list""#,
            r#"data-no-glide="""#,
            r#"data-flow="off""#,
            r#"data-root="""#,
            r#"Needs one action"#,
            r#"Try again"#,
            r#"v-milestone-path__action"#,
            r#"v-milestone-path__duration"#,
            r#"Elapsed time "#,
            r#"<b>1</b>:<b>05</b>"#,
            r#"<b>1</b>:<b>02</b>:<b>05</b>"#,
            r#"—"#,
            r#"v-milestone-path__details"#,
            r#"v-milestone-path__description"#,
            r#"Shape the brief."#,
            r#"Details"#,
        ],
    );

    // Details summary must be named by both its own id and the title id.
    let a_slice = slice_from_milestone(&html, "a");
    let a_end = a_slice.find("</details>").expect("details closing tag");
    let a_block = &a_slice[..a_end];
    let title_id = extract_attr(a_block, "id").expect("title id");
    let summary_start = a_block.find("<summary").expect("summary tag");
    let summary_tag = &a_block[summary_start..];
    let details_id = extract_attr(summary_tag, "id").expect("summary id");
    let labelled_by = extract_attr(summary_tag, "aria-labelledby").expect("summary label");
    assert_eq!(labelled_by, format!("{details_id} {title_id}"));

    // Upcoming row has no duration element.
    let d_slice = slice_from_milestone(&html, "d");
    assert_lacks(d_slice, &["v-milestone-path__duration"]);

    // Each list marks only its own active items with aria-current="step".
    assert_eq!(html.matches(r#"aria-current="step""#).count(), 3);
    assert!(slice_from_milestone(&html, "b")[..160].contains(r#"aria-current="step""#));
    assert!(slice_from_milestone(&html, "c")[..160].contains(r#"aria-current="step""#));
    assert!(slice_from_milestone(&html, "c2")[..160].contains(r#"aria-current="step""#));

    // All markers, connections, and both decorative layers are hidden from assistive tech.
    let marker_count = html.matches(r#"class="v-milestone-path__marker""#).count();
    assert!(marker_count >= 6);
    assert_eq!(
        html.matches(r#"class="v-milestone-path__organism""#)
            .count(),
        2
    );
    assert_eq!(
        html.matches(r#"aria-hidden="true" focusable="false" class="v-milestone-path__organism""#)
            .count(),
        2
    );
}

#[test]
fn needs_without_action_is_omitted_and_mismatched_duration_is_hidden() {
    let html = render(|| {
        let ok = Milestone::current("ok", rsx! { "Fine" });
        let mut bad_needs = Milestone::upcoming("bad", rsx! { "Broken" });
        bad_needs.state = ariadyne_ui::ui::MilestoneState::Needs;
        bad_needs.action = None;

        let mut bad_duration = Milestone::complete("bad-dur", rsx! { "Done" });
        bad_duration.duration = Some(MilestoneDuration::Running {
            started_at: 0.0,
            elapsed_ms: None,
        });

        rsx! {
            MilestonePath { items: vec![bad_dur_or(bad_duration), ok, bad_needs] }
        }
    });

    fn bad_dur_or(m: Milestone) -> Milestone {
        m
    }

    assert_has(
        &html,
        &[
            r#"data-milestone-id="ok""#,
            r#"data-milestone-id="bad-dur""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"data-milestone-id="bad""#, "v-milestone-path__duration"],
    );
}

#[test]
fn travel_characters_render_distinct_marks_and_deco() {
    fn render_travel(travel: MilestoneTravel) -> String {
        match travel {
            MilestoneTravel::Seed => render(|| {
                rsx! {
                    MilestonePath {
                        travel: MilestoneTravel::Seed,
                        items: vec![
                            Milestone::complete("a", rsx! { "Plan" }),
                            Milestone::current("b", rsx! { "Build" }),
                            Milestone::upcoming("c", rsx! { "Ship" }),
                        ],
                    }
                }
            }),
            MilestoneTravel::Droplet => render(|| {
                rsx! {
                    MilestonePath {
                        travel: MilestoneTravel::Droplet,
                        items: vec![
                            Milestone::complete("a", rsx! { "Plan" }),
                            Milestone::current("b", rsx! { "Build" }),
                            Milestone::upcoming("c", rsx! { "Ship" }),
                        ],
                    }
                }
            }),
            MilestoneTravel::Division => render(|| {
                rsx! {
                    MilestonePath {
                        travel: MilestoneTravel::Division,
                        items: vec![
                            Milestone::complete("a", rsx! { "Plan" }),
                            Milestone::current("b", rsx! { "Build" }),
                            Milestone::upcoming("c", rsx! { "Ship" }),
                        ],
                    }
                }
            }),
        }
    }

    let seed = render_travel(MilestoneTravel::Seed);
    let droplet = render_travel(MilestoneTravel::Droplet);
    let division = render_travel(MilestoneTravel::Division);

    assert_has(&seed, &[r#"data-travel="seed""#]);
    assert_lacks(
        &seed,
        &["v-milestone-path__check", "v-milestone-path__deco"],
    );

    assert_has(
        &droplet,
        &[
            r#"data-travel="droplet""#,
            r#"data-deco="depth""#,
            "v-milestone-path__check",
            "v-milestone-path__core",
        ],
    );
    assert_has(
        &division,
        &[
            r#"data-travel="division""#,
            r#"data-deco="membrane""#,
            "v-milestone-path__check",
            "v-milestone-path__core",
        ],
    );
}

#[test]
fn sequence_empty_custom_labels_select_and_overrides() {
    let seq_html = render(|| {
        let on_select = use_callback(|_: String| {});
        let mut disabled_step = Milestone::upcoming("s2", rsx! { "Launch" });
        disabled_step.disabled = true;

        rsx! {
            MilestonePath {
                id: "custom-path",
                class: "extra-class",
                title: rsx! { "Project journey" },
                description: rsx! { "Two steps to finish." },
                presentation: Some(MilestonePresentation::Sequence),
                status_labels: MilestoneStatusLabels {
                    complete: Some(rsx! { "Done!" }),
                    ..Default::default()
                },
                on_milestone_select: on_select,
                items: vec![
                    Milestone::complete("s1", rsx! { "Draft" }),
                    disabled_step,
                ],
            }
        }
    });

    assert_has(
        &seq_html,
        &[
            r#"id="custom-path""#,
            "extra-class",
            r#"data-presentation="sequence""#,
            r#"aria-labelledby=""#,
            r#"Project journey"#,
            r#"Two steps to finish."#,
            r#"Done!"#,
            r#"v-milestone-path__select"#,
            r#"disabled="true""#,
            r#"v-milestone-path__scroll"#,
            r#"aria-label="Milestone sequence""#,
            r#"Scroll to explore · 1 of 2 completed"#,
            r#"viewBox="0 0 100 36""#,
        ],
    );
    assert_lacks(&seq_html, &[r#"aria-label="Milestones""#]);

    let empty_html = render(|| {
        rsx! {
            MilestonePath { items: vec![] }
        }
    });
    assert_has(
        &empty_html,
        &[
            "No milestones yet",
            "Add the steps that matter to this journey.",
        ],
    );
}
