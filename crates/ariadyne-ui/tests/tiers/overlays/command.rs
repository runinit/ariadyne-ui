//! Server-rendered markup contract for `Command` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn changing_mounted_item_ids_updates_active_descendants() {
    let mut dom = VirtualDom::new(|| {
        let renamed = use_signal(|| false);
        use_context_provider(|| renamed);
        let command_id = if renamed() {
            "command-new"
        } else {
            "command-old"
        };
        let combo_id = if renamed() { "combo-new" } else { "combo-old" };
        rsx! {
            Command { default_value: "Alpha",
                CommandInput {}
                CommandList { CommandItem { id: command_id, value: "Alpha", "Alpha" } }
            }
            Combobox { default_open: true,
                ComboboxInput {}
                ComboboxContent { ComboboxItem { id: combo_id, value: "alpha", label: "Alpha", "Alpha" } }
            }
        }
    });
    dom.rebuild_in_place();
    let mut renamed = dom.in_scope(ScopeId::APP, consume_context::<Signal<bool>>);
    for (changed, command_id, combo_id) in [
        (false, "command-old", "combo-old"),
        (true, "command-new", "combo-new"),
    ] {
        dom.in_runtime(|| renamed.set(changed));
        for _ in 0..4 {
            dom.render_immediate(&mut dioxus::core::NoOpMutations);
        }
        let html = dioxus_ssr::render(&dom);
        for id in [command_id, combo_id] {
            assert!(
                html.contains(&format!("aria-activedescendant=\"{id}\"")),
                "{html}"
            );
        }
    }
}

#[test]
fn command_renders_combobox_listbox_group_and_item_aria() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            Command {
                label: "Actions".to_string(),
                default_value: "new-note",
                CommandInput { placeholder: "Find an action…" }
                CommandList {
                    CommandEmpty { "No matching action." }
                    CommandGroup { heading: "Notebook".to_string(),
                        CommandItem {
                            value: "new-note".to_string(),
                            "New note"
                            CommandShortcut { "⌘ N" }
                        }
                        CommandItem {
                            value: "archive".to_string(),
                            disabled,
                            text_only: true,
                            adornment: ItemAdornmentValue::None,
                            "Archive"
                        }
                    }
                    CommandSeparator {}
                    CommandGroup {
                        CommandItem {
                            value: "delete".to_string(),
                            variant: CommandItemVariant::Danger,
                            "Delete"
                        }
                    }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="command""#,
            r#"data-part="root""#,
            r#"data-command="""#,
            r#"cmdk-root="""#,
            r#"class="v-cmd""#,
            r#"cmdk-label="""#,
            "Actions",
            r#"data-slot="command-input-wrapper""#,
            r#"class="v-cmd__input""#,
            r#"data-slot="command-input""#,
            r#"data-part="trigger""#,
            r#"cmdk-input="""#,
            r#"role="combobox""#,
            r#"aria-autocomplete="list""#,
            r#"aria-expanded="true""#,
            r#"aria-controls=""#,
            r#"aria-labelledby=""#,
            r#"aria-label="Search commands""#,
            r#"placeholder="Find an action…""#,
            r#"data-slot="command-list""#,
            r#"data-part="content""#,
            r#"role="listbox""#,
            r#"aria-label="Suggestions""#,
            r#"cmdk-list-sizer="""#,
            r#"data-slot="command-group""#,
            r#"cmdk-group-heading="""#,
            r#"aria-hidden="true""#,
            "Notebook",
            r#"role="group""#,
            r#"data-slot="command-item""#,
            r#"role="option""#,
            r#"aria-selected="true""#,
            r#"data-selected="true""#,
            r#"aria-disabled="false""#,
            r#"aria-disabled="true""#,
            r#"data-disabled="true""#,
            r#"data-text-only="""#,
            r#"data-value="new-note""#,
            r#"class="v-menu__item -danger""#,
            r#"data-slot="command-shortcut""#,
            r#"class="v-kbd ml-auto""#,
            "⌘ N",
            r#"data-slot="command-separator""#,
            r#"role="separator""#,
            r#"class="v-menu__sep""#,
        ],
    );
    // Rust bool false must never appear as data-selected="false" or data-disabled="false".
    assert_lacks(
        &html,
        &[r#"data-selected="false""#, r#"data-disabled="false""#],
    );
    // CommandEmpty stays hidden on SSR while items have not finished mounting and search is empty.
    assert_lacks(&html, &["No matching action."]);
}

#[test]
fn command_supports_caller_overrides_slots_and_as_child() {
    let html = render(|| {
        rsx! {
            Command {
                id: "my-cmd",
                class: "extra-cmd",
                style: "width:400px",
                "aria-label": "Quick jump",
                CommandInput {
                    "aria-label": "Filter shortcuts",
                    leading: rsx! { span { class: "lead", ">" } },
                    trailing: rsx! { span { class: "trail", "ESC" } },
                }
                CommandList {
                    label: "Matches".to_string(),
                    CommandItem {
                        value: "docs".to_string(),
                        r#as: |slot: Slot| rsx! {
                            a { href: "/docs", ..slot.attributes, {slot.children} }
                        },
                        "Documentation"
                    }
                }
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="my-cmd""#,
            r#"class="v-cmd extra-cmd""#,
            r#"style="width:400px""#,
            r#"aria-label="Quick jump""#,
            "Quick jump",
            r#"aria-label="Filter shortcuts""#,
            r#"class="lead""#,
            r#"class="trail""#,
            r#"aria-label="Matches""#,
            r#"<a href="/docs""#,
            "Documentation",
        ],
    );
    // as-child suppresses automatic item-adornment unless explicitly supplied.
    assert_lacks(&html, &[r#"data-slot="item-adornment""#]);
}

#[test]
fn command_dialog_wraps_dialog_with_sr_only_title_and_description() {
    let closed_html = render(|| {
        rsx! {
            CommandDialog {
                CommandInput { placeholder: "Type a command…" }
                CommandList {
                    CommandItem { value: "open".to_string(), "Open file" }
                }
            }
        }
    });
    assert_lacks(
        &closed_html,
        &[r#"role="dialog""#, r#"data-slot="command""#],
    );

    let open_html = render(|| {
        rsx! {
            CommandDialog {
                default_open: true,
                title: "Palette".to_string(),
                description: "Jump anywhere.".to_string(),
                class: "palette-cmd",
                CommandInput { placeholder: "Type a command…" }
                CommandList {
                    CommandItem { value: "open".to_string(), "Open file" }
                }
            }
        }
    });
    assert_has(
        &open_html,
        &[
            r#"role="dialog""#,
            r#"aria-modal="true""#,
            r#"class="v-dialog p-0""#,
            r#"class="v-section sr-only""#,
            "Palette",
            r#"class="v-body-2 sr-only""#,
            "Jump anywhere.",
            r#"class="v-cmd palette-cmd""#,
            r#"data-slot="command-input""#,
        ],
    );
    // Regression: unlike cmdk 1.1.1, Command avoids a frame-0 [cmdk-empty] flash when items exist
    // and links aria-controls to the live listbox id.
    let active_html = render(|| {
        rsx! {
            Command {
                value: Some("new-note".to_string()),
                CommandInput { placeholder: "Find…" }
                CommandList {
                    CommandEmpty { "No match." }
                    CommandItem { id: "cmd-new-note", value: "new-note".to_string(), "New note" }
                }
            }
        }
    });
    assert_has(
        &active_html,
        &[
            r#"id="cmd-new-note""#,
            r#"aria-selected="true""#,
            r#"data-selected="true""#,
        ],
    );
    assert_lacks(&active_html, &[r#"cmdk-empty="""#, "No match."]);
}

#[test]
fn command_item_without_heading_group_omits_aria_labelledby() {
    let html = render(|| {
        rsx! {
            Command {
                CommandList {
                    CommandGroup {
                        CommandItem { value: "one".to_string(), "One" }
                    }
                }
            }
        }
    });
    assert_has(&html, &[r#"role="group""#]);
    assert_lacks(
        &html,
        &[
            r#"cmdk-group-heading=""#,
            r#"role="group" aria-labelledby="#,
        ],
    );
}

#[test]
fn command_controlled_input_renders_passed_value() {
    let html = render(|| {
        rsx! {
            Command {
                CommandInput { value: "zzzz" }
                CommandList {
                    CommandEmpty { "Nothing found." }
                    CommandGroup { heading: "Items".to_string(),
                        CommandItem { value: "alpha".to_string(), "Alpha" }
                    }
                }
            }
        }
    });
    assert_has(&html, &[r#"value="zzzz""#, r#"data-slot="command-input""#]);
}
