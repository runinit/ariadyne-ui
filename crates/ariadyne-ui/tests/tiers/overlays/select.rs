//! Server-rendered markup contract for `Select` and its subcomponents.

use crate::common;

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[test]
fn duplicate_value_label_and_form_option_follow_the_same_mount() {
    let mut dom = VirtualDom::new(|| {
        let step = use_signal(|| 0);
        use_context_provider(|| step);
        let label = if step() == 0 { "Daily" } else { "Every day" };
        rsx! {
            Select { name: "schedule", default_value: "day",
                SelectTrigger { SelectValue {} }
                SelectContent { force_mount: true,
                    SelectItem { value: "day", text_value: label, "First item" }
                    if step() < 2 {
                        SelectItem { value: "day", text_value: "Latest", "Second item" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let mut step = dom.in_scope(ScopeId::APP, consume_context::<Signal<i32>>);
    for (index, label) in [(0, "Latest"), (1, "Latest"), (2, "Every day")] {
        dom.in_runtime(|| step.set(index));
        for _ in 0..4 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches("<option ").count(), 1, "{html}");
        assert!(html.contains(&format!(">{label}</option>")), "{html}");
        assert!(html.contains(&format!(">{label}</span>")), "{html}");
    }
}

#[test]
fn mounted_named_option_updates_its_value_without_text_change() {
    let mut dom = VirtualDom::new(|| {
        let value = use_signal(|| "day".to_string());
        use_context_provider(|| value);
        rsx! {
            Select { name: "schedule", default_value: "day",
                SelectTrigger { SelectValue {} }
                SelectContent { force_mount: true,
                    SelectItem { value: value(), text_value: "Daily", "Day option" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let mut value = dom.in_scope(ScopeId::APP, consume_context::<Signal<String>>);
    for expected in ["day", "daily"] {
        dom.in_runtime(|| value.set(expected.to_string()));
        for _ in 0..4 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(&format!("value=\"{expected}\"")), "{html}");
        assert!(html.contains(">Daily</option>"), "{html}");
        if expected == "daily" {
            assert!(!html.contains("<option value=\"day\""), "{html}");
        }
    }
}

#[test]
fn mounted_item_updates_the_selected_label_without_remounting() {
    let mut dom = VirtualDom::new(|| {
        let label = use_signal(|| "Daily".to_string());
        use_context_provider(|| label);
        rsx! {
            Select { default_value: "day",
                SelectTrigger { SelectValue {} }
                SelectContent { force_mount: true,
                    SelectItem { value: "day", text_value: label(), "Day option" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let mut label = dom.in_scope(ScopeId::APP, consume_context::<Signal<String>>);
    for expected in ["Daily", "Every day"] {
        dom.in_runtime(|| label.set(expected.to_string()));
        // Flush the item registration effect and then its dependent label.
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(&format!(">{expected}</span>")), "{html}");
    }
}

#[test]
fn closed_trigger_emits_combobox_role_and_placeholder_attrs() {
    let html = common::render(|| {
        rsx! {
            Select {
                required: true,
                SelectTrigger {
                    id: "rhythm",
                    appearance: FieldAppearance::Editorial,
                    radius: ControlRadius::Soft,
                    class: "caller-trigger",
                    SelectValue { placeholder: "Choose one" }
                }
                SelectContent {
                    SelectItem { value: "daily", "Daily" }
                }
            }
        }
    });

    assert!(html.contains(r#"data-slot="select""#), "{html}");
    assert!(html.contains(r#"data-part="root""#), "{html}");
    assert!(html.contains(r#"role="combobox""#), "{html}");
    assert!(html.contains(r#"aria-expanded="false""#), "{html}");
    assert!(html.contains(r#"aria-required="true""#), "{html}");
    assert!(html.contains(r#"aria-autocomplete="none""#), "{html}");
    assert!(html.contains(r#"data-state="closed""#), "{html}");
    assert!(html.contains(r#"data-placeholder="true""#), "{html}");
    assert!(!html.contains(r#"data-placeholder="false""#), "{html}");
    assert!(!html.contains(r#"data-disabled="#), "{html}");
    assert!(html.contains(r#"data-appearance="editorial""#), "{html}");
    assert!(html.contains(r#"data-motion="off""#), "{html}");
    assert!(html.contains("caller-trigger"), "{html}");
    assert!(html.contains("v-select"), "{html}");
    assert!(html.contains("Choose one"), "{html}");
    assert!(!html.contains(r#"role="listbox""#), "{html}");
}

#[test]
fn disabled_select_and_selected_value_omit_placeholder() {
    let html = common::render(|| {
        rsx! {
            Select {
                default_value: "daily",
                disabled: true,
                name: "rhythm",
                form: "settings-form",
                SelectTrigger {
                    SelectValue { "Daily" }
                }
                SelectContent {
                    SelectItem { value: "daily", "Daily" }
                }
            }
        }
    });

    assert!(html.contains(r#"data-disabled="true""#), "{html}");
    assert!(html.contains(r#"disabled"#), "{html}");
    assert!(!html.contains(r#"data-placeholder="#), "{html}");
    assert!(html.contains("Daily"), "{html}");
    assert!(html.contains(r#"<select"#), "{html}");
    assert!(html.contains(r#"aria-hidden="true""#), "{html}");
    assert!(html.contains(r#"name="rhythm""#), "{html}");
    assert!(html.contains(r#"value="daily""#), "{html}");
    assert!(html.contains(r#"form="settings-form""#), "{html}");
}

#[test]
fn open_content_renders_listbox_groups_items_and_adornments() {
    let html = common::render(|| {
        rsx! {
            Select {
                default_value: "weekly",
                default_open: true,
                dir: Direction::Rtl,
                SelectTrigger {
                    id: "open-trigger",
                    onpointerdown: |_: PointerEvent| {},
                    onkeydown: |_: KeyboardEvent| {},
                    onclick: |_: MouseEvent| {},
                    SelectValue { "Weekly" }
                }
                SelectContent {
                    class: "caller-content",
                    onkeydown: |_: KeyboardEvent| {},
                    onpointermove: |_: PointerEvent| {},
                    SelectGroup {
                        SelectLabel { "Schedule" }
                        SelectItem {
                            value: "weekly",
                            onpointermove: |_: PointerEvent| {},
                            onpointerup: |_: PointerEvent| {},
                            onclick: |_: MouseEvent| {},
                            show_indicator: true,
                            description: "Review the week together.",
                            "Weekly"
                        }
                        SelectItem {
                            value: "saved",
                            adornment: ItemAdornmentValue::Config(ItemAdornmentConfig {
                                show_background: Some(true),
                                icon: Some(icons::SAVE),
                                ..Default::default()
                            }),
                            "Saved"
                        }
                        SelectItem {
                            value: "plain",
                            adornment: ItemAdornmentValue::None,
                            "Plain"
                        }
                        SelectItem {
                            value: "blocked",
                            disabled: true,
                            "Blocked"
                        }
                    }
                    SelectSeparator {}
                    SelectScrollUpButton {}
                    SelectScrollDownButton {}
                }
            }
        }
    });

    assert!(html.contains(r#"aria-expanded="true""#), "{html}");
    assert!(html.contains(r#"aria-controls="cojeev-select-"#), "{html}");
    assert!(html.contains(r#"dir="rtl""#), "{html}");
    assert!(html.contains(r#"data-state="open""#), "{html}");
    assert!(html.contains(r#"role="listbox""#), "{html}");
    assert!(html.contains(r#"popover="manual""#), "{html}");
    assert!(html.contains("caller-content"), "{html}");
    assert!(!html.contains(r#"data-pointer-interaction="#), "{html}");
    assert!(!html.contains(r#"data-highlighted="false""#), "{html}");
    assert!(!html.contains(r#"data-disabled="false""#), "{html}");

    assert!(html.contains(r#"role="group""#), "{html}");
    assert!(html.contains(r#"data-slot="select-label""#), "{html}");
    assert!(html.contains(r#"data-slot="select-separator""#), "{html}");

    // Selected item with show_indicator renders checkmark indicator; aria-selected tracks highlight + selection (Radix).
    assert!(html.contains(r#"data-state="checked""#), "{html}");
    assert!(html.contains(r#"aria-selected="false""#), "{html}");
    assert!(html.contains(r#"v-select__indicator"#), "{html}");
    assert!(html.contains(r#"v-select__rich"#), "{html}");
    assert!(html.contains(r#"v-select__description"#), "{html}");
    assert!(
        html.contains(r#"aria-describedby="cojeev-select-item-desc-"#),
        "{html}"
    );

    // Disabled item emits data-disabled="true" and aria-disabled="true".
    assert!(html.contains(r#"aria-disabled="true""#), "{html}");
    assert!(html.contains(r#"data-disabled="true""#), "{html}");

    // Silhouette mode renders shape-morph without icon; default auto renders icon without shape-morph.
    assert!(html.contains(r#"data-slot="shape-morph""#), "{html}");

    // Scroll buttons stay hidden when the viewport cannot scroll.
    assert!(!html.contains(r#"data-slot="select-scroll-up""#), "{html}");
    assert!(
        !html.contains(r#"data-slot="select-scroll-down""#),
        "{html}"
    );
}

#[test]
fn selected_item_omits_indicator_by_default() {
    let html = common::render(|| {
        rsx! {
            Select {
                value: "weekly",
                default_open: true,
                SelectTrigger {
                    SelectValue { "Weekly" }
                }
                SelectContent {
                    SelectItem { value: "weekly", "Weekly" }
                }
            }
        }
    });

    assert!(html.contains(r#"data-state="checked""#), "{html}");
    assert!(!html.contains(r#"v-select__indicator"#), "{html}");
    assert!(!html.contains(r#"data-slot="shape-morph""#), "{html}");
    assert!(html.contains(r#"data-slot="item-adornment""#), "{html}");
}

fn attr_values<'a>(html: &'a str, attr: &str) -> Vec<&'a str> {
    let needle = format!(r#"{attr}=""#);
    html.split(&needle)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn select_dual_instances_with_duplicate_values_have_distinct_ids() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for _ in 0..2 {
                Select { default_open: true,
                    SelectTrigger { SelectValue { placeholder: "Choose" } }
                    SelectContent {
                        SelectGroup {
                            SelectLabel { "Schedule" }
                            SelectItem {
                                value: "daily",
                                description: "Every morning.",
                                "Daily"
                            }
                        }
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
        assert!(refs.len() >= 2, "missing {attr} refs in {html}");
        let distinct: std::collections::HashSet<&str> = refs.iter().copied().collect();
        assert_eq!(distinct.len(), refs.len(), "duplicate {attr} in {html}");
        for target in refs {
            assert!(unique.contains(target), "dangling {attr}={target}: {html}");
        }
    }
}

#[test]
fn select_group_omits_dangling_labelledby_and_tracks_custom_label_id() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Select { default_open: true,
                SelectTrigger { SelectValue { placeholder: "Pick" } }
                SelectContent {
                    SelectGroup {
                        SelectItem { value: "unlabelled", "Unlabelled" }
                    }
                    SelectGroup {
                        SelectLabel { id: "custom-grp-label", "Schedule" }
                        SelectItem { value: "labelled", "Labelled" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);

    let groups: Vec<&str> = html
        .split('<')
        .filter(|tag| tag.contains(r#"data-slot="select-group""#))
        .collect();
    assert_eq!(groups.len(), 2, "{html}");
    assert!(
        !groups[0].contains("aria-labelledby="),
        "group without SelectLabel must omit aria-labelledby: {html}"
    );
    assert!(
        groups[1].contains(r#"aria-labelledby="custom-grp-label""#),
        "group must follow custom SelectLabel id: {html}"
    );
}

#[test]
fn select_controlled_empty_does_not_fall_back_to_default_value() {
    let html = common::render(|| {
        rsx! {
            Select {
                name: "plan",
                value: ariadyne_ui::Controlled::Value(None::<String>),
                default_value: "pro",
                SelectTrigger {
                    SelectValue { placeholder: "Select plan" }
                }
                SelectContent {
                    SelectItem { value: "pro", "Pro" }
                }
            }
        }
    });
    common::assert_has(
        &html,
        &[
            r#"data-placeholder="true""#,
            "Select plan",
            r#"<option value="" selected=true disabled=true"#,
        ],
    );
    common::assert_lacks(&html, &[r#"value="pro""#]);
}
