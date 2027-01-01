//! Server-rendered markup contract for layout primitives (`Stack`, `Inline`, `Grid`, `Container`).

use crate::common::{assert_has, assert_lacks, render};

use ariadyne_ui::{
    Slot,
    ui::{
        Container, ContainerSize, Grid, GridStackBelow, Inline, LayoutAlign, LayoutJustify, Space,
        Stack,
    },
};
use dioxus::prelude::*;

#[test]
fn stack_renders_defaults_and_optional_layout_axes() {
    let default_html = render(|| {
        rsx! {
            Stack { span { "Item" } }
        }
    });
    assert_has(
        &default_html,
        &[
            r#"<div "#,
            r#"class="v-stack""#,
            r#"data-slot="stack""#,
            r#"data-layout-gap="base""#,
            "<span>Item</span>",
        ],
    );
    assert_lacks(
        &default_html,
        &[
            "data-layout-align",
            "data-layout-justify",
            "data-layout-pad",
        ],
    );

    let configured_html = render(|| {
        rsx! {
            Stack {
                gap: Space::CardGap,
                align: LayoutAlign::Stretch,
                justify: LayoutJustify::Between,
                padding: Space::CardPad,
                span { "Dense" }
            }
        }
    });
    assert_has(
        &configured_html,
        &[
            r#"class="v-stack""#,
            r#"data-slot="stack""#,
            r#"data-layout-gap="card-gap""#,
            r#"data-layout-align="stretch""#,
            r#"data-layout-justify="between""#,
            r#"data-layout-pad="card-pad""#,
        ],
    );
}

#[test]
fn inline_renders_wrap_toggle_and_layout_axes() {
    let default_html = render(|| {
        rsx! {
            Inline { span { "A" } span { "B" } }
        }
    });
    assert_has(
        &default_html,
        &[
            r#"class="v-inline""#,
            r#"data-slot="inline""#,
            r#"data-layout-gap="sm""#,
            r#"data-wrap="true""#,
        ],
    );
    assert_lacks(
        &default_html,
        &[
            "data-layout-align",
            "data-layout-justify",
            "data-layout-pad",
        ],
    );

    let nowrap_html = render(|| {
        rsx! {
            Inline {
                gap: Space::Xs,
                align: LayoutAlign::Baseline,
                justify: LayoutJustify::Evenly,
                wrap: false,
                padding: Space::None,
                span { "Tight" }
            }
        }
    });
    assert_has(
        &nowrap_html,
        &[
            r#"data-layout-gap="xs""#,
            r#"data-wrap="false""#,
            r#"data-layout-align="baseline""#,
            r#"data-layout-justify="evenly""#,
            r#"data-layout-pad="none""#,
        ],
    );
}

#[test]
fn grid_supports_auto_fit_min_width_and_clamped_fixed_columns() {
    let auto_html = render(|| {
        rsx! {
            Grid { span { "Tile" } }
        }
    });
    assert_has(
        &auto_html,
        &[
            r#"class="v-grid""#,
            r#"data-slot="grid""#,
            r#"data-grid-mode="auto-fit""#,
            r#"data-layout-gap="base""#,
        ],
    );
    assert_lacks(
        &auto_html,
        &["--v-grid-cols", "--v-grid-min", "data-stack-below"],
    );

    let min_width_html = render(|| {
        rsx! {
            Grid {
                min_item_width: " 20rem ",
                stack_below: GridStackBelow::Md,
                gap: Space::CardGap,
                align: LayoutAlign::Start,
                padding: Space::CardPad,
                span { "Card" }
            }
        }
    });
    assert_has(
        &min_width_html,
        &[
            r#"data-grid-mode="auto-fit""#,
            "--v-grid-min:20rem",
            r#"data-layout-gap="card-gap""#,
            r#"data-layout-align="start""#,
            r#"data-layout-pad="card-pad""#,
        ],
    );
    assert_lacks(&min_width_html, &["--v-grid-cols", "data-stack-below"]);

    let blank_min_html = render(|| {
        rsx! {
            Grid { min_item_width: "   ", span { "Blank" } }
        }
    });
    assert_lacks(&blank_min_html, &["--v-grid-min"]);

    let fixed_html = render(|| {
        rsx! {
            Grid { id: "g-zero", columns: 0u8, stack_below: GridStackBelow::Sm }
            Grid { id: "g-three", columns: 3u8, stack_below: GridStackBelow::Md }
            Grid { id: "g-wide", columns: 15u8, stack_below: GridStackBelow::Xl }
            Grid { id: "g-lg", columns: 4u8, stack_below: GridStackBelow::Lg }
        }
    });
    assert_has(
        &fixed_html,
        &[
            r#"data-grid-mode="fixed""#,
            r#"data-stack-below="sm""#,
            "--v-grid-cols:1",
            r#"data-stack-below="md""#,
            "--v-grid-cols:3",
            r#"data-stack-below="lg""#,
            "--v-grid-cols:4",
            r#"data-stack-below="xl""#,
            "--v-grid-cols:12",
        ],
    );
}

#[test]
fn container_renders_all_sizes_and_padded_flag() {
    let default_html = render(|| {
        rsx! {
            Container { span { "Body" } }
        }
    });
    assert_has(
        &default_html,
        &[
            r#"class="v-container""#,
            r#"data-slot="container""#,
            r#"data-size="standard""#,
            r#"data-padded="true""#,
        ],
    );

    let sizes_html = render(|| {
        rsx! {
            Container { id: "c-reading", size: ContainerSize::Reading, padded: false }
            Container { id: "c-narrow", size: ContainerSize::Narrow }
            Container { id: "c-standard", size: ContainerSize::Standard }
            Container { id: "c-wide", size: ContainerSize::Wide, padded: false }
        }
    });
    assert_has(
        &sizes_html,
        &[
            r#"data-size="reading""#,
            r#"data-size="narrow""#,
            r#"data-size="standard""#,
            r#"data-size="wide""#,
            r#"data-padded="false""#,
        ],
    );
    assert_eq!(sizes_html.matches(r#"data-padded="false""#).count(), 2);
}

#[test]
fn as_override_emits_semantic_landmarks_and_merges_caller_attributes() {
    let html = render(|| {
        rsx! {
            Container {
                class: "page-shell",
                id: "main-shell",
                "aria-label": "Settings",
                r#as: move |slot: Slot| rsx! { main { ..slot.attributes, {slot.children} } },
                Stack {
                    class: "settings-form",
                    id: "form-stack",
                    r#as: move |slot: Slot| rsx! { form { ..slot.attributes, {slot.children} } },
                    Grid {
                        columns: 2u8,
                        class: "fields-grid",
                        style: "margin-top:8px",
                        r#as: move |slot: Slot| rsx! { section { ..slot.attributes, {slot.children} } },
                        Inline {
                            class: "action-row",
                            "data-testid": "actions",
                            r#as: move |slot: Slot| rsx! { fieldset { ..slot.attributes, {slot.children} } },
                            span { "Controls" }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<main "#,
            r#"class="v-container page-shell""#,
            r#"data-slot="container""#,
            r#"id="main-shell""#,
            r#"aria-label="Settings""#,
            r#"<form "#,
            r#"class="v-stack settings-form""#,
            r#"data-slot="stack""#,
            r#"id="form-stack""#,
            r#"<section "#,
            r#"class="v-grid fields-grid""#,
            r#"data-slot="grid""#,
            r#"data-grid-mode="fixed""#,
            "--v-grid-cols:2;margin-top:8px",
            r#"<fieldset "#,
            r#"class="v-inline action-row""#,
            r#"data-slot="inline""#,
            r#"data-testid="actions""#,
            "<span>Controls</span>",
        ],
    );
}
