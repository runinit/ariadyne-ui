use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| "notes");
    let row = "display:flex;flex-wrap:wrap;align-items:flex-start;gap:12px;margin-bottom:12px";
    let label = "margin:0 0 4px;font-size:var(--fs-meta);color:var(--v-text-2)";
    rsx! {
        div { style: row,
            div {
                p { style: label, "Default & collapsed" }
                div { style: "display:flex;flex-wrap:wrap;align-items:stretch;gap:12px",
                    Sidebar { id: "sidebar-default",
                        SidebarHeader {
                            SidebarMenuLabel { "Studio" }
                            SidebarTrigger { id: "sidebar-trigger" }
                        }
                        SidebarContent {
                            SidebarGroupLabel { "Workspace" }
                            SidebarMenuButton {
                                id: "nav-notes",
                                href: "#notes",
                                label: "Notes",
                                is_active: active() == "notes",
                                onclick: move |e: MouseEvent| {
                                    e.prevent_default();
                                    active.set("notes");
                                },
                                Icon { icon: icons::FILE_TEXT }
                                SidebarMenuLabel { "Notes" }
                                SidebarMenuBadge { "3" }
                            }
                            SidebarMenuButton {
                                id: "nav-inbox",
                                href: "#inbox",
                                label: "Inbox",
                                is_active: active() == "inbox",
                                onclick: move |e: MouseEvent| {
                                    e.prevent_default();
                                    active.set("inbox");
                                },
                                Icon { icon: icons::INBOX }
                                SidebarMenuLabel { "Inbox" }
                            }
                            SidebarMenuButton {
                                href: "#archive",
                                label: "Archive",
                                is_active: active() == "archive",
                                onclick: move |e: MouseEvent| {
                                    e.prevent_default();
                                    active.set("archive");
                                },
                                Icon { icon: icons::CLOCK }
                                SidebarMenuLabel { "Archive" }
                            }
                        }
                        SidebarFooter {
                            SidebarGroupLabel { "Synced" }
                        }
                    }
                    Sidebar { id: "sidebar-collapsed", default_open: false,
                        SidebarHeader {
                            SidebarTrigger {}
                        }
                        SidebarContent {
                            SidebarMenuButton { href: "#notes", label: "Notes", is_active: true,
                                Icon { icon: icons::FILE_TEXT }
                                SidebarMenuLabel { "Notes" }
                                SidebarMenuBadge { "3" }
                            }
                            SidebarMenuButton { href: "#inbox", label: "Inbox",
                                Icon { icon: icons::INBOX }
                                SidebarMenuLabel { "Inbox" }
                            }
                        }
                    }
                }
            }
            div {
                p { style: label, "Folio" }
                Sidebar { appearance: SidebarAppearance::Folio,
                    SidebarHeader {
                        SidebarMenuLabel { "Personal" }
                        SidebarTrigger {}
                    }
                    SidebarContent { aria_label: "Personal destinations",
                        SidebarGroupLabel { "Library" }
                        SidebarMenuButton { href: "#folio-notes", label: "Notes", is_active: true,
                            Icon { icon: icons::FILE_TEXT }
                            SidebarMenuLabel { "Notes" }
                            SidebarMenuBadge { "4" }
                        }
                        SidebarMenuButton { href: "#folio-ideas", label: "Ideas",
                            Icon { icon: icons::SPARKLES }
                            SidebarMenuLabel { "Ideas" }
                        }
                    }
                    SidebarFooter {
                        p { "Everything stays close." }
                    }
                }
            }
            div {
                p { style: label, "Index" }
                Sidebar { appearance: SidebarAppearance::Index,
                    SidebarHeader {
                        SidebarMenuLabel { "Index" }
                        SidebarTrigger {}
                    }
                    SidebarContent { aria_label: "Index destinations",
                        SidebarMenuButton { href: "#idx-notes", label: "Notes", is_active: true,
                            Icon { icon: icons::FILE_TEXT }
                            SidebarMenuLabel { "Notes" }
                            SidebarMenuBadge { "2" }
                        }
                        SidebarMenuButton { href: "#idx-clock", label: "History",
                            Icon { icon: icons::CLOCK }
                            SidebarMenuLabel { "History" }
                        }
                    }
                    SidebarFooter {
                        p { "Compact index." }
                    }
                }
            }
        }
        div {
            p { style: label, "Drawer" }
            Sidebar { appearance: SidebarAppearance::Drawer,
                SidebarHeader {
                    SidebarMenuLabel { "Menu" }
                    SidebarTrigger {}
                }
                SidebarContent { aria_label: "Drawer destinations",
                    SidebarMenuButton { href: "#drawer-notes", label: "Notes", is_active: true,
                        Icon { icon: icons::FILE_TEXT }
                        SidebarMenuLabel { "Notes" }
                    }
                    SidebarMenuButton { href: "#drawer-settings", label: "Settings",
                        Icon { icon: icons::SETTINGS }
                        SidebarMenuLabel { "Settings" }
                    }
                }
            }
        }
    }
}
