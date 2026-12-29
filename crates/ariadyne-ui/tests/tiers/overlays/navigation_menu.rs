//! Server-rendered markup contract for `NavigationMenu` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn root_list_item_group_label_count_and_link_emit_expected_contract() {
    let html = render(|| {
        rsx! {
            NavigationMenu {
                class: "custom-nav",
                "aria-label": "Notebook navigation",
                appearance: NavigationMenuAppearance::Directory,
                NavigationMenuGroup { "Workspace" }
                NavigationMenuList {
                    NavigationMenuItem { value: "notes",
                        NavigationMenuLink {
                            href: "#notes",
                            active: true,
                            adornment: ItemAdornmentValue::None,
                            NavigationMenuLabel { "Notes" }
                            NavigationMenuCount { "12" }
                        }
                    }
                    NavigationMenuItem { value: "ideas",
                        NavigationMenuLink {
                            href: "#ideas",
                            adornment_id: "ideas",
                            "Ideas"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            "<nav",
            r#"aria-label="Notebook navigation""#,
            r#"dir="ltr""#,
            r#"data-orientation="vertical""#,
            r#"data-slot="navigation-menu""#,
            r#"data-appearance="directory""#,
            r#"data-part="root""#,
            "v-nav",
            "custom-nav",
            r#"style="position: relative;""#,
            r#"data-slot="navigation-menu-list""#,
            r#"data-slot="navigation-menu-item""#,
            r#"data-slot="navigation-menu-group""#,
            r#"data-part="group""#,
            "v-nav__group",
            r#"data-slot="navigation-menu-link""#,
            r#"data-part="item""#,
            r#"data-active="""#,
            r#"aria-current="page""#,
            "v-nav__item",
            r#"data-slot="navigation-menu-label""#,
            "v-nav__label",
            r#"data-slot="navigation-menu-count""#,
            r#"data-part="indicator""#,
            "v-nav__count",
            r#"data-slot="item-adornment""#,
        ],
    );
}

#[test]
fn triggers_and_content_emit_aria_and_never_boolean_false_data_disabled() {
    let html = render(|| {
        let disabled = use_signal(|| true);
        rsx! {
            NavigationMenu {
                orientation: NavigationMenuOrientation::Horizontal,
                dir: Direction::Rtl,
                appearance: NavigationMenuAppearance::Shelf,
                default_value: "collections",
                NavigationMenuList {
                    NavigationMenuItem { value: "collections",
                        NavigationMenuTrigger {
                            id: "trig-collections",
                            adornment: ItemAdornmentValue::None,
                            "Collections"
                        }
                        NavigationMenuContent { id: "panel-collections",
                            a { href: "#a", "Notes" }
                        }
                    }
                    NavigationMenuItem { value: "locked",
                        NavigationMenuTrigger {
                            id: "trig-locked",
                            disabled,
                            chevron: false,
                            adornment: ItemAdornmentValue::None,
                            "Locked"
                        }
                        NavigationMenuContent {
                            p { "Hidden" }
                        }
                    }
                }
                NavigationMenuViewport {}
                NavigationMenuIndicator {}
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Main""#,
            r#"dir="rtl""#,
            r#"data-orientation="horizontal""#,
            r#"data-appearance="shelf""#,
            r#"id="trig-collections""#,
            r#"data-slot="navigation-menu-trigger""#,
            r#"data-part="trigger""#,
            r#"data-state="open""#,
            r#"aria-expanded="true""#,
            "aria-controls=",
            r#"id="trig-locked""#,
            r#"data-disabled="true""#,
            r#"aria-expanded="false""#,
            r#"data-slot="navigation-menu-content""#,
            r#"data-part="content""#,
            r#"data-slot="navigation-menu-viewport""#,
            r#"data-part="viewport""#,
            "v-state-chevron",
        ],
    );
    assert_lacks(&html, &[r#"data-disabled="false""#, "Hidden"]);
}

#[test]
fn link_and_trigger_support_as_child_and_content_force_mount() {
    let html = render(|| {
        rsx! {
            NavigationMenu {
                NavigationMenuList {
                    NavigationMenuItem { value: "custom",
                        NavigationMenuTrigger {
                            adornment: ItemAdornmentValue::None,
                            chevron: false,
                            r#as: |slot: Slot| rsx! { button { class: "custom-trig", ..slot.attributes, {slot.children} } },
                            "Custom trigger"
                        }
                        NavigationMenuContent { force_mount: true,
                            p { "Always mounted" }
                        }
                    }
                    NavigationMenuItem { value: "link",
                        NavigationMenuLink {
                            href: "#home",
                            adornment: ItemAdornmentValue::None,
                            r#as: |slot: Slot| rsx! { a { class: "custom-link", ..slot.attributes, {slot.children} } },
                            "Home"
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            "custom-trig",
            "custom-link",
            "Always mounted",
            "pointer-events:none",
            r#"data-state="closed""#,
        ],
    );
}
