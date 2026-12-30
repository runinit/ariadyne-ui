//! Server-rendered routing relationships and resting state of [`CircuitBoard`].

use crate::common;

use ariadyne_ui::ui::CircuitBoard;
use dioxus::prelude::*;

#[test]
fn labels_each_branch_and_never_replays_on_mount() {
    fn app() -> Element {
        rsx! {
            CircuitBoard {
                label: "Delivery",
                inputs: vec!["Tests".to_string(), "Docs".to_string()],
                hub: "Release".to_string(),
                outputs: vec!["Registry".to_string(), "Preview".to_string()],
                replay_key: 4_u64,
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"data-slot="circuit-board""#,
            r#"role="group""#,
            r#"aria-label="Delivery""#,
            r#"role="list""#,
            r#"aria-label="Inputs to Release""#,
            r#"data-part="input">Tests</bdi>"#,
            r#"data-part="input">Docs</bdi>"#,
            r#"data-part="hub""#,
            "<bdi>Release</bdi>",
            r#"aria-label="Outputs from Release""#,
            r#"data-part="output">Registry</bdi>"#,
            r#"data-part="output">Preview</bdi>"#,
        ],
    );
    assert_eq!(html.matches(r#"aria-hidden="true""#).count(), 4);
    let (before, after) = html.split_once(r#"data-part="hub""#).unwrap();
    assert!(before.contains("Inputs to Release"));
    assert!(after.contains("Outputs from Release"));
    common::assert_lacks(&html, &["data-replay"]);
}

#[test]
fn omits_empty_branches_and_forwards_overrides() {
    fn app() -> Element {
        rsx! {
            CircuitBoard {
                label: "Default",
                inputs: Vec::<String>::new(),
                hub: "Timer".to_string(),
                outputs: Vec::<String>::new(),
                class: "mine",
                id: "example",
                aria_label: "Schedule",
            }
        }
    }
    let html = common::render(app);
    common::assert_has(
        &html,
        &[
            r#"class="v-circuit-board mine""#,
            r#"id="example""#,
            r#"aria-label="Schedule""#,
            "<bdi>Timer</bdi>",
        ],
    );
    common::assert_lacks(&html, &["Default", "<ul", "data-branch", "trace"]);
}

#[test]
fn allows_a_source_only_route() {
    fn app() -> Element {
        rsx! {
            CircuitBoard {
                label: "Log sink",
                inputs: vec!["Events".to_string()],
                hub: "Log".to_string(),
                outputs: Vec::<String>::new(),
            }
        }
    }
    let html = common::render(app);
    common::assert_has(&html, &["Inputs to Log", "Events"]);
    common::assert_lacks(&html, &["Outputs from", r#"data-branch="output""#]);
}
