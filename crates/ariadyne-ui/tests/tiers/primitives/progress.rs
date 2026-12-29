//! Server-rendered markup of `Progress` and `ProgressIndicator`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn progress_exposes_progressbar_range_and_unavailable_state() {
    let determinate = render(|| {
        rsx! {
            Progress {
                value: Some(45.0),
                max: 100.0,
                appearance: ProgressAppearance::Orbit,
                aria_label: "Upload",
            }
        }
    });
    assert_has(
        &determinate,
        &[
            r#"role="progressbar""#,
            r#"aria-valuemin="0""#,
            r#"aria-valuemax="100""#,
            r#"aria-valuenow="45""#,
            r#"data-state="determinate""#,
            r#"data-appearance="orbit""#,
            "45%",
        ],
    );
    assert_lacks(&determinate, &["aria-valuetext"]);

    let unavailable = render(|| rsx! { Progress { aria_label: "Sync" } });
    assert_has(
        &unavailable,
        &[
            r#"class="v-track -unavail""#,
            r#"data-state="unavailable""#,
            r#"aria-valuetext="Unavailable""#,
        ],
    );
    assert_lacks(&unavailable, &["aria-valuenow"]);
}

#[test]
fn progress_supports_custom_indicator_children() {
    let html = render(|| {
        rsx! {
            Progress { value: Some(60.0),
                ProgressIndicator { style: "--p:60%;--c:var(--v-pink)" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-custom="true""#,
            r#"data-slot="progress-indicator""#,
            "--p:60%;--c:var(--v-pink)",
        ],
    );
}
