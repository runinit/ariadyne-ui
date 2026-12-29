//! Server-rendered markup of `Item`, `ItemGroup`, `ItemContent`, `ItemTitle`,
//! `ItemDescription`, and `ItemTrailing`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn renders_all_six_exports_with_upstream_tags_slots_and_parts() {
    let html = render(|| {
        rsx! {
            ItemGroup {
                Item {
                    ItemContent {
                        ItemTitle { "Morning plan" }
                        ItemDescription { "Personal notes" }
                    }
                    ItemTrailing { "09:15" }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<div class="v-list""#,
            r#"data-slot="item""#,
            r#"data-part="root""#,
            r#"<button class="v-item""#,
            r#"type="button""#,
            r#"data-slot="item-item""#,
            r#"data-part="item""#,
            r#"<div class="v-item__body""#,
            r#"data-slot="item-content""#,
            r#"data-part="content""#,
            r#"<div class="v-item__title""#,
            r#"data-slot="item-title""#,
            r#"data-part="title""#,
            r#"<div class="v-item__sub""#,
            r#"data-slot="item-description""#,
            r#"data-part="description""#,
            r#"<span class="v-time""#,
            r#"data-slot="item-trailing""#,
            r#"data-part="trailing""#,
            "Morning plan",
            "Personal notes",
            "09:15",
        ],
    );
    assert_lacks(&html, &["data-appearance=", "data-morph=", "data-r="]);
}

#[test]
fn variants_and_appearances_emit_expected_classes_and_attributes() {
    let html = render(|| {
        rsx! {
            ItemGroup { variant: ItemGroupVariant::Grouped, id: "grp",
                Item { variant: ItemVariant::Selected, id: "sel", "Selected" }
                Item { variant: ItemVariant::Flat, id: "flat", "Flat" }
                Item { appearance: ItemAppearance::Ledger, radius: ControlRadius::Soft, id: "ledger", "Ledger" }
                Item { appearance: ItemAppearance::Cover, radius: ControlRadius::Round, id: "cover", "Cover" }
                Item { appearance: ItemAppearance::Detail, radius: ControlRadius::Square, id: "detail", "Detail" }
                ItemTrailing { variant: ItemTrailingVariant::Blue, "B" }
                ItemTrailing { variant: ItemTrailingVariant::Pink, "P" }
                ItemTrailing { variant: ItemTrailingVariant::Olive, "O" }
                ItemTrailing { variant: ItemTrailingVariant::Yellow, "Y" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-list -grouped""#,
            r#"class="v-item -selected""#,
            r#"class="v-item -flat""#,
            r#"data-appearance="ledger""#,
            r#"data-appearance="cover""#,
            r#"data-appearance="detail""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
            "--v-control-radius:8px",
            "--v-control-radius:20px",
            "--v-control-radius:0px",
            r#"class="v-time -blue""#,
            r#"class="v-time -pink""#,
            r#"class="v-time -olive""#,
            r#"class="v-time -yellow""#,
        ],
    );
}

#[test]
fn as_override_omits_default_button_type_and_renders_phrasing_children() {
    let html = render(|| {
        rsx! {
            ItemGroup {
                r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                Item {
                    r#as: move |slot: Slot| rsx! { article { ..slot.attributes, {slot.children} } },
                    appearance: ItemAppearance::Detail,
                    ItemContent {
                        r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        ItemTitle {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Detail title"
                        }
                        ItemDescription {
                            r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                            "Detail desc"
                        }
                    }
                    ItemTrailing {
                        r#as: move |slot: Slot| rsx! { time { ..slot.attributes, {slot.children} } },
                        "12:00"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<section class="v-list""#,
            r#"<article class="v-item""#,
            r#"data-appearance="detail""#,
            r#"<span class="v-item__body""#,
            r#"<span class="v-item__title""#,
            r#"<span class="v-item__sub""#,
            r#"<time class="v-time""#,
        ],
    );
    assert_lacks(&html, &[r#"type="button""#]);
}

#[test]
fn merges_caller_attributes_styles_and_overrides() {
    let html = render(|| {
        rsx! {
            ItemGroup {
                class: "extra-group",
                id: "my-group",
                "data-flow": "off",
                "data-morph": "none",
                Item {
                    variant: ItemVariant::Selected,
                    radius: ControlRadius::Soft,
                    r#type: "submit",
                    disabled: true,
                    class: "extra-item",
                    id: "my-item",
                    aria_label: "Open note",
                    aria_pressed: "true",
                    style: "max-width:420px",
                    "data-slot": "custom-item",
                    ItemTrailing {
                        variant: ItemTrailingVariant::Blue,
                        class: "extra-pill",
                        style: "letter-spacing:0.02em",
                        "Now"
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-list extra-group""#,
            r#"id="my-group""#,
            r#"data-flow="off""#,
            r#"data-morph="none""#,
            r#"class="v-item -selected extra-item""#,
            r#"id="my-item""#,
            r#"type="submit""#,
            "disabled=true",
            r#"aria-label="Open note""#,
            r#"aria-pressed="true""#,
            r#"data-slot="custom-item""#,
            r#"data-part="item""#,
            "--v-control-radius:8px;max-width:420px",
            r#"class="v-time -blue extra-pill""#,
            r#"style="letter-spacing:0.02em""#,
        ],
    );
}
