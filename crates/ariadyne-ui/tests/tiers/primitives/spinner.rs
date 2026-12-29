//! Server-rendered markup of `Spinner`.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn is_a_named_status_that_rests() {
    let html = render(|| rsx! { Spinner { class: "mine" } });
    assert_has(
        &html,
        &[
            r#"role="status""#,
            r#"aria-label="Working""#,
            r#"class="v-pulse mine""#,
            r#"data-appearance="bloom""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &["data-animated"]);
}

#[test]
fn a_label_shows_and_names_it() {
    let html = render(|| {
        rsx! {
            Spinner {
                label: "Saving",
                appearance: SpinnerAppearance::Relay,
                variant: SpinnerVariant::Point,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Saving""#,
            r#"class="v-pulse__label""#,
            r#"class="v-pulse -point""#,
            r#"data-appearance="relay""#,
            "Saving</span>",
        ],
    );
}
