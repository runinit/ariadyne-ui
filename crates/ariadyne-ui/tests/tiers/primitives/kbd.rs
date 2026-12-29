//! Server-rendered markup of `Kbd`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn kbd_renders_semantic_keycap_with_slot_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            p {
                "Open search with "
                Kbd { id: "cmd", class: "mine", title: "Command key", "⌘" }
                " "
                Kbd { style: "color:red", aria_label: "Key K", "K" }
                "."
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<kbd"#,
            r#"id="cmd""#,
            r#"class="v-kbd mine""#,
            r#"data-slot="kbd""#,
            r#"data-part="root""#,
            r#"title="Command key""#,
            "⌘",
            r#"style="color:red""#,
            r#"aria-label="Key K""#,
            "K",
        ],
    );
}

#[test]
fn kbd_supports_custom_element_via_as_slot() {
    let html = render(|| {
        rsx! {
            Kbd {
                class: "inline-key",
                r#as: |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                "Esc"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<span"#,
            r#"class="v-kbd inline-key""#,
            r#"data-slot="kbd""#,
            r#"data-part="root""#,
            "Esc",
        ],
    );
    assert!(
        !html.contains("<kbd"),
        "expected <span> instead of <kbd>: {html}"
    );
}
