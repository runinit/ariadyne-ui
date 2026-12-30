//! Review a local release candidate, its rollback and the delivery route.

use ariadyne_ui::ui::{
    ActivityCalendar, AnnotatedText, AnnotatedTextVariant, BorderBeam, Button, ButtonSize,
    ButtonVariant, CalendarDate, Card, CardSize, CardTitle, CircuitBoard, CodeComparison,
    SectionTitle,
};
use dioxus::prelude::*;

const STABLE: &str =
    "[assets]\ncache_seconds = 60\ncompression = true\n\n[html]\ncache_seconds = 0\n";
const CANDIDATE: &str = "[assets]\ncache_seconds = 300\nstale_if_error = 30\ncompression = true\n\n[html]\ncache_seconds = 0\n";

#[component]
pub(super) fn ReleasesWorkflow() -> Element {
    let mut rollback = use_signal(|| false);
    let mut trace = use_signal(|| 0_u64);
    let builds = use_signal(|| {
        vec![
            2_u32, 3, 1, 4, 1, 0, 0, 3, 1, 5, 3, 2, 1, 0, 4, 2, 2, 6, 3, 0, 0, 2, 4, 8, 5, 6, 1, 0,
        ]
    });
    let (from, to, before, after) = if rollback() {
        ("1.8.0", "1.7.2", CANDIDATE, STABLE)
    } else {
        ("1.7.2", "1.8.0", STABLE, CANDIDATE)
    };
    rsx! {
        section { class: "wf-stack wf-releases", "data-testid": "releases", aria_label: "Release review",
            div { class: "wf-row-between",
                SectionTitle { "Review the web cache release" }
                Button {
                    size: ButtonSize::Lg,
                    variant: if rollback() { ButtonVariant::Secondary } else { ButtonVariant::Outline },
                    aria_pressed: rollback().to_string(),
                    onclick: move |_| { rollback.toggle(); trace.set(0); },
                    "Review rollback"
                }
            }
            div { class: "wf-release-grid",
                div { class: "wf-stack",
                    p { class: "wf-release-note",
                        "Compare "
                        AnnotatedText { "{from}" }
                        " to "
                        AnnotatedText { variant: AnnotatedTextVariant::Circle, "{to}" }
                        ". Only the asset cache changes. HTML stays uncached."
                    }
                    CodeComparison { label: "cache.toml", before, after }
                }
                ActivityCalendar {
                    label: "Successful builds",
                    start: CalendarDate { year: 2026, month: 6, day: 1 },
                    counts: builds,
                }
            }
            BorderBeam { replay_key: trace,
                Card { class: "wf-card", size: CardSize::Sm,
                    div { class: "wf-row-between",
                        CardTitle { "Delivery route" }
                        Button {
                            size: ButtonSize::Lg,
                            onclick: move |_| trace += 1,
                            "Trace release"
                        }
                    }
                    CircuitBoard {
                        label: "Build and distribution",
                        inputs: vec!["Tests".to_string(), "Site bundle".to_string()],
                        hub: format!("Release {to}"),
                        outputs: vec!["Registry".to_string(), "Preview".to_string()],
                        replay_key: trace,
                    }
                    p { class: "wf-status-line", role: "status",
                        if trace() == 0 {
                            "Trace the sample route without publishing anything."
                        } else {
                            "Tests and the site bundle feed {to}. Registry and Preview receive the same build."
                        }
                    }
                }
            }
        }
    }
}
