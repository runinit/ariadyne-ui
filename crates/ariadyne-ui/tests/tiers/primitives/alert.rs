//! Server-rendered markup of `Alert` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn alert_renders_all_exports_and_default_attributes() {
    let html = render(|| {
        rsx! {
            Alert {
                AlertIcon {
                    span { "!" }
                }
                AlertBody {
                    AlertKicker { "Heads up" }
                    AlertTitle { "Ready" }
                    AlertDescription { "Local notes are synced." }
                    AlertActions {
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, "Review" }
                    }
                }
                AlertClose {
                    span { "x" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-alert""#,
            r#"data-slot="alert""#,
            r#"data-part="root""#,
            r#"data-tone="default""#,
            r#"role="alert""#,
            r#"class="v-alert__blob""#,
            r#"data-slot="alert-icon""#,
            r#"data-part="icon""#,
            r#"data-morph="fill""#,
            r#"data-shape="pebble""#,
            r#"data-tier="blob""#,
            r#"class="v-alert__body""#,
            r#"data-slot="alert-body""#,
            r#"data-part="body""#,
            r#"class="v-alert__kicker""#,
            r#"data-slot="alert-kicker""#,
            r#"data-part="kicker""#,
            r#"class="v-alert__title""#,
            r#"data-slot="alert-title""#,
            r#"data-part="title""#,
            r#"class="v-alert__text""#,
            r#"data-slot="alert-description""#,
            r#"data-part="description""#,
            r#"class="v-alert__actions""#,
            r#"data-slot="alert-footer""#,
            r#"data-part="footer""#,
            r#"class="v-btn -ghost v-alert__close""#,
            r#"data-slot="alert-close""#,
            r#"data-part="close""#,
            r#"data-morph="none""#,
            r#"data-flow="off""#,
            r#"data-stable-hit="""#,
            r#"aria-label="Dismiss alert""#,
            r#"type="button""#,
        ],
    );
    assert_lacks(&html, &["data-presentation=", "data-morph=\"none\" role"]);
}

#[test]
fn alert_renders_all_variants_and_presentations() {
    let html = render(|| {
        rsx! {
            Alert { variant: AlertVariant::Info, "Info" }
            Alert { variant: AlertVariant::Ok, presentation: AlertPresentation::Note, "Ok" }
            Alert { variant: AlertVariant::Warn, presentation: AlertPresentation::Banner, "Warn" }
            Alert { variant: AlertVariant::Danger, presentation: AlertPresentation::Dispatch, "Danger" }
            Alert { variant: AlertVariant::Pink, "Pink" }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-alert -info""#,
            r#"data-tone="info""#,
            r#"class="v-alert -ok""#,
            r#"data-tone="ok""#,
            r#"data-presentation="note""#,
            r#"class="v-alert -warn""#,
            r#"data-tone="warn""#,
            r#"data-presentation="banner""#,
            r#"class="v-alert -danger""#,
            r#"data-tone="danger""#,
            r#"data-presentation="dispatch""#,
            r#"data-morph="none""#,
            r#"class="v-alert -pink""#,
            r#"data-tone="pink""#,
        ],
    );
}

#[test]
fn alert_allows_role_class_and_close_overrides() {
    let html = render(|| {
        rsx! {
            Alert {
                id: "notice",
                class: "custom",
                role: "status",
                variant: AlertVariant::Ok,
                AlertClose {
                    class: "extra",
                    aria_label: "Close notice",
                    disabled: true,
                    span { "x" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="notice""#,
            r#"class="v-alert -ok custom""#,
            r#"role="status""#,
            r#"class="v-btn -ghost v-alert__close extra""#,
            r#"aria-label="Close notice""#,
            r#"aria-disabled="true""#,
            r#"data-state="disabled""#,
            "disabled",
        ],
    );
    assert_lacks(&html, &[r#"role="alert""#, r#"aria-label="Dismiss alert""#]);
}

#[test]
fn alert_close_supports_as_child() {
    let html = render(|| {
        rsx! {
            AlertClose {
                r#as: move |slot: Slot| rsx! { a { href: "#dismiss", ..slot.attributes, {slot.children} } },
                span { "Dismiss" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<a"#,
            r##"href="#dismiss""##,
            r#"class="v-btn -ghost v-alert__close""#,
            r#"data-slot="alert-close""#,
            r#"data-part="close""#,
            r#"data-morph="none""#,
            r#"data-flow="off""#,
            r#"data-stable-hit="""#,
            r#"aria-label="Dismiss alert""#,
        ],
    );
    assert_lacks(&html, &[r#"<button"#, r#"type="button""#]);
}
