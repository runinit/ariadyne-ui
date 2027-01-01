//! Server-rendered markup contract for `Combobox` and its subcomponents.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[test]
fn combobox_options_closed_renders_contract_attributes() {
    let html = render(|| {
        rsx! {
            Combobox {
                id: "combo-main",
                name: "collection",
                form: "settings",
                default_value: "notes",
                "aria-label": "Choose a collection",
                placeholder: "Search collections…",
                options: vec![
                    ComboboxOption::new("notes", "Personal notes"),
                    ComboboxOption::new("ideas", "Project ideas"),
                    ComboboxOption::new("archive", "Archive").disabled(true),
                ],
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="combo-main""#,
            r#"class="v-combo""#,
            r#"data-slot="combobox""#,
            r#"data-part="root""#,
            r#"data-combo="""#,
            r#"data-state="closed""#,
            r#"type="hidden""#,
            r#"name="collection""#,
            r#"form="settings""#,
            r#"value="notes""#,
            r#"cmdk-root="""#,
            r#"cmdk-label="""#,
            r#"data-slot="input""#,
            r#"class="v-input""#,
            r#"class="v-disk -sm""#,
            r#"data-slot="combobox-input""#,
            r#"data-part="trigger""#,
            r#"cmdk-input="""#,
            r#"role="combobox""#,
            r#"autocomplete="off""#,
            r#"autocorrect="off""#,
            r#"spellcheck="false""#,
            r#"aria-autocomplete="list""#,
            r#"aria-expanded="false""#,
            r#"aria-label="Choose a collection""#,
            r#"placeholder="Search collections…""#,
            r#"value="Personal notes""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"data-slot="combobox-content""#, "aria-controls="],
    );
}

#[test]
fn combobox_composed_open_renders_listbox_groups_indicators_and_presence_attrs() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            Combobox {
                open: true,
                value: Some("notes".to_string()),
                "aria-label": "Pick a collection",
                ComboboxInput { placeholder: "Filter…" }
                ComboboxList {
                    id: "custom-popup",
                    class: "custom-menu",
                    style: "min-width: 240px",
                    "data-probe": "ok",
                    ComboboxEmpty { "No matching collections." }
                    ComboboxGroup { heading: "Library",
                        ComboboxItem {
                            value: "notes",
                            label: "Personal notes",
                            show_indicator: true,
                            "Personal notes"
                        }
                        ComboboxItem {
                            value: "ideas",
                            label: "Project ideas",
                            adornment: ItemAdornmentValue::None,
                            "Project ideas"
                        }
                        ComboboxItem {
                            value: "archive",
                            label: "Archive",
                            disabled,
                            "Archive"
                        }
                    }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-state="open""#,
            r#"aria-expanded="true""#,
            r#"data-radix-popper-content-wrapper="""#,
            r#"popover="manual""#,
            r#"id="custom-popup""#,
            r#"class="v-menu custom-menu""#,
            r#"min-width: 240px"#,
            r#"data-probe="ok""#,
            r#"data-slot="combobox-content""#,
            r#"data-side="bottom""#,
            r#"data-align="center""#,
            r#"data-slot="combobox-list""#,
            r#"class="v-command-results""#,
            r#"role="listbox""#,
            r#"cmdk-list="""#,
            r#"cmdk-list-sizer="""#,
            r#"data-slot="combobox-group""#,
            r#"cmdk-group-heading="""#,
            "Library",
            r#"role="group""#,
            r#"aria-labelledby=""#,
            r#"data-slot="combobox-item""#,
            r#"role="option""#,
            r#"data-value="notes""#,
            r#"data-selected-option="true""#,
            r#"aria-disabled="false""#,
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
            r#"class="v-combo__label""#,
            r#"class="v-combo__selected""#,
            r#"data-slot="item-adornment""#,
            r#"data-icon="true""#,
        ],
    );
    // Presence attributes must be omitted when false rather than emitted as ="false".
    assert_lacks(
        &html,
        &[
            r#"data-disabled="false""#,
            r#"data-selected="false""#,
            r#"data-selected-option="false""#,
            r#"data-background="true""#,
        ],
    );
}

#[test]
fn combobox_empty_options_shows_empty_state_when_open() {
    let html = render(|| {
        rsx! {
            Combobox {
                default_open: true,
                empty_text: "Nothing found.",
                options: Vec::<ComboboxOption>::new(),
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="combobox-empty""#,
            r#"data-part="empty""#,
            r#"cmdk-empty="""#,
            r#"role="presentation""#,
            "Nothing found.",
        ],
    );
}

#[test]
fn combobox_input_forwards_aria_label_and_custom_leading_without_empty_labelledby() {
    let html = render(|| {
        rsx! {
            Combobox {
                ComboboxInput {
                    "aria-label": "Choose framework",
                    class: "extra-input",
                    leading: rsx! { span { "data-slot": "custom-lead", ">" } },
                }
                ComboboxContent {
                    ComboboxItem { value: "dioxus", "Dioxus" }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"aria-label="Choose framework""#,
            r#"class="extra-input""#,
            r#"data-slot="custom-lead""#,
        ],
    );
    assert_lacks(&html, &[r#"aria-labelledby=""#]);
}

fn combobox_input_tag(html: &str) -> &str {
    html.split('<')
        .find(|tag| tag.starts_with("input ") && tag.contains(r#"role="combobox""#))
        .unwrap_or_else(|| panic!("missing combobox input in {html}"))
}

#[test]
fn combobox_accessible_names_follow_input_then_root_and_label() {
    let default =
        render(|| rsx! { Combobox { label: "Departure", options: Vec::<ComboboxOption>::new() } });
    let input = combobox_input_tag(&default);
    assert!(
        input.contains(r#"aria-labelledby="cojeev-combobox-0-label""#),
        "{input}"
    );
    assert!(!input.contains("aria-label="), "{input}");

    let composed = render(|| {
        rsx! {
            Combobox { "aria-label": "Root name", ComboboxInput {} }
        }
    });
    assert!(combobox_input_tag(&composed).contains(r#"aria-label="Root name""#));

    let labelled = render(|| {
        rsx! {
            Combobox { label: "Hidden label", "aria-label": "Root name", "aria-labelledby": "root-name",
                ComboboxInput { "aria-label": "Input name" }
            }
        }
    });
    let input = combobox_input_tag(&labelled);
    assert!(input.contains(r#"aria-label="Input name""#), "{input}");
    assert!(!input.contains("aria-labelledby="), "{input}");

    let labelledby = render(|| {
        rsx! {
            Combobox { "aria-label": "Root name", "aria-labelledby": "root-name", ComboboxInput {} }
        }
    });
    let input = combobox_input_tag(&labelledby);
    assert!(input.contains(r#"aria-labelledby="root-name""#), "{input}");
    assert!(!input.contains("aria-label="), "{input}");

    let own_labelledby = render(|| {
        rsx! {
            Combobox { label: "Root label", "aria-label": "Root name",
                ComboboxInput { "aria-labelledby": "input-name" }
            }
        }
    });
    let input = combobox_input_tag(&own_labelledby);
    assert!(input.contains(r#"aria-labelledby="input-name""#), "{input}");
    assert!(!input.contains("aria-label="), "{input}");

    let fallback = render(|| rsx! { Combobox { options: Vec::<ComboboxOption>::new() } });
    assert!(combobox_input_tag(&fallback).contains(r#"aria-label="Choose an option""#));

    let external_label = render(|| {
        rsx! {
            label { r#for: "external-input", "External label" }
            Combobox { ComboboxInput { id: "external-input" } }
        }
    });
    let input = combobox_input_tag(&external_label);
    assert!(input.contains(r#"id="external-input""#), "{input}");
    assert!(!input.contains("aria-label="), "{input}");
    assert!(!input.contains("aria-labelledby="), "{input}");
}

#[test]
fn combobox_accessible_name_updates_when_root_props_change() {
    let mut dom = VirtualDom::new(|| {
        let label = use_signal(|| None::<String>);
        let root_name = use_signal(|| "Origin".to_string());
        use_context_provider(|| (label, root_name));
        rsx! {
            Combobox { label: label(), ComboboxInput {} }
            Combobox { "aria-label": root_name(), ComboboxInput {} }
        }
    });
    dom.rebuild_in_place();
    let before = dioxus_ssr::render(&dom);
    assert!(!combobox_input_tag(&before).contains("aria-label="));
    let (mut label, mut root_name) = dom.in_scope(
        ScopeId::APP,
        consume_context::<(Signal<Option<String>>, Signal<String>)>,
    );
    dom.in_runtime(|| {
        label.set(Some("Destination".to_string()));
        root_name.set("Current location".to_string());
    });
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let html = dioxus_ssr::render(&dom);
    let input = combobox_input_tag(&html);
    assert!(
        input.contains(r#"aria-labelledby="cojeev-combobox-0-label""#),
        "{html}"
    );
    assert!(!input.contains("aria-label="), "{html}");
    assert!(html.contains(">Destination</label>"), "{html}");
    let second = html
        .split('<')
        .filter(|tag| tag.starts_with("input ") && tag.contains(r#"role="combobox""#))
        .nth(1)
        .unwrap_or_else(|| panic!("missing second combobox input in {html}"));
    assert!(
        second.contains(r#"aria-label="Current location""#),
        "{html}"
    );
}

#[test]
fn combobox_links_aria_controls_without_empty_flash() {
    let html = render(|| {
        rsx! {
            Combobox {
                default_open: true,
                default_value: "notes",
                "aria-label": "Choose collection",
                options: vec![
                    ComboboxOption::new("notes", "Personal notes"),
                    ComboboxOption::new("ideas", "Project ideas"),
                ],
                empty_text: "No matching collections.",
            }
        }
    });

    // Regression against cmdk 1.1.1: aria-controls matches the live listbox id,
    // aria-label is not blanked by an empty aria-labelledby, and empty state is omitted on mount.
    let controls_marker = r#"aria-controls=""#;
    let controls_start = html
        .find(controls_marker)
        .map(|i| i + controls_marker.len())
        .unwrap_or_else(|| panic!("missing aria-controls in:\n{html}"));
    let controls_end = html[controls_start..]
        .find('"')
        .map(|i| controls_start + i)
        .unwrap_or_else(|| panic!("unterminated aria-controls in:\n{html}"));
    let listbox_id = &html[controls_start..controls_end];
    assert!(!listbox_id.is_empty(), "aria-controls must not be empty");
    assert!(
        html.contains(&format!(r#"id="{listbox_id}""#)) && html.contains(r#"role="listbox""#),
        "aria-controls target {listbox_id} missing listbox in:\n{html}"
    );
    assert_has(&html, &[r#"aria-label="Choose collection""#]);
    assert_lacks(
        &html,
        &[
            r#"aria-labelledby=""#,
            r#"cmdk-empty="""#,
            "No matching collections.",
        ],
    );
}

fn attr_values<'a>(html: &'a str, attr: &str) -> Vec<&'a str> {
    let needle = format!(r#"{attr}=""#);
    html.split(&needle)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect()
}

#[test]
fn combobox_force_mount_and_toggle_guard_aria_controls() {
    let mut dom = VirtualDom::new(|| {
        let open = use_signal(|| false);
        use_context_provider(|| open);
        rsx! {
            Combobox { open: open(), "aria-label": "Dynamic",
                ComboboxInput {}
                ComboboxContent {
                    ComboboxItem { value: "a", "Alpha" }
                }
            }
            Combobox { "aria-label": "Forced",
                ComboboxInput {}
                ComboboxContent { force_mount: true,
                    ComboboxItem { value: "b", "Beta" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);

    let closed = dioxus_ssr::render(&dom);
    let inputs: Vec<&str> = closed
        .split('<')
        .filter(|tag| tag.starts_with("input ") && tag.contains(r#"role="combobox""#))
        .collect();
    assert_eq!(inputs.len(), 2, "{closed}");
    assert!(
        !inputs[0].contains("aria-controls="),
        "closed unmounted combobox must omit aria-controls: {closed}"
    );
    let forced_controls = attr_values(inputs[1], "aria-controls");
    assert_eq!(forced_controls.len(), 1, "{closed}");
    assert!(
        closed.contains(&format!(r#"id="{}""#, forced_controls[0])),
        "force-mounted combobox aria-controls must resolve: {closed}"
    );

    let mut open = dom.in_scope(ScopeId::APP, consume_context::<Signal<bool>>);
    dom.in_runtime(|| open.set(true));
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    dom.render_immediate(&mut dioxus::core::NoOpMutations);
    let opened = dioxus_ssr::render(&dom);
    let controls = attr_values(&opened, "aria-controls");
    assert_eq!(controls.len(), 2, "{opened}");
    for id in controls {
        assert!(opened.contains(&format!(r#"id="{id}""#)), "{opened}");
    }
}

#[test]
fn combobox_dual_instances_with_duplicate_options_have_distinct_ids() {
    let html = render(|| {
        rsx! {
            for _ in 0..2 {
                Combobox { default_open: true, label: "Library",
                    ComboboxInput {}
                    ComboboxContent {
                        ComboboxGroup { heading: "Saved",
                            ComboboxItem { value: "notes", label: "Personal notes", "Personal notes" }
                        }
                    }
                }
            }
        }
    });

    let ids = attr_values(&html, "id");
    let unique: std::collections::HashSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "duplicate id in {html}");

    let controls = attr_values(&html, "aria-controls");
    assert_eq!(controls.len(), 2, "{html}");
    assert_ne!(controls[0], controls[1], "{html}");
    for id in controls {
        assert!(unique.contains(id), "dangling aria-controls={id}: {html}");
    }

    let labelledby = attr_values(&html, "aria-labelledby");
    assert_eq!(labelledby.len(), 4, "{html}");
    let unique_labels: std::collections::HashSet<&str> = labelledby.iter().copied().collect();
    assert_eq!(unique_labels.len(), 4, "duplicate aria-labelledby: {html}");
    for id in labelledby {
        assert!(unique.contains(id), "dangling aria-labelledby={id}: {html}");
    }
}
