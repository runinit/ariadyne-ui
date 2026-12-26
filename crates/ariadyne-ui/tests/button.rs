//! Server-rendered markup of `Button`.

mod common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn styles_follow_props_and_the_caller_wins() {
    let html = render(|| {
        rsx! {
            Button {
                variant: ButtonVariant::Accent,
                size: ButtonSize::Lg,
                shape: ButtonShape::Card,
                full_width: true,
                class: "mine",
                "data-slot": "save",
                "Save"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-btn -accent -lg -card -block mine""#,
            r#"type="button""#,
            r#"data-slot="save""#,
            r#"data-state="rest""#,
            "Save</button>",
        ],
    );
    assert_lacks(&html, &["aria-busy", "aria-disabled"]);
}

#[test]
fn loading_is_announced_and_stays_focusable() {
    let html = render(|| rsx! { Button { loading: true, "Save" } });
    assert_has(
        &html,
        &[
            r#"aria-busy="true""#,
            r#"aria-disabled="true""#,
            r#"data-state="busy""#,
            r#"data-slot="button-loading""#,
        ],
    );
    assert_lacks(&html, &[" disabled"]);
}

#[test]
fn disabled_uses_the_native_attribute() {
    let html = render(|| rsx! { Button { disabled: true, "Save" } });
    assert_has(&html, &[" disabled", r#"data-state="disabled""#]);
}

#[test]
fn another_element_takes_the_attributes_but_not_the_native_ones() {
    let html = render(|| {
        rsx! {
            Button {
                disabled: true,
                r#as: |slot: Slot| rsx! { a { href: "/a", ..slot.attributes, {slot.children} } },
                "Go"
            }
        }
    });
    assert_has(
        &html,
        &[
            "<a ",
            r#"href="/a""#,
            r#"tabindex="-1""#,
            r#"aria-disabled="true""#,
        ],
    );
    assert_lacks(&html, &["type=", " disabled"]);
}
