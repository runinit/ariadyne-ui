//! Markup contract tests for `skeleton`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn skeleton_variants_effects_and_paused() {
    let html = render(|| {
        rsx! {
            Skeleton { id: "def" }
            Skeleton { variant: SkeletonVariant::Pill, effect: SkeletonEffect::Shimmer }
            Skeleton { variant: SkeletonVariant::Card, effect: SkeletonEffect::Pulse }
            Skeleton { variant: SkeletonVariant::Disk, effect: SkeletonEffect::Ink }
            Skeleton { variant: SkeletonVariant::Line, paused: true }
            Skeleton { variant: SkeletonVariant::SkelGroup, class: "custom-skel" }
            Skeleton {
                r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                class: "-paused",
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="skeleton-item""#,
            r#"data-part="item""#,
            r#"id="def""#,
            "v-skel -pill",
            "v-skel -card",
            "v-skel -disk",
            "v-skel -line",
            "v-skel -skel-group custom-skel",
            r#"data-effect="shimmer""#,
            r#"data-effect="pulse""#,
            r#"data-effect="ink""#,
            r#"data-morph="stroke""#,
            r#"data-paused="true""#,
            r#"data-motion="off""#,
            r#"class="v-skel__sheen""#,
            r#"aria-hidden="true""#,
            "<section ",
        ],
    );
    assert_lacks(&html, &[r#"data-paused="false""#, r#"data-animated="#]);
}

#[test]
fn skeleton_group_card_class_and_overrides() {
    let html = render(|| {
        rsx! {
            SkeletonGroup { id: "grp", class: "v-card extra", "data-test": "ok",
                Skeleton { variant: SkeletonVariant::Line }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="skeleton""#,
            r#"data-part="root""#,
            r#"id="grp""#,
            "v-skel-group v-card extra",
            r#"data-test="ok""#,
        ],
    );
}

#[test]
fn static_async_content_row_and_quiet() {
    let html = render(|| {
        rsx! {
            AsyncContent { id: "static-async", class: "extra",
                AsyncRow { id: "row",
                    Quiet { id: "quiet", "Waiting" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="skeleton-async""#,
            r#"data-part="async""#,
            r#"id="static-async""#,
            "v-async extra",
            r#"data-slot="skeleton-async-row""#,
            r#"data-part="async-row""#,
            "v-async__row",
            r#"data-slot="skeleton-quiet""#,
            r#"data-part="quiet""#,
            "v-quiet",
            "Waiting",
        ],
    );
    assert_lacks(
        &html,
        &[
            "v-async--controlled",
            "data-loading=",
            "aria-busy=",
            r#"data-slot="skeleton-async-content""#,
            r#"data-slot="skeleton-async-fallback""#,
        ],
    );
}

#[test]
fn controlled_async_content_loading_true() {
    let html = render(|| {
        rsx! {
            AsyncContent { id: "ctrl-loading", loading: Some(true),
                input { aria_label: "Draft", value: "Saved" }
            }
        }
    });

    assert_has(
        &html,
        &[
            "v-async v-async--controlled",
            r#"data-loading="true""#,
            r#"aria-busy="true""#,
            r#"data-slot="skeleton-async-content""#,
            r#"class="v-async__content""#,
            r#"aria-hidden="true""#,
            "inert",
            r#"data-slot="skeleton-async-fallback""#,
            r#"class="v-async__fallback""#,
            "width: 92%;",
            "width: 72%;",
            "width: 54%;",
        ],
    );
}

#[test]
fn controlled_async_content_loading_false_omits_inert_and_aria_hidden_on_content() {
    let html = render(|| {
        rsx! {
            AsyncContent {
                id: "ctrl-ready",
                loading: Some(false),
                fallback: rsx! { span { "Custom placeholder" } },
                p { "Loaded content" }
            }
        }
    });

    assert_has(
        &html,
        &[
            "v-async v-async--controlled",
            r#"data-loading="false""#,
            r#"aria-busy="false""#,
            r#"data-slot="skeleton-async-content""#,
            "Loaded content",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-slot="skeleton-async-fallback""#,
            "Custom placeholder",
            "inert",
            r#"aria-hidden="true""#,
        ],
    );
}

#[test]
fn controlled_async_content_custom_fallback_when_loading() {
    let html = render(|| {
        rsx! {
            AsyncContent {
                loading: Some(true),
                fallback: rsx! { span { id: "custom-fb", "Loading outline" } },
                p { "Body" }
            }
        }
    });

    assert_has(&html, &[r#"id="custom-fb""#, "Loading outline"]);
}
