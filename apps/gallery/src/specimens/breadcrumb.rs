use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let section = "margin-bottom:16px";
    let label = "margin:0 0 6px;font-size:var(--fs-meta);color:var(--v-text-2)";
    rsx! {
        div { style: section,
            p { style: label, "Default with back and ellipsis" }
            Breadcrumb {
                BreadcrumbBack { id: "back", aria_label: "Go to Projects" }
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink { id: "home-link", href: "#library", "Library" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbEllipsis {}
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#projects", "Projects" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbPage { "Garden journal" }
                    }
                }
            }
        }
        div { style: section,
            p { style: label, "Custom separator" }
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#library", "Library" }
                    }
                    BreadcrumbSeparator { "/" }
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#notes", "Field notes" }
                    }
                    BreadcrumbSeparator { "/" }
                    BreadcrumbItem {
                        BreadcrumbPage { "Seeds" }
                    }
                }
            }
        }
        div { style: section,
            p { style: label, "Trail presentation" }
            Breadcrumb { presentation: BreadcrumbPresentation::Trail,
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#library", "Library" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#projects", "Projects" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbPage {
                            Icon { icon: icons::FILE_TEXT, size: IconSize::Sm }
                            "Garden journal"
                        }
                    }
                }
            }
        }
        div { style: section,
            p { style: label, "Pocket presentation" }
            Breadcrumb { presentation: BreadcrumbPresentation::Pocket,
                BreadcrumbBack { aria_label: "Go to Projects" }
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbEllipsis {}
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbLink { href: "#projects", "Projects" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbPage {
                            Icon { icon: icons::FILE_TEXT, size: IconSize::Sm }
                            "Garden journal"
                        }
                    }
                }
            }
        }
        div {
            p { style: label, "Directory presentation" }
            Breadcrumb { presentation: BreadcrumbPresentation::Directory,
                BreadcrumbList {
                    BreadcrumbItem { style: "--crumb-depth:0",
                        BreadcrumbLink { href: "#library", "Library" }
                    }
                    BreadcrumbItem { style: "--crumb-depth:1",
                        BreadcrumbSeparator {}
                        BreadcrumbLink { href: "#projects", "Projects" }
                    }
                    BreadcrumbItem { style: "--crumb-depth:2",
                        BreadcrumbSeparator {}
                        BreadcrumbPage {
                            Icon { icon: icons::FILE_TEXT, size: IconSize::Sm }
                            "Garden journal"
                        }
                    }
                }
            }
        }
    }
}
