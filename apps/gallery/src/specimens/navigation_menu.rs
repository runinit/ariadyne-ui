use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut selected = use_signal(|| "Notes".to_string());

    rsx! {
        div { style: "display: grid; gap: 16px; min-width: 0;",
            NavigationMenu {
                id: "nav-shelf",
                appearance: NavigationMenuAppearance::Shelf,
                orientation: NavigationMenuOrientation::Horizontal,
                "aria-label": "Notebook navigation",
                NavigationMenuList {
                    NavigationMenuItem { value: "collections",
                        NavigationMenuTrigger {
                            id: "trig-collections",
                            adornment: ItemAdornmentValue::None,
                            "Collections"
                        }
                        NavigationMenuContent {
                            div { class: "v-nav__shelf-content",
                                div { class: "v-nav__feature",
                                    Icon { icon: icons::NOTEBOOK, "aria-hidden": "true" }
                                    div {
                                        strong { "Keep a thought close" }
                                        p { "Small observations, worth keeping." }
                                    }
                                }
                                div {
                                    NavigationMenuLink {
                                        id: "link-notes",
                                        href: "#nav-status",
                                        adornment: ItemAdornmentValue::None,
                                        active: selected() == "Notes",
                                        onclick: move |_| selected.set("Notes".to_string()),
                                        span { class: "v-nav__destination",
                                            span { "Notes" }
                                            small { "Daily observations" }
                                        }
                                    }
                                    NavigationMenuLink {
                                        id: "link-ideas",
                                        href: "#nav-status",
                                        adornment: ItemAdornmentValue::None,
                                        active: selected() == "Ideas",
                                        onclick: move |_| selected.set("Ideas".to_string()),
                                        span { class: "v-nav__destination",
                                            span { "Ideas" }
                                            small { "Still taking shape" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    NavigationMenuItem { value: "resources",
                        NavigationMenuTrigger {
                            id: "trig-resources",
                            adornment: ItemAdornmentValue::None,
                            "Resources"
                        }
                        NavigationMenuContent {
                            div { class: "v-nav__compact-content",
                                p { "Useful starting points" }
                                NavigationMenuLink {
                                    id: "link-guides",
                                    href: "#nav-status",
                                    adornment: ItemAdornmentValue::None,
                                    active: selected() == "Guides",
                                    onclick: move |_| selected.set("Guides".to_string()),
                                    "Guides"
                                }
                                NavigationMenuLink {
                                    id: "link-templates",
                                    href: "#nav-status",
                                    adornment: ItemAdornmentValue::None,
                                    active: selected() == "Templates",
                                    onclick: move |_| selected.set("Templates".to_string()),
                                    "Templates"
                                }
                            }
                        }
                    }
                }
                NavigationMenuViewport {}
                NavigationMenuIndicator {}
            }

            NavigationMenu {
                id: "nav-dir",
                appearance: NavigationMenuAppearance::Directory,
                orientation: NavigationMenuOrientation::Vertical,
                "aria-label": "Directory navigation",
                NavigationMenuList {
                    NavigationMenuItem { value: "workspace",
                        NavigationMenuGroup { "Workspace" }
                        NavigationMenuLink {
                            id: "dir-notes",
                            href: "#nav-status",
                            adornment: ItemAdornmentValue::None,
                            active: selected() == "Notes",
                            onclick: move |_| selected.set("Notes".to_string()),
                            NavigationMenuLabel { "Notes" }
                            NavigationMenuCount { "12" }
                        }
                        NavigationMenuLink {
                            id: "dir-ideas",
                            href: "#nav-status",
                            adornment_id: "Ideas",
                            active: selected() == "Ideas",
                            onclick: move |_| selected.set("Ideas".to_string()),
                            NavigationMenuLabel { "Ideas" }
                            NavigationMenuCount { "8" }
                        }
                    }
                }
            }

            NavigationMenu {
                id: "nav-compact",
                appearance: NavigationMenuAppearance::Compact,
                orientation: NavigationMenuOrientation::Horizontal,
                "aria-label": "Compact navigation",
                NavigationMenuList {
                    NavigationMenuItem { value: "menu",
                        NavigationMenuTrigger {
                            id: "trig-compact",
                            adornment: ItemAdornmentValue::None,
                            "Menu"
                        }
                        NavigationMenuContent {
                            div { class: "v-nav__compact-content",
                                p { "Quick jump" }
                                NavigationMenuLink {
                                    id: "compact-notes",
                                    href: "#nav-status",
                                    adornment: ItemAdornmentValue::None,
                                    active: selected() == "Notes",
                                    onclick: move |_| selected.set("Notes".to_string()),
                                    "Notes"
                                }
                            }
                        }
                    }
                    NavigationMenuItem { value: "locked",
                        NavigationMenuTrigger {
                            id: "trig-disabled",
                            disabled: true,
                            chevron: false,
                            adornment: ItemAdornmentValue::None,
                            "Locked"
                        }
                    }
                }
                NavigationMenuViewport {}
            }

            div { id: "nav-status", class: "v-navigation-example__result", role: "status",
                strong { "Collection: {selected}" }
            }
        }
    }
}
