//! Server-rendered markup of [`Marker`].

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_default_markup_without_live_region() {
    let html = render(|| {
        rsx! {
            Marker { "Updated a moment ago" }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-marker""#,
            r#"data-slot="marker""#,
            r#"data-part="root""#,
            "Updated a moment ago",
        ],
    );
    assert_lacks(&html, &["aria-live", r#"role="status""#, r#"role="alert""#]);
}

#[test]
fn applies_variant_modifier_classes() {
    let html = render(|| {
        rsx! {
            Marker { variant: MarkerVariant::Default, "Default" }
            Marker { variant: MarkerVariant::Ok, "All changes saved" }
            Marker { variant: MarkerVariant::Danger, "Connection needs attention" }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-marker""#,
            r#"class="v-marker -ok""#,
            r#"class="v-marker -danger""#,
        ],
    );
}

#[test]
fn merges_caller_attributes_and_overrides() {
    let html = render(|| {
        rsx! {
            Marker {
                variant: MarkerVariant::Ok,
                class: "extra-marker",
                id: "sync-marker",
                "data-slot": "custom-marker",
                style: "max-width:360px",
                role: "separator",
                aria_label: "Sync status",
                "Synced"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-marker -ok extra-marker""#,
            r#"id="sync-marker""#,
            r#"data-slot="custom-marker""#,
            r#"data-part="root""#,
            r#"style="max-width:360px""#,
            r#"role="separator""#,
            r#"aria-label="Sync status""#,
        ],
    );
}

#[test]
fn as_override_renders_requested_element_with_merged_attributes() {
    let html = render(|| {
        rsx! {
            Marker {
                variant: MarkerVariant::Danger,
                r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                "Disconnected"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<p class="v-marker -danger""#,
            r#"data-slot="marker""#,
            r#"data-part="root""#,
            "Disconnected",
        ],
    );
}
