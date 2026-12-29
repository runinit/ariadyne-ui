//! Server-rendered markup of `ToggleGroup` and `ToggleGroupItem`.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn single_mode_emits_radiogroup_and_radio_items_with_flow_off_without_v_seg() {
    let html = render(|| {
        rsx! {
            ToggleGroup {
                default_value: "balanced",
                aria_label: "Tone",
                ToggleGroupItem { value: "balanced", "Balanced" }
                ToggleGroupItem { value: "warm", "Warm" }
                ToggleGroupItem { value: "cool", disabled: true, "Cool" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="radiogroup""#,
            r#"dir="ltr""#,
            r#"aria-label="Tone""#,
            r#"data-slot="toggle-group""#,
            r#"data-part="root""#,
            r#"data-togglegroup="single""#,
            r#"data-flow="off""#,
            r#"style="outline:none;""#,
            r#"role="radio""#,
            r#"aria-checked="true""#,
            r#"aria-checked="false""#,
            r#"data-state="on""#,
            r#"data-state="off""#,
            r#"data-disabled="true""#,
            r#"data-radix-collection-item="""#,
            r#"data-slot="toggle-group-item""#,
            r#"data-part="item""#,
            r#"class="v-toggle""#,
            r#"type="button""#,
            " disabled",
        ],
    );
    assert_lacks(&html, &["aria-pressed", r#"data-disabled="false""#]);
}

#[test]
fn controlled_empty_selections_override_single_and_multiple_defaults() {
    let html = render(|| {
        rsx! {
            ToggleGroup { value: None::<String>, default_value: "a",
                ToggleGroupItem { value: "a", "A" }
            }
            ToggleGroup {
                mode: ToggleGroupMode::Multiple,
                values: Vec::<String>::new(),
                default_values: vec!["b".to_string()],
                ToggleGroupItem { value: "b", "B" }
            }
        }
    });
    assert_has(
        &html,
        &[r#"aria-checked="false""#, r#"aria-pressed="false""#],
    );
    assert_lacks(&html, &[r#"data-state="on""#]);
}

#[test]
fn single_mode_with_v_seg_omits_data_flow_and_only_matches_standalone_token() {
    let seg_html = render(|| {
        rsx! {
            ToggleGroup {
                class: "v-seg custom",
                default_value: "a",
                ToggleGroupItem { value: "a", "A" }
                ToggleGroupItem { value: "b", "B" }
            }
        }
    });
    assert_has(&seg_html, &[r#"class="v-seg custom""#]);
    assert_lacks(&seg_html, &[r#"data-flow="off""#]);

    let non_seg_html = render(|| {
        rsx! {
            ToggleGroup {
                class: "v-segmented",
                default_value: "a",
                ToggleGroupItem { value: "a", "A" }
            }
        }
    });
    assert_has(&non_seg_html, &[r#"data-flow="off""#]);
}

#[test]
fn multiple_mode_emits_toolbar_aria_pressed_and_forces_flow_off_even_with_v_seg() {
    let html = render(|| {
        rsx! {
            ToggleGroup {
                mode: ToggleGroupMode::Multiple,
                class: "v-seg",
                default_values: vec!["bold".to_string()],
                orientation: ToggleGroupOrientation::Horizontal,
                dir: Direction::Rtl,
                aria_label: "Text formatting",
                ToggleGroupItem { value: "bold", "B" }
                ToggleGroupItem { value: "italic", "I" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"role="toolbar""#,
            r#"dir="rtl""#,
            r#"data-orientation="horizontal""#,
            r#"data-togglegroup="multi""#,
            r#"data-flow="off""#,
            r#"aria-pressed="true""#,
            r#"aria-pressed="false""#,
            r#"data-state="on""#,
            r#"data-state="off""#,
        ],
    );
    assert_lacks(&html, &[r#"role="radio""#, "aria-checked"]);
}

#[test]
fn variants_inherit_from_group_and_items_can_override_or_disable_group() {
    let html = render(|| {
        rsx! {
            ToggleGroup {
                variant: ToggleVariant::Pink,
                disabled: true,
                ToggleGroupItem { value: "one", "One" }
                ToggleGroupItem { value: "two", variant: ToggleVariant::Circle, "T" }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-toggle -pink""#,
            r#"class="v-toggle -circle""#,
            r#"data-disabled="true""#,
            " disabled",
        ],
    );
}

#[test]
fn item_as_slot_omits_default_toggle_class_and_type_button() {
    let html = render(|| {
        rsx! {
            ToggleGroup {
                default_value: "home",
                ToggleGroupItem {
                    value: "home",
                    r#as: move |slot: Slot| rsx! {
                        a { href: "#home", class: "custom-link", ..slot.attributes, {slot.children} }
                    },
                    "Home"
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r##"<a href="#home""##,
            r#"class="custom-link""#,
            r#"role="radio""#,
            r#"aria-checked="true""#,
            r#"data-slot="toggle-group-item""#,
            r#"data-part="item""#,
            r#"data-state="on""#,
            "Home</a>",
        ],
    );
    assert_lacks(&html, &["v-toggle", r#"type="button""#]);
}

#[test]
fn roving_focus_false_omits_tabindex_and_collection_marker_and_overrides_win() {
    let html = render(|| {
        rsx! {
            ToggleGroup {
                roving_focus: false,
                orientation: ToggleGroupOrientation::Vertical,
                style: "gap:12px",
                "data-slot": "custom-group",
                ToggleGroupItem { value: "x", "X" }
            }
        }
    });
    assert_has(&html, &[r#"data-slot="custom-group""#, "gap:12px"]);
    assert_lacks(
        &html,
        &[
            "tabindex",
            "data-radix-collection-item",
            "data-orientation",
            "outline:none",
        ],
    );
}
