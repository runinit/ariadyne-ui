use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut custom_page = use_signal(|| 2usize);
    let stack = "display:grid;gap:20px;max-width:560px;min-width:0";

    rsx! {
        div { style: stack,
            Pagination {
                id: "pages",
                aria_label: "Pages",
                default_page: 1,
                total_pages: 12,
            }
            Pagination {
                id: "chapter",
                aria_label: "Chapter",
                default_page: 3,
                total_pages: 12,
                appearance: PaginationAppearance::Chapter,
            }
            Pagination {
                id: "jump",
                aria_label: "Jump",
                default_page: 2,
                total_pages: 12,
                appearance: PaginationAppearance::Jump,
            }
            Pagination {
                id: "composed",
                aria_label: "Custom pagination",
                PaginationContent {
                    PaginationItem {
                        PaginationPrevious {
                            disabled: custom_page() == 1,
                            onclick: move |_| {
                                let next = custom_page().saturating_sub(1).max(1);
                                custom_page.set(next);
                            },
                        }
                    }
                    for n in [1usize, 2, 3] {
                        PaginationItem { key: "{n}",
                            PaginationLink {
                                is_active: custom_page() == n,
                                r#as: move |slot: Slot| {
                                    rsx! {
                                        a {
                                            href: "#page-{n}",
                                            onclick: move |event: MouseEvent| {
                                                event.prevent_default();
                                                custom_page.set(n);
                                            },
                                            ..slot.attributes,
                                            {slot.children}
                                        }
                                    }
                                },
                                "{n}"
                            }
                        }
                    }
                    PaginationItem {
                        PaginationEllipsis {}
                    }
                    PaginationItem {
                        PaginationNext {
                            disabled: custom_page() == 3,
                            onclick: move |_| {
                                let next = (custom_page() + 1).min(3);
                                custom_page.set(next);
                            },
                        }
                    }
                }
            }
        }
    }
}
