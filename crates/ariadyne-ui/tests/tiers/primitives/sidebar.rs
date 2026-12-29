//! Markup contract tests for the sidebar component suite.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn default_sidebar_contract() {
    fn app() -> Element {
        rsx! {
            Sidebar {
                SidebarHeader {
                    SidebarMenuLabel { "Studio" }
                    SidebarTrigger {}
                }
                SidebarContent {
                    SidebarGroupLabel { "Workspace" }
                    SidebarMenuButton { href: "#notes", is_active: true, label: "Notes",
                        Icon { icon: icons::FILE_TEXT }
                        SidebarMenuLabel { "Notes" }
                        SidebarMenuBadge { "3" }
                    }
                    SidebarMenuButton { href: "#inbox", label: "Inbox",
                        Icon { icon: icons::INBOX }
                        SidebarMenuLabel { "Inbox" }
                    }
                }
                SidebarFooter {
                    SidebarMenuLabel { "All synced" }
                }
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            r#"<aside"#,
            r#"data-slot="sidebar""#,
            r#"data-part="root""#,
            r#"data-state="expanded""#,
            r#"data-layout="container""#,
            r#"v-sidebar"#,
            r#"data-slot="sidebar-header""#,
            r#"data-part="header""#,
            r#"v-brand"#,
            r#"data-slot="sidebar-trigger""#,
            r#"data-part="trigger""#,
            r#"data-rail-collapse="""#,
            r#"aria-expanded="true""#,
            r#"aria-label="Collapse the rail""#,
            r#"v-collapse"#,
            r#"data-slot="sidebar-content""#,
            r#"data-part="viewport""#,
            r#"aria-label="Destinations""#,
            r#"v-nav"#,
            r#"data-slot="sidebar-group-label""#,
            r#"v-nav__group"#,
            r#"data-slot="sidebar-menu-button""#,
            r#"data-state="active""#,
            r#"aria-current="page""#,
            r#"aria-label="Notes""#,
            r#"data-state="inactive""#,
            r#"aria-label="Inbox""#,
            r#"v-nav__item"#,
            r#"data-slot="sidebar-menu-label""#,
            r#"v-nav__label"#,
            r#"data-slot="sidebar-menu-badge""#,
            r#"v-nav__count"#,
            r#"data-slot="sidebar-footer""#,
            r#"data-part="footer""#,
            r#"v-sidebar__foot"#,
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"-mini"#,
            r#"data-appearance"#,
            r#"data-morph"#,
            r#"data-r="css""#,
        ],
    );
}

#[test]
fn collapsed_sidebar_state_and_trigger() {
    fn app() -> Element {
        rsx! {
            Sidebar { default_open: false,
                SidebarHeader {
                    SidebarTrigger {}
                }
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            r#"data-state="collapsed""#,
            r#"v-sidebar -mini"#,
            r#"aria-expanded="false""#,
            r#"aria-label="Expand the rail""#,
            r#"data-icon-name="chevron-right""#,
        ],
    );
}

#[test]
fn appearances_and_viewport_layout() {
    fn app() -> Element {
        rsx! {
            Sidebar { appearance: SidebarAppearance::Folio, layout: SidebarLayout::Viewport,
                SidebarMenuLabel { "Folio" }
            }
            Sidebar { appearance: SidebarAppearance::Index,
                SidebarMenuLabel { "Index" }
            }
            Sidebar { appearance: SidebarAppearance::Drawer,
                SidebarMenuLabel { "Drawer" }
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            r#"data-appearance="folio""#,
            r#"data-layout="viewport""#,
            r#"data-appearance="index""#,
            r#"data-appearance="drawer""#,
            r#"data-morph="both""#,
            r#"data-r="css""#,
        ],
    );
}

#[test]
fn provider_shares_state_with_sidebar_and_hook() {
    #[component]
    fn Probe() -> Element {
        let sidebar = use_sidebar();
        let state = if (sidebar.open)() {
            "provider-open"
        } else {
            "provider-closed"
        };
        rsx! { span { "{state}" } }
    }

    fn app() -> Element {
        rsx! {
            SidebarProvider { default_open: false,
                Probe {}
                Sidebar {
                    SidebarHeader {
                        SidebarTrigger {}
                    }
                }
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            "provider-closed",
            r#"data-state="collapsed""#,
            r#"aria-expanded="false""#,
        ],
    );
}

#[test]
fn sidebar_inherits_controlled_closed_provider_with_disabled_trigger() {
    let html = render(|| {
        let open = use_signal(|| false);
        let disabled = use_signal(|| true);
        rsx! {
            SidebarProvider { open,
                Sidebar {
                    SidebarTrigger { disabled }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="collapsed""#,
            r#"data-slot="sidebar-trigger""#,
            r#"aria-expanded="false""#,
            r#"aria-label="Expand the rail""#,
            r#"data-state="disabled""#,
            r#"aria-disabled="true""#,
            " disabled=true",
        ],
    );
}

#[test]
fn controlled_sidebar_and_caller_overrides() {
    fn app() -> Element {
        rsx! {
            Sidebar {
                open: false,
                id: "custom-rail",
                class: "my-rail",
                SidebarContent { aria_label: "Custom nav",
                    SidebarMenuButton {
                        label: "Ignored",
                        aria_label: "Custom link",
                        r#as: move |slot: Slot| rsx! { button { r#type: "button", ..slot.attributes, {slot.children} } },
                        SidebarMenuLabel { "Dashboard" }
                    }
                }
            }
        }
    }

    let html = render(app);
    assert_has(
        &html,
        &[
            r#"id="custom-rail""#,
            r#"my-rail"#,
            r#"v-sidebar"#,
            r#"data-state="collapsed""#,
            r#"aria-label="Custom nav""#,
            r#"<button"#,
            r#"type="button""#,
            r#"aria-label="Custom link""#,
        ],
    );
    assert_lacks(&html, &[r#"aria-label="Ignored""#]);
}
