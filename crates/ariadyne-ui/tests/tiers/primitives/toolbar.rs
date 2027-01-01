//! Server-rendered markup contract for `Toolbar`, `ToolbarGroup`, `ToolbarButton`, `ToolbarToggle`, and `ToolbarSeparator`.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::{
    Slot,
    ui::{
        Direction, DirectionProvider, Toolbar, ToolbarButton, ToolbarGroup, ToolbarOrientation,
        ToolbarSeparator, ToolbarToggle,
    },
};
use dioxus::prelude::*;

#[test]
fn toolbar_renders_orientation_dir_override_and_inheritance() {
    let default_html = render(|| {
        rsx! {
            Toolbar { aria_label: "Formatting",
                ToolbarButton { "Undo" }
                ToolbarSeparator {}
                ToolbarButton { "Redo" }
            }
        }
    });
    assert_has(
        &default_html,
        &[
            r#"class="v-toolbar""#,
            r#"role="toolbar""#,
            r#"aria-label="Formatting""#,
            r#"aria-orientation="horizontal""#,
            r#"data-orientation="horizontal""#,
            r#"dir="ltr""#,
            r#"data-slot="toolbar""#,
            r#"role="separator""#,
            r#"aria-orientation="vertical""#,
            r#"data-orientation="vertical""#,
        ],
    );

    let inherited_html = render(|| {
        rsx! {
            DirectionProvider { dir: Direction::Rtl,
                Toolbar {
                    id: "inherited",
                    orientation: ToolbarOrientation::Vertical,
                    ToolbarSeparator {}
                    ToolbarSeparator { orientation: ToolbarOrientation::Vertical }
                }
                Toolbar {
                    id: "override",
                    dir: Direction::Ltr,
                    ToolbarButton { "Copy" }
                }
            }
        }
    });
    assert_has(
        &inherited_html,
        &[
            r#"id="inherited""#,
            r#"dir="rtl""#,
            r#"aria-orientation="vertical""#,
            r#"aria-orientation="horizontal""#,
            r#"id="override""#,
            r#"dir="ltr""#,
        ],
    );
    assert_eq!(
        inherited_html
            .matches(r#"data-slot="toolbar-separator""#)
            .count(),
        2
    );
}

#[test]
fn toolbar_toggle_handles_uncontrolled_controlled_false_and_disabled() {
    let html = render(|| {
        rsx! {
            Toolbar {
                ToolbarToggle { id: "t-default", "Italic" }
                ToolbarToggle { id: "t-uncontrolled", default_pressed: true, "Bold" }
                ToolbarToggle { id: "t-controlled-on", pressed: true, "Underline" }
                ToolbarToggle {
                    id: "t-controlled-off",
                    pressed: false,
                    default_pressed: true,
                    "Strike"
                }
                ToolbarToggle {
                    id: "t-disabled",
                    disabled: true,
                    default_pressed: true,
                    "Code"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="toolbar-toggle""#,
            r#"data-toolbar-item="""#,
            r#"aria-pressed="false""#,
            r#"data-state="off""#,
            r#"aria-pressed="true""#,
            r#"data-state="on""#,
            " disabled",
            r#"data-disabled="true""#,
            r#"aria-disabled="true""#,
        ],
    );
    assert_eq!(html.matches(r#"aria-pressed="false""#).count(), 2, "{html}");
    assert_eq!(html.matches(r#"aria-pressed="true""#).count(), 3, "{html}");
    assert_eq!(html.matches(r#"data-state="off""#).count(), 2, "{html}");
    assert_eq!(html.matches(r#"data-state="on""#).count(), 3, "{html}");
}

#[test]
fn toolbar_group_and_as_forwarding_preserve_semantics_and_merge_attributes() {
    let html = render(|| {
        rsx! {
            Toolbar { class: "editor-bar", "data-testid": "bar",
                ToolbarGroup { aria_label: "Links", class: "links",
                    ToolbarButton {
                        class: "help-link",
                        r#as: move |slot: Slot| rsx! { a { href: "/help", ..slot.attributes, {slot.children} } },
                        "Help"
                    }
                    ToolbarButton {
                        disabled: true,
                        r#as: move |slot: Slot| rsx! { a { href: "/locked", ..slot.attributes, {slot.children} } },
                        "Locked"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-toolbar editor-bar""#,
            r#"data-testid="bar""#,
            r#"class="v-toolbar__group links""#,
            r#"role="group""#,
            r#"aria-label="Links""#,
            r#"<a "#,
            r#"href="/help""#,
            r#"class="v-toolbar__button help-link""#,
            r#"data-toolbar-item="""#,
            r#"href="/locked""#,
            r#"tabindex="-1""#,
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
        ],
    );
    assert_lacks(&html, &[r#"type="button""#]);
}
