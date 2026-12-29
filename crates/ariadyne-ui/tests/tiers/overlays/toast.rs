//! Server-rendered markup contract for `Toast` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn empty_provider_renders_region_and_empty_viewport_with_pointer_events_none() {
    let html = render(|| {
        rsx! {
            ToastProvider {
                ToastViewport { class: "custom-vp" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="region""#,
            r#"aria-label="Notifications (F8)""#,
            r#"tabindex="-1""#,
            "pointer-events: none;",
            r#"data-slot="toast-viewport""#,
            r#"data-part="viewport""#,
            "v-toaster",
            "custom-vp",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="toast""#, r#"tabindex="0""#]);
}

#[test]
fn sibling_toast_renders_inside_viewport_with_radix_attributes() {
    let html = render(|| {
        rsx! {
            ToastProvider {
                swipe_direction: ToastSwipeDirection::Left,
                Toast {
                    default_open: true,
                    variant: ToastVariant::Cream,
                    appearance: ToastAppearance::Actionable,
                    lifetime: ToastLifetime::Persistent,
                    class: "custom-toast",
                    id: "t1",
                    ToastIndicator {}
                    ToastTitle { "Note saved" }
                    ToastDescription { "Ready when you return." }
                    ToastAction { alt_text: "Undo saving this note", "Undo" }
                    ToastClose { "aria-label": "Dismiss notification" }
                }
                ToastViewport { class: "v-toast-demo__viewport" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="toast""#,
            r#"data-part="root""#,
            r#"data-state="open""#,
            r#"data-swipe-direction="left""#,
            r#"data-appearance="actionable""#,
            r#"data-radix-collection-item="""#,
            r#"tabindex="0""#,
            "v-toast",
            "-cream",
            "custom-toast",
            r#"id="t1""#,
            "user-select:none;",
            "touch-action:none;",
            r#"data-slot="toast-indicator""#,
            r#"aria-hidden="true""#,
            r#"data-slot="toast-title""#,
            r#"data-part="title""#,
            r#"data-slot="toast-description""#,
            r#"data-part="description""#,
            r#"data-slot="toast-action""#,
            r#"data-part="action""#,
            r#"data-radix-toast-announce-exclude="""#,
            r#"data-radix-toast-announce-alt="Undo saving this note""#,
            r#"data-slot="toast-close""#,
            r#"data-part="close""#,
            r#"aria-label="Dismiss notification""#,
        ],
    );
    // Ensure the toast <li> sits inside the <ol data-slot="toast-viewport">.
    let ol_start = html.find(r#"<ol"#).expect("viewport ol present");
    let li_start = html.find(r#"<li"#).expect("toast li present");
    let ol_end = html.find(r#"</ol>"#).expect("viewport ol closed");
    assert!(ol_start < li_start && li_start < ol_end);
    // Empty wrapper pointer-events: none should be absent while toast is open.
    assert_lacks(&html, &["pointer-events: none;"]);
}

#[test]
fn variants_appearances_and_custom_hotkey_label() {
    let html = render(|| {
        rsx! {
            ToastProvider {
                ToastViewport {
                    hotkey: vec!["altKey", "KeyT"],
                    label: "Alerts ({hotkey})".to_owned(),
                    Toast {
                        default_open: true,
                        variant: ToastVariant::Danger,
                        appearance: ToastAppearance::Receipt,
                        ToastTitle { "Upload failed" }
                        ToastClose {}
                    }
                    Toast {
                        default_open: true,
                        appearance: ToastAppearance::Compact,
                        ToastTitle { "Saved" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Alerts (alt+T)""#,
            "-danger",
            r#"data-appearance="receipt""#,
            r#"data-appearance="compact""#,
            r#"aria-label="Dismiss""#,
            "min-width:44px;",
            "min-height:44px;",
        ],
    );
}

#[test]
fn closed_toast_omits_markup_unless_force_mounted() {
    let closed_html = render(|| {
        rsx! {
            ToastProvider {
                Toast { default_open: false,
                    ToastTitle { "Hidden" }
                }
                ToastViewport {}
            }
        }
    });
    assert_lacks(&closed_html, &["Hidden", r#"data-slot="toast""#]);
    assert_has(&closed_html, &["pointer-events: none;"]);

    let order_html = render(|| {
        rsx! {
            ToastProvider {
                Toast { id: "first", default_open: true, ToastTitle { "First" } }
                Toast { id: "second", default_open: true, ToastTitle { "Second" } }
                ToastViewport {}
            }
        }
    });
    let first = order_html.find(r#"id="first""#).expect("first toast");
    let second = order_html.find(r#"id="second""#).expect("second toast");
    assert!(first < second, "sibling toasts preserve source order");

    let forced_html = render(|| {
        rsx! {
            ToastProvider {
                Toast { default_open: false, force_mount: true,
                    ToastTitle { "Kept" }
                }
                ToastViewport {}
            }
        }
    });
    assert_has(&forced_html, &["Kept", r#"data-state="closed""#]);
}

#[test]
fn action_omits_when_alt_text_blank_and_supports_as_child() {
    let html = render(|| {
        rsx! {
            ToastProvider {
                Toast { default_open: true,
                    ToastAction { alt_text: "   ", "Ignored" }
                    ToastAction {
                        alt_text: "Retry upload",
                        r#as: |slot: Slot| rsx! { a { href: "#retry", ..slot.attributes, {slot.children} } },
                        "Retry"
                    }
                    ToastClose {
                        r#as: |slot: Slot| rsx! { span { role: "button", ..slot.attributes, {slot.children} } },
                        "Close"
                    }
                }
                ToastViewport {}
            }
        }
    });
    assert_lacks(&html, &["Ignored"]);
    assert_has(
        &html,
        &[
            r##"<a href="#retry""##,
            r#"data-radix-toast-announce-alt="Retry upload""#,
            r#"<span role="button""#,
            r#"data-slot="toast-close""#,
        ],
    );
}

#[test]
fn caller_aria_and_class_override_defaults() {
    let html = render(|| {
        rsx! {
            ToastProvider {
                Toast {
                    default_open: true,
                    class: "extra",
                    style: "max-width: 320px;",
                    "data-custom": "yes",
                    ToastTitle { class: "t-extra", "Title" }
                    ToastDescription { class: "d-extra", "Body" }
                    ToastClose {
                        "aria-label": "Custom dismiss",
                        class: "c-extra",
                    }
                }
                ToastViewport {}
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-toast extra",
            "user-select:none;",
            "touch-action:none;",
            "max-width: 320px;",
            r#"data-custom="yes""#,
            "t-extra",
            "d-extra",
            r#"aria-label="Custom dismiss""#,
            "c-extra",
        ],
    );
}
