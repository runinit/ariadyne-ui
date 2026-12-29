//! Server-rendered markup of `Breadcrumb` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn landmark_structure_and_current_page() {
    let html = render(|| {
        rsx! {
            Breadcrumb {
                BreadcrumbBack {}
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink { href: "/library", "Library" }
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbEllipsis {}
                    }
                    BreadcrumbSeparator {}
                    BreadcrumbItem {
                        BreadcrumbPage { "Notes" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<nav"#,
            r#"class="v-crumbs""#,
            r#"data-slot="breadcrumb""#,
            r#"data-part="root""#,
            r#"aria-label="Breadcrumb""#,
            r#"data-slot="breadcrumb-back""#,
            r#"class="v-ibtn""#,
            r#"type="button""#,
            r#"aria-label="Back""#,
            r#"data-icon-name="arrow-left""#,
            r#"<ol"#,
            r#"data-slot="breadcrumb-list""#,
            r#"<li"#,
            r#"data-slot="breadcrumb-item""#,
            r#"data-slot="breadcrumb-link""#,
            r#"data-part="item""#,
            r#"data-stable-hit="""#,
            r#"href="/library""#,
            r#"data-slot="breadcrumb-separator""#,
            r#"role="presentation""#,
            r#"aria-hidden="true""#,
            r#"data-icon-name="chevron-right""#,
            r#"data-slot="breadcrumb-ellipsis""#,
            "\u{2026}",
            r#"data-slot="breadcrumb-page""#,
            r#"data-part="page""#,
            r#"aria-current="page""#,
            r#"data-state="active""#,
            "Notes</span>",
        ],
    );
    assert_lacks(&html, &["data-presentation="]);
}

#[test]
fn presentations_emit_data_presentation() {
    let trail = render(|| {
        rsx! {
            Breadcrumb { presentation: BreadcrumbPresentation::Trail,
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbPage { "Here" }
                    }
                }
            }
        }
    });
    let pocket = render(|| {
        rsx! {
            Breadcrumb { presentation: BreadcrumbPresentation::Pocket,
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbPage { "Here" }
                    }
                }
            }
        }
    });
    let directory = render(|| {
        rsx! {
            Breadcrumb { presentation: BreadcrumbPresentation::Directory,
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbPage { "Here" }
                    }
                }
            }
        }
    });
    assert_has(&trail, &[r#"data-presentation="trail""#]);
    assert_has(&pocket, &[r#"data-presentation="pocket""#]);
    assert_has(&directory, &[r#"data-presentation="directory""#]);
}

#[test]
fn as_slot_forwards_link_and_separator_attributes() {
    let html = render(|| {
        rsx! {
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem {
                        BreadcrumbLink {
                            class: "router-link",
                            r#as: |slot: Slot| rsx! { a { href: "/docs", ..slot.attributes, {slot.children} } },
                            "Docs"
                        }
                    }
                    BreadcrumbSeparator {
                        class: "custom-sep",
                        r#as: |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                        "/"
                    }
                    BreadcrumbItem {
                        BreadcrumbPage { "API" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"<a"#,
            r#"href="/docs""#,
            r#"data-slot="breadcrumb-link""#,
            r#"data-part="item""#,
            r#"data-stable-hit="""#,
            r#"class="router-link""#,
            r#"Docs</a>"#,
            r#"<span"#,
            r#"data-slot="breadcrumb-separator""#,
            r#"role="presentation""#,
            r#"aria-hidden="true""#,
            r#"class="custom-sep""#,
            "/</span>",
        ],
    );
    assert_lacks(&html, &[r#"data-icon-name="chevron-right""#]);
}

#[test]
fn caller_overrides_win_and_classes_join() {
    let html = render(|| {
        rsx! {
            Breadcrumb { class: "extra-nav", aria_label: "Path",
                BreadcrumbBack {
                    class: "extra-back",
                    aria_label: "Go up",
                    disabled: true,
                    span { "Up" }
                }
                BreadcrumbList { class: "extra-list",
                    BreadcrumbItem { class: "extra-item",
                        BreadcrumbLink { href: "#a", class: "extra-link", "Parent" }
                    }
                    BreadcrumbSeparator { class: "extra-sep", span { "/" } }
                    BreadcrumbEllipsis { class: "extra-ellipsis", "data-slot": "overflow" }
                    BreadcrumbItem {
                        BreadcrumbPage { class: "extra-page", "data-state": "current", "Leaf" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-crumbs extra-nav""#,
            r#"aria-label="Path""#,
            r#"class="v-ibtn extra-back""#,
            r#"aria-label="Go up""#,
            " disabled",
            "Up</span>",
            r#"class="extra-list""#,
            r#"class="extra-item""#,
            r#"class="extra-link""#,
            r#"class="extra-sep""#,
            r#"class="extra-ellipsis""#,
            r#"data-slot="overflow""#,
            r#"class="extra-page""#,
            r#"data-state="current""#,
        ],
    );
    assert_lacks(&html, &[r#"data-icon-name="arrow-left""#]);
}
