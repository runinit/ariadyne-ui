//! Server-rendered markup contract for the local target-cursor brackets.

use crate::common;

use ariadyne_ui::ui::TargetCursor;
use common::{assert_has, render};
use dioxus::prelude::*;

#[test]
fn renders_bracket_marker_and_children() {
    let html = render(|| {
        rsx! {
            TargetCursor {
                button { "First" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="target-cursor""#,
            r#"class="v-target-cursor""#,
            "<button>First</button>",
            r#"class="v-target-cursor__mark""#,
            r#"aria-hidden="true""#,
            "<i></i><i></i><i></i><i></i>",
        ],
    );
}

#[test]
fn merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            TargetCursor {
                class: "study",
                id: "cursor-host",
                style: "padding:12px",
                a { href: "#next", "Next" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-target-cursor study""#,
            r#"id="cursor-host""#,
            "padding:12px",
            r##"<a href="#next">Next</a>"##,
        ],
    );
}
