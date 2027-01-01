//! Server-rendered markup contract for `Dialog` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn closed_trigger_exposes_dialog_aria_and_omits_content() {
    let html = render(|| {
        rsx! {
            Dialog {
                DialogTrigger { id: "open", "Open dialog" }
                DialogContent {
                    DialogTitle { "Settings" }
                    DialogDescription { "Manage preferences." }
                }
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
            r#"data-slot="dialog-trigger""#,
            r#"data-part="trigger""#,
            r#"data-dialog-open="""#,
            r#"id="open""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            "aria-controls=",
            r#"role="dialog""#,
            r#"data-slot="dialog-overlay""#,
            "Settings",
        ],
    );
}

#[test]
fn open_dialog_renders_overlay_content_close_and_appearance_attrs() {
    let html = render(|| {
        rsx! {
            Dialog { default_open: true,
                DialogTrigger { "Open" }
                DialogPortal {
                    DialogContent {
                        appearance: DialogAppearance::Confirmation,
                        show_close_button: true,
                        DialogHeader {
                            DialogTitle { "Give this idea a home." }
                            DialogDescription { "Keep this note locally." }
                        }
                        DialogBody { dir: Direction::Rtl, "aria-label": "Note detail",
                            p { "Body copy" }
                        }
                        DialogFooter {
                            DialogClose { "Cancel" }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-expanded="true""#,
            "aria-controls=",
            r#"data-slot="dialog-overlay""#,
            r#"data-part="overlay""#,
            r#"data-state="open""#,
            r#"data-aria-hidden="true""#,
            r#"aria-hidden="true""#,
            "v-scrim",
            r#"popover="manual""#,
            r#"pointer-events:auto"#,
            r#"role="dialog""#,
            r#"aria-modal="true""#,
            "aria-labelledby=",
            r#"tabindex="-1""#,
            r#"data-slot="dialog-content""#,
            r#"data-part="content""#,
            r#"data-appearance="confirmation""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            r#"data-stable-hit="""#,
            r#"data-slot="dialog-header""#,
            r#"data-part="header""#,
            "v-dialog__head",
            r#"data-slot="dialog-title""#,
            r#"data-part="title""#,
            "v-section",
            r#"data-slot="dialog-description""#,
            r#"data-part="description""#,
            "v-body-2",
            "v-dialog__body",
            r#"dir="rtl""#,
            r#"data-slot="scroll-area""#,
            r#"data-slot="scroll-area-viewport""#,
            r#"data-slot="dialog-footer""#,
            r#"data-part="footer""#,
            "v-dialog__actions",
            r#"data-slot="dialog-close""#,
            r#"data-part="close""#,
            r#"data-close="""#,
            r#"aria-label="Close""#,
            "v-dialog__close",
            r#"data-icon-name="x""#,
        ],
    );
}

#[test]
fn plain_dialog_omits_morph_and_appearance_attributes() {
    let html = render(|| {
        rsx! {
            Dialog { open: true,
                DialogTrigger { "Open" }
                DialogContent {
                    id: "custom-dialog",
                    class: "custom-class",
                    "data-appearance": "exhibit",
                    DialogTitle { "Plain" }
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
            r#"id="custom-dialog""#,
            "v-dialog custom-class",
            r#"data-appearance="exhibit""#,
            r#"data-stable-hit="""#,
        ],
    );
    assert_lacks(&html, &["data-morph=", "data-r=", r#"aria-label="Close""#]);
}

#[test]
fn editor_and_exhibit_appearances_and_as_child_forwarding() {
    let html = render(|| {
        rsx! {
            Dialog { default_open: true,
                DialogTrigger {
                    r#as: |slot: Slot| rsx! { a { href: "#edit", ..slot.attributes, {slot.children} } },
                    "Edit"
                }
                DialogContent { appearance: DialogAppearance::Editor, portal: false,
                    DialogTitle { "Edit note" }
                    DialogFooter {
                        DialogClose {
                            r#as: |slot: Slot| rsx! { span { role: "button", ..slot.attributes, {slot.children} } },
                            "Done"
                        }
                    }
                }
            }
            Dialog { default_open: true,
                DialogTrigger { "Exhibit" }
                DialogContent { appearance: DialogAppearance::Exhibit,
                    DialogTitle { "Field study" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"<a href="#edit""##,
            r#"data-appearance="editor""#,
            r#"<span role="button""#,
            r#"data-appearance="exhibit""#,
        ],
    );
}

#[test]
fn non_modal_dialog_omits_overlay_aria_hidden() {
    let html = render(|| {
        rsx! {
            Dialog { default_open: true, modal: false,
                DialogTrigger { "Open" }
                DialogContent {
                    DialogTitle { "Inspector" }
                }
            }
        }
    });
    assert_has(&html, &[r#"role="dialog""#]);
    assert_lacks(&html, &["aria-modal=", "data-aria-hidden="]);
}

#[test]
fn force_mount_keeps_overlay_and_content_mounted_when_closed() {
    let html = render(|| {
        rsx! {
            Dialog {
                DialogTrigger { "Open" }
                DialogPortal { force_mount: true,
                    DialogOverlay {}
                    DialogContent {
                        DialogTitle { "Retained" }
                        DialogDescription { "Stays mounted while closed." }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="dialog-overlay""#,
            r#"data-slot="dialog-content""#,
            r#"data-state="closed""#,
            r#"role="dialog""#,
            r#"aria-modal="true""#,
            "aria-labelledby=",
        ],
    );
}

#[test]
fn dialog_cut_replaces_appearance_morph_without_losing_panel_styles() {
    let html = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Dialog { default_open: true,
                    DialogContent { appearance: DialogAppearance::Confirmation, style: "margin:auto",
                        DialogTitle { "Continue?" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-surface-role="overlay""#,
            r#"data-surface-cut="true""#,
            r#"data-slot="surface-face""#,
            r#"data-morph="none""#,
            "--v-cut-se:20px",
            r#"data-appearance="confirmation""#,
            "pointer-events:auto",
            "margin:auto",
        ],
    );
    assert_eq!(html.matches("data-morph=").count(), 1);

    let local = render(|| {
        rsx! {
            ThemeScope { surface: Some(SurfaceStyle::cut_diagonal(32.0)),
                Dialog { default_open: true,
                    DialogContent { surface: SurfaceStyle::soft(), DialogTitle { "Continue?" } }
                }
            }
        }
    });
    assert_has(&local, &["--v-control-radius:8px"]);
    assert_lacks(&local, &["data-surface-cut", "surface-face"]);
}

#[test]
fn content_override_and_nested_portal_mounts_are_independent() {
    let html = render(|| {
        rsx! {
            Dialog {
                DialogPortal { force_mount: true,
                    DialogOverlay { id: "extra-scrim", force_mount: false }
                    DialogContent {
                        DialogTitle { "Retained" }
                        Popover { PopoverContent { "Nested" } }
                    }
                }
            }
        }
    });
    assert_has(&html, &["Retained", r#"data-state="closed""#]);
    assert_lacks(&html, &["extra-scrim", "Nested"]);
}

#[test]
fn closing_keeps_both_surfaces_until_their_exit_callbacks() {
    let mut dom = VirtualDom::new(|| {
        let open = use_signal(|| false);
        use_context_provider(|| open);
        rsx! {
            Dialog { open: open(),
                DialogOverlay {}
                DialogContent { DialogTitle { "Settings" } }
            }
        }
    });
    dom.rebuild_in_place();
    let mut open = dom.in_scope(ScopeId::APP, consume_context::<Signal<bool>>);
    let slots = [
        r#"data-slot="dialog-overlay""#,
        r#"data-slot="dialog-content""#,
    ];
    assert_lacks(&dioxus_ssr::render(&dom), &slots);
    for next in [true, false, true] {
        dom.in_runtime(|| open.set(next));
        for _ in 0..4 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let html = dioxus_ssr::render(&dom);
        assert_has(&html, &slots);
        let state = if next { "open" } else { "closed" };
        assert!(
            html.matches(&format!(r#"data-state="{state}""#)).count() >= 2,
            "{html}"
        );
    }
}

fn attr_values<'a>(html: &'a str, attr: &str) -> Vec<&'a str> {
    let needle = format!(r#"{attr}=""#);
    html.split(&needle)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn dialog_dual_instances_with_duplicate_copy_have_distinct_ids() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for _ in 0..2 {
                Dialog { default_open: true,
                    DialogTrigger { "Open" }
                    DialogContent {
                        DialogTitle { "Settings" }
                        DialogDescription { "Manage preferences." }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);

    let ids = attr_values(&html, "id");
    let unique: std::collections::HashSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate id in {html}");

    for attr in ["aria-controls", "aria-labelledby", "aria-describedby"] {
        let refs = attr_values(&html, attr);
        assert_eq!(refs.len(), 2, "expected 2 {attr} refs in {html}");
        assert_ne!(refs[0], refs[1], "duplicate {attr} in {html}");
        for target in refs {
            assert!(unique.contains(target), "dangling {attr}={target}: {html}");
        }
    }
}

#[test]
fn dialog_controlled_false_ignores_default_open_and_omits_dangling_describedby() {
    let closed = render(|| {
        rsx! {
            Dialog { open: false, default_open: true,
                DialogTrigger { "Open" }
                DialogContent {
                    DialogTitle { "Hidden" }
                }
            }
        }
    });
    assert_has(&closed, &[r#"aria-expanded="false""#]);
    assert_lacks(&closed, &["aria-controls=", r#"role="dialog""#, "Hidden"]);

    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { default_open: true,
                DialogContent {
                    DialogTitle { id: "custom-dialog-title", "Edit" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let opened = dioxus_ssr::render(&dom);
    assert_has(&opened, &[r#"aria-labelledby="custom-dialog-title""#]);
    assert_lacks(&opened, &["aria-describedby="]);
}
