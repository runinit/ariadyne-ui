//! Server-rendered markup contract for `Popover` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_dialog_aria_and_omits_content() {
    let html = render(|| {
        rsx! {
            Popover {
                PopoverTrigger { id: "open", "Details" }
                PopoverContent { p { "Hidden body" } }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"type="button""#,
            r#"aria-haspopup="dialog""#,
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            r#"data-slot="popover-trigger""#,
            r#"data-part="trigger""#,
            r#"id="open""#,
        ],
    );
    assert_lacks(
        &html,
        &["aria-controls=", r#"role="dialog""#, "Hidden body"],
    );
}

#[test]
fn open_popover_renders_wrapper_dialog_close_and_alignment() {
    let html = render(|| {
        rsx! {
            Popover { default_open: true,
                PopoverTrigger { "Info" }
                PopoverPortal {
                    PopoverContent {
                        side: Side::Top,
                        align: Align::End,
                        class: "custom-panel",
                        "aria-label": "Workspace info",
                        p { "Visible body" }
                        PopoverClose { "Done" }
                    }
                }
            }
        }
    });
    assert_lacks(
        &html,
        &[
            "data-surface-cut",
            "data-surface-role",
            r#"data-slot="surface-face""#,
        ],
    );
    assert_has(
        &html,
        &[
            r#"aria-expanded="true""#,
            "aria-controls=",
            r#"data-state="open""#,
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"role="dialog""#,
            r#"tabindex="-1""#,
            r#"data-slot="popover-content""#,
            r#"data-part="content""#,
            r#"data-side="top""#,
            r#"data-align="end""#,
            r#"aria-label="Workspace info""#,
            "v-popover",
            "custom-panel",
            r#"data-slot="popover-close""#,
            r#"data-part="close""#,
            "Visible body",
        ],
    );
}

#[test]
fn anchor_and_as_child_forwarding_and_inline_mode() {
    let html = render(|| {
        rsx! {
            Popover { default_open: true,
                PopoverAnchor {
                    r#as: |slot: Slot| rsx! { span { class: "anchor-host", ..slot.attributes, {slot.children} } },
                    "Anchor"
                }
                PopoverTrigger {
                    r#as: |slot: Slot| rsx! { a { href: "#details", ..slot.attributes, {slot.children} } },
                    "Open"
                }
                PopoverContent {
                    portal: false,
                    "Inline"
                    PopoverClose {
                        r#as: |slot: Slot| rsx! { span { role: "button", ..slot.attributes, {slot.children} } },
                        "Dismiss"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<span class="anchor-host""#,
            r#"data-slot="popover-anchor""#,
            r#"data-part="anchor""#,
            r##"<a href="#details""##,
            r#"data-slot="popover-trigger""#,
            r#"<span role="button""#,
            r#"data-slot="popover-close""#,
            "Inline",
        ],
    );
    assert_lacks(&html, &[r#"popover="manual""#]);
}

#[test]
fn caller_overrides_win_on_content() {
    let html = render(|| {
        rsx! {
            Popover { open: Some(true),
                PopoverTrigger { "Open" }
                PopoverContent {
                    id: "caller-id",
                    class: "caller-class",
                    "data-side": "left",
                    "Panel"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="caller-id""#,
            "v-popover",
            "caller-class",
            r#"data-side="left""#,
        ],
    );
}

#[test]
fn popover_applies_overlay_geometry_to_the_panel_and_accepts_an_override() {
    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Popover { default_open: true,
                    PopoverContent { "Details" }
                }
            }
        }
    });
    let (wrapper, panel) = html.split_once(r#"class="v-popover""#).unwrap();
    assert_lacks(wrapper, &["data-surface-role", "data-surface-cut"]);
    assert_has(
        panel,
        &[
            r#"data-surface-role="overlay""#,
            r#"data-surface-cut="true""#,
            r#"data-slot="surface-face""#,
            r#"data-morph="none""#,
            "--v-cut-se:20px",
        ],
    );

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Popover { default_open: true,
                    PopoverContent { surface: SurfaceStyle::soft(), "Details" }
                }
            }
        }
    });
    assert_has(&local, &["--v-control-radius:8px"]);
    assert_lacks(&local, &["data-surface-cut", "surface-face"]);
}
