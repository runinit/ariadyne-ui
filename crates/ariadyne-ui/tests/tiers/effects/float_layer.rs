//! Server-rendered FloatLayer wrapper and native slot contracts.

use crate::common;

use ariadyne_ui::{Slot, ui::FloatLayer};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn readable_wrapper_and_overrides() {
    let html = render(|| {
        rsx! {
            FloatLayer { "Default" }
            FloatLayer { class: "mine", role: "group", aria_label: "Notes",
                "data-slot": "notes", depth: -200.0, style: "color:inherit", "Notes" }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="float-layer""#,
            r#"data-float-layer="""#,
            r#"data-float-depth="32""#,
            r#"data-quiet="false""#,
            r#"data-active="false""#,
            "--float-x:0px",
            "--float-y:0px",
            "--float-reveal:1",
            r#"class="v-float-layer mine""#,
            r#"data-slot="notes""#,
            r#"data-float-depth="-180""#,
            r#"role="group""#,
            r#"aria-label="Notes""#,
            "color:inherit",
        ],
    );
    assert_lacks(&html, &["aria-hidden", "inert", "data-reveal"]);
}

#[test]
fn native_control_keeps_its_transform_and_identity() {
    let html = render(|| {
        rsx! {
            FloatLayer { depth: 48.0, aria_label: "Explore", style: "transform:rotate(3deg)",
                r#as: |slot: Slot| rsx! { button { r#type: "button", ..slot.attributes, {slot.children} } },
                "Explore"
            }
        }
    });
    assert!(html.starts_with("<button"), "{html}");
    assert_has(
        &html,
        &[
            r#"type="button""#,
            r#"aria-label="Explore""#,
            "transform:rotate(3deg)",
            "--float-reveal:1",
            r#"data-float-depth="48""#,
            ">Explore</button>",
        ],
    );
    assert_lacks(&html, &["<div", "aria-hidden", "inert", "data-slot"]);
}
