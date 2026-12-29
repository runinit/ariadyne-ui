//! Server-rendered markup of `Empty`, `EmptyState`, and their subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_six_exports_with_upstream_tags_slots_and_parts() {
    let html = render(|| {
        rsx! {
            Empty {
                EmptyTitle { "Room for your first idea" }
                EmptyDescription { "Add a note to start collecting what matters." }
            }
            EmptyState {
                EmptyStateTitle { "No notes yet" }
                EmptyStateDescription { "Nothing has been saved in this folder." }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-empty""#,
            r#"data-slot="empty""#,
            r#"data-part="root""#,
            "<h3 ",
            r#"class="v-empty__title""#,
            r#"data-slot="empty-title""#,
            r#"data-part="title""#,
            "<p ",
            r#"class="v-empty__text""#,
            r#"data-slot="empty-description""#,
            r#"data-part="description""#,
            r#"class="v-state""#,
            r#"data-slot="empty-state""#,
            r#"data-part="state""#,
            r#"class="v-state__word""#,
            r#"data-slot="empty-state-title""#,
            r#"data-part="state-title""#,
            r#"class="v-state__why""#,
            r#"data-slot="empty-state-description""#,
            r#"data-part="state-description""#,
        ],
    );
}

#[test]
fn empty_state_variants_apply_modifier_classes() {
    let html = render(|| {
        rsx! {
            EmptyState { variant: EmptyStateVariant::Default, "d" }
            EmptyState { variant: EmptyStateVariant::Partial, "p" }
            EmptyState { variant: EmptyStateVariant::Error, "e" }
            EmptyState { variant: EmptyStateVariant::Filtered, "f" }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-state""#,
            r#"class="v-state -partial""#,
            r#"class="v-state -error""#,
            r#"class="v-state -filtered""#,
        ],
    );
}

#[test]
fn empty_keeps_v_card_and_merges_caller_overrides() {
    let html = render(|| {
        rsx! {
            Empty {
                class: "v-card extra-empty",
                id: "empty-card",
                "data-slot": "custom-empty",
                style: "max-width:420px",
                EmptyTitle { class: "title-extra", "Heading" }
                EmptyDescription { class: "desc-extra", "Copy" }
            }
            EmptyState {
                variant: EmptyStateVariant::Error,
                class: "state-extra",
                role: "alert",
                EmptyStateTitle { class: "word-extra", "Failed" }
                EmptyStateDescription { class: "why-extra", "Try again." }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-empty v-card extra-empty""#,
            r#"id="empty-card""#,
            r#"data-slot="custom-empty""#,
            r#"data-part="root""#,
            r#"style="max-width:420px""#,
            r#"class="v-empty__title title-extra""#,
            r#"class="v-empty__text desc-extra""#,
            r#"class="v-state -error state-extra""#,
            r#"role="alert""#,
            r#"class="v-state__word word-extra""#,
            r#"class="v-state__why why-extra""#,
        ],
    );
}

#[test]
fn as_override_renders_requested_elements_with_merged_attributes() {
    let html = render(|| {
        rsx! {
            Empty {
                r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                EmptyTitle {
                    r#as: move |slot: Slot| rsx! { h2 { ..slot.attributes, {slot.children} } },
                    "Empty heading"
                }
                EmptyDescription {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                    "Empty copy"
                }
            }
            EmptyState {
                variant: EmptyStateVariant::Filtered,
                r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                EmptyStateTitle {
                    r#as: move |slot: Slot| rsx! { h4 { ..slot.attributes, {slot.children} } },
                    "Filtered heading"
                }
                EmptyStateDescription {
                    r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                    "Filtered copy"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<section class="v-empty""#,
            r#"data-slot="empty""#,
            r#"data-part="root""#,
            r#"<h2 class="v-empty__title""#,
            r#"data-slot="empty-title""#,
            r#"data-part="title""#,
            r#"<span class="v-empty__text""#,
            r#"data-slot="empty-description""#,
            r#"data-part="description""#,
            r#"<section class="v-state -filtered""#,
            r#"data-slot="empty-state""#,
            r#"data-part="state""#,
            r#"<h4 class="v-state__word""#,
            r#"data-slot="empty-state-title""#,
            r#"data-part="state-title""#,
            r#"<span class="v-state__why""#,
            r#"data-slot="empty-state-description""#,
            r#"data-part="state-description""#,
        ],
    );
}
