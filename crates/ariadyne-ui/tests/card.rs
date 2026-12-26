//! Server-rendered markup of `Card` and its subcomponents.

mod common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_nine_exports_with_upstream_slots_and_parts() {
    let html = render(|| {
        rsx! {
            Card {
                appearance: CardAppearance::Editorial,
                CardWatermark { class: "-cross" }
                CardCover { "Cover" }
                CardHeader {
                    CardTitle { "Title" }
                    CardAction { "Open" }
                }
                CardContent {
                    CardDescription { "Description" }
                }
                CardFooter { span { "Meta" } }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="card""#,
            r#"data-part="root""#,
            r#"data-state="rest""#,
            r#"data-appearance="editorial""#,
            r#"class="v-card""#,
            r#"data-slot="card-watermark""#,
            r#"data-part="watermark""#,
            r#"aria-hidden="true""#,
            r#"class="v-wm v-shape -cross""#,
            r#"data-slot="card-cover""#,
            r#"class="v-card__cover""#,
            r#"data-slot="card-header""#,
            r#"data-part="header""#,
            r#"class="v-card__head""#,
            r#"data-slot="card-title""#,
            r#"data-part="title""#,
            r#"class="v-card__title""#,
            "<h3 ",
            r#"class="v-btn -outline v-card__action""#,
            r#"min-height:44px"#,
            r#"background:var(--v-canvas)"#,
            r#"color:var(--v-text)"#,
            r#"data-slot="card-content""#,
            r#"data-slot="card-description""#,
            r#"class="v-body-2""#,
            r#"data-slot="card-footer""#,
        ],
    );
    assert_lacks(&html, &["data-depth", "data-motion-quiet"]);
}

#[test]
fn variants_size_lift_and_caller_overrides() {
    let html = render(|| {
        rsx! {
            Card {
                variant: CardVariant::Pink,
                size: CardSize::Sm,
                lift: true,
                appearance: CardAppearance::Project,
                class: "custom-card",
                "data-slot": "custom-slot",
                id: "my-card",
                "Body"
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-card -pink -sm -lift custom-card""#,
            r#"data-slot="custom-slot""#,
            r#"data-part="root""#,
            r#"data-state="rest""#,
            r#"data-appearance="project""#,
            r#"data-depth="on""#,
            r#"id="my-card""#,
        ],
    );
    assert_lacks(&html, &["data-motion-quiet"]);
}

#[test]
fn lift_variant_activates_depth_without_duplicate_class() {
    let html = render(|| {
        rsx! {
            Card {
                variant: CardVariant::Lift,
                lift: true,
                appearance: CardAppearance::Collection,
                CardTitle { "Stack" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-card -lift""#,
            r#"data-appearance="collection""#,
            r#"data-depth="on""#,
        ],
    );
    assert_lacks(&html, &["-lift -lift"]);
}

#[test]
fn subcomponent_caller_overrides_win_and_merge_styles() {
    let html = render(|| {
        rsx! {
            Card {
                CardHeader { class: "head-extra", "Header" }
                CardTitle { class: "title-extra", "Heading" }
                CardContent { class: "content-extra", "Content" }
                CardDescription { class: "desc-extra", "Desc" }
                CardFooter { class: "foot-extra", "Footer" }
                CardCover { class: "cover-extra" }
                CardAction { class: "action-extra", style: "margin-left:auto", "Act" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-card__head head-extra""#,
            r#"class="v-card__title title-extra""#,
            r#"class="content-extra""#,
            r#"class="v-body-2 desc-extra""#,
            r#"class="foot-extra""#,
            r#"class="v-card__cover cover-extra""#,
            r#"class="v-btn -outline v-card__action action-extra""#,
            "min-height:44px;",
            "margin-left:auto",
        ],
    );
}
