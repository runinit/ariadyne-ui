//! Server-rendered markup contract for `MotionDrawer`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_drawer_exposes_dialog_trigger_and_omits_layer() {
    let html = render(|| {
        rsx! {
            MotionDrawer {
                title: "Chapters",
                trigger_label: "Open chapters",
                "Navigation"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="motion-drawer""#,
            r#"data-variant="default""#,
            "v-motion-drawer",
            "v-motion-drawer__launcher",
            "v-motion-drawer__trigger",
            r#"aria-haspopup="dialog""#,
            r#"aria-expanded="false""#,
            r#"data-state="closed""#,
            "Open chapters",
        ],
    );
    assert_lacks(
        &html,
        &[
            "aria-controls=",
            r#"data-slot="motion-drawer-overlay""#,
            r#"data-slot="motion-drawer-content""#,
            r#"role="dialog""#,
        ],
    );
}

#[test]
fn open_default_drawer_renders_overlay_before_dialog_with_top_layer_attrs() {
    let html = render(|| {
        rsx! {
            MotionDrawer {
                title: "Chapters",
                description: "Move through the guide.",
                default_open: true,
                close_label: "Close chapters",
                nav { aria_label: "Chapters", a { href: "#a", "Overview" } }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-expanded="true""#,
            "aria-controls=",
            r#"data-slot="motion-drawer-overlay""#,
            r#"data-aria-hidden="true""#,
            r#"aria-hidden="true""#,
            r#"popover="manual""#,
            "v-motion-drawer__overlay",
            r#"data-slot="motion-drawer-content""#,
            r#"data-variant="default""#,
            r#"data-side="left""#,
            r#"dir="ltr""#,
            r#"role="dialog""#,
            r#"aria-modal="true""#,
            "aria-labelledby=",
            "aria-describedby=",
            r#"tabindex="-1""#,
            "--drawer-width:300px",
            "v-motion-drawer__top",
            "v-motion-drawer__title",
            "v-motion-drawer__description",
            "v-motion-drawer__body-region",
            "v-motion-drawer__body",
            r#"data-lenis-prevent="true""#,
            r#"data-slot="element-scrollbar""#,
            r#"data-no-drawer-drag="true""#,
            r#"aria-label="Close chapters""#,
            "Chapters",
            "Move through the guide.",
            "Overview",
        ],
    );
    let overlay_pos = html
        .find(r#"data-slot="motion-drawer-overlay""#)
        .expect("overlay present");
    let content_pos = html
        .find(r#"data-slot="motion-drawer-content""#)
        .expect("content present");
    assert!(
        overlay_pos < content_pos,
        "overlay must precede content in DOM order"
    );
}

#[test]
fn floating_bottom_and_legacy_stack_variants_emit_expected_structure() {
    let floating = render(|| {
        rsx! {
            MotionDrawer {
                title: "Quick actions",
                variant: MotionDrawerVariant::Floating,
                default_open: true,
                "Actions"
            }
        }
    });
    assert_has(
        &floating,
        &[
            r#"data-variant="floating""#,
            "--drawer-width:360px",
            "sr-only",
        ],
    );

    let bottom = render(|| {
        rsx! {
            MotionDrawer {
                title: "Layout tray",
                variant: MotionDrawerVariant::Bottom,
                default_open: true,
                "Options"
            }
        }
    });
    assert_has(
        &bottom,
        &[
            r#"data-variant="bottom""#,
            "--drawer-width:640px",
            "v-motion-drawer__grip",
        ],
    );

    let legacy_stack = render(|| {
        rsx! {
            MotionDrawer {
                title: "Workspace",
                variant: MotionDrawerVariant::Stack,
                default_open: true,
                "Legacy stack content"
            }
        }
    });
    assert_has(
        &legacy_stack,
        &[
            r#"data-variant="stack""#,
            "--drawer-width:540px",
            r#"data-sheet="1""#,
            r#"data-sheet="2""#,
            "v-motion-drawer__stack-sheet",
        ],
    );
    assert_lacks(&legacy_stack, &["data-stack-panels="]);
}

#[test]
fn stack_panels_render_folder_handles_active_heading_and_mounted_inactive_panes() {
    let html = render(|| {
        let panels = vec![
            MotionDrawerPanel::new("a", "Overview", rsx! { p { "First body" } }),
            MotionDrawerPanel::new("b", "Disabled details", rsx! { p { "Hidden disabled" } })
                .disabled(true),
            MotionDrawerPanel::new("c", "Review", rsx! { p { "Third body" } }).with_icon(
                rsx! { Icon { icon: icons::BOOK_OPEN, size: IconSize::Sm, "aria-hidden": "true" } },
            ),
        ];
        rsx! {
            MotionDrawer {
                title: "Compose report",
                description: "Move between report sections.",
                variant: MotionDrawerVariant::Stack,
                default_open: true,
                default_value: Some("a".to_string()),
                panels: Some(panels),
                close_label: "Close report",
                "Ignored fallback"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-stack-panels="true""#,
            r#"role="tablist""#,
            r#"aria-orientation="horizontal""#,
            r#"data-stack-card="""#,
            r#"data-active="true""#,
            r#"data-active="false""#,
            "v-motion-drawer__stack-outline",
            r#"vector-effect="non-scaling-stroke""#,
            r#"role="tab""#,
            r#"aria-selected="true""#,
            r#"aria-selected="false""#,
            r#"role="tabpanel""#,
            r#"data-slot="scroll-area""#,
            r#"aria-label="Overview content""#,
            r#"aria-label="Review content""#,
            r#"aria-hidden="true""#,
            r#"aria-hidden="false""#,
            "inert=",
            "hidden=",
            "First body",
            "Hidden disabled",
            "Third body",
            r#"aria-label="Close report""#,
            "v-motion-drawer__stack-card-header",
        ],
    );
    assert_lacks(
        &html,
        &["v-motion-drawer__top", "v-motion-drawer__stack-sheet"],
    );
}

#[test]
fn direction_provider_and_explicit_dir_resolve_physical_side() {
    let rtl_start = render(|| {
        rsx! {
            DirectionProvider { dir: TextDirection::Rtl,
                MotionDrawer {
                    title: "RTL Drawer",
                    side: MotionDrawerSide::Start,
                    default_open: true,
                    "Body"
                }
            }
        }
    });
    assert_has(&rtl_start, &[r#"dir="rtl""#, r#"data-side="right""#]);

    let rtl_override = render(|| {
        rsx! {
            DirectionProvider { dir: TextDirection::Rtl,
                MotionDrawer {
                    title: "LTR Override",
                    side: MotionDrawerSide::End,
                    dir: "ltr",
                    default_open: true,
                    "Body"
                }
            }
        }
    });
    assert_has(&rtl_override, &[r#"dir="ltr""#, r#"data-side="right""#]);
}

#[test]
fn custom_trigger_and_caller_root_attributes_are_preserved() {
    let html = render(|| {
        rsx! {
            MotionDrawer {
                id: "custom-root",
                class: "extra-root",
                "data-probe": "ok",
                title: "Custom",
                trigger: |slot: Slot| {
                    let mut attrs = slot.attributes;
                    attrs.push(Attribute::new("id", "custom-btn", None, false));
                    attrs.push(Attribute::new("disabled", true, None, false));
                    rsx! { button { ..attrs, "Custom launcher" } }
                },
                "Content"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="custom-root""#,
            "v-motion-drawer extra-root",
            r#"data-probe="ok""#,
            r#"id="custom-btn""#,
            r#"aria-haspopup="dialog""#,
            "disabled",
            "Custom launcher",
        ],
    );
    assert_lacks(&html, &["v-motion-drawer__trigger"]);
}
