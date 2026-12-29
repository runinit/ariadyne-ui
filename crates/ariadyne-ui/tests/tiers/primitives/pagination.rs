//! Server-rendered markup of `Pagination` and its subcomponents.

use crate::common;

use ariadyne_ui::{Slot, ui::*};
use common::*;
use dioxus::prelude::*;

#[test]
fn default_pages_mode_renders_seven_slot_window_and_boundaries() {
    let html = render(|| {
        rsx! {
            Pagination { default_page: 1, total_pages: 12 }
        }
    });
    assert_has(
        &html,
        &[
            r#"<nav"#,
            r#"class="v-pager""#,
            r#"data-slot="pagination""#,
            r#"data-part="root""#,
            r#"data-pager="""#,
            r#"data-pages="12""#,
            r#"data-page="1""#,
            r#"data-appearance="pages""#,
            r#"data-composed="true""#,
            r#"aria-label="Pagination""#,
            r#"data-pager-direction="previous""#,
            r#"aria-label="Previous""#,
            r#"data-icon-name="arrow-left""#,
            r#"class="v-pager__pages""#,
            r#"aria-label="Page 1""#,
            r#"aria-current="page""#,
            r#"class="v-btn -accent v-pager__link""#,
            r#"aria-label="Page 5""#,
            r#"aria-label="Page 12""#,
            r#"class="v-btn -outline v-pager__link""#,
            r#"data-slot="pagination-ellipsis""#,
            r#"class="v-ellipsis""#,
            r#"aria-hidden="true""#,
            "\u{2026}",
            r#"data-pager-direction="next""#,
            r#"aria-label="Next""#,
            r#"data-icon-name="arrow-right""#,
            r#"class="v-pager__info""#,
            r#"aria-live="polite""#,
            "min-width:44px",
            "min-height:44px",
            "padding-inline:10px",
            "transform:none",
            " disabled",
        ],
    );
    assert_lacks(&html, &[r#"aria-label="Page 6""#]);
}

#[test]
fn middle_and_end_pages_shift_window_and_disable_next_at_end() {
    let middle = render(|| {
        rsx! {
            Pagination { page: 6usize, total_pages: 12 }
        }
    });
    assert_has(
        &middle,
        &[
            r#"data-page="6""#,
            r#"aria-label="Page 1""#,
            r#"aria-label="Page 5""#,
            r#"aria-label="Page 6""#,
            r#"aria-label="Page 7""#,
            r#"aria-label="Page 12""#,
        ],
    );
    assert_eq!(
        middle.matches(r#"data-slot="pagination-ellipsis""#).count(),
        2
    );
    assert_lacks(&middle, &[" disabled"]);

    let end = render(|| {
        rsx! {
            Pagination { page: 12usize, total_pages: 12 }
        }
    });
    assert_has(
        &end,
        &[
            r#"data-page="12""#,
            r#"aria-label="Page 8""#,
            r#"aria-label="Page 12""#,
            " disabled",
        ],
    );
    assert_eq!(end.matches(r#"data-slot="pagination-ellipsis""#).count(), 1);
}

#[test]
fn zero_total_pages_clamps_to_one_and_disables_both_arrows() {
    let html = render(|| {
        rsx! {
            Pagination { page: 5usize, total_pages: 0 }
        }
    });
    assert_has(&html, &[r#"data-pages="1""#, r#"data-page="1""#]);
    assert_eq!(html.matches(" disabled").count(), 2);
}

#[test]
fn chapter_appearance_renders_padded_progress_readout() {
    let html = render(|| {
        rsx! {
            Pagination {
                page: 3usize,
                total_pages: 12,
                appearance: PaginationAppearance::Chapter,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-appearance="chapter""#,
            r#"data-composed="true""#,
            r#"class="v-pager__chapter""#,
            r#"aria-hidden="true""#,
            "Chapter",
            "03",
            "/ ",
            "12",
            r#"class="v-pager__track""#,
            "transform: scaleX(0.25)",
        ],
    );
}

#[test]
fn jump_appearance_renders_labelled_number_input_and_status_hint() {
    let html = render(|| {
        rsx! {
            Pagination {
                default_page: 2,
                total_pages: 12,
                appearance: PaginationAppearance::Jump,
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-appearance="jump""#,
            r#"data-composed="true""#,
            r#"class="v-pager__jump""#,
            "Go to page",
            r#"class="v-pager__entry""#,
            r#"type="number""#,
            r#"min="1""#,
            r#"max="12""#,
            r#"step="1""#,
            r#"value="2""#,
            r#"aria-invalid="false""#,
            r#"aria-describedby=""#,
            "of ",
            "12",
            r#"class="v-btn -secondary""#,
            "Go</button>",
            r#"class="v-pager__hint""#,
            r#"role="status""#,
            "Enter an exact page number.",
        ],
    );
}

#[test]
fn composed_parts_omit_data_composed_and_support_as_slot() {
    let html = render(|| {
        rsx! {
            Pagination { aria_label: "Chapter links",
                PaginationContent {
                    PaginationItem {
                        PaginationPrevious {}
                    }
                    PaginationItem {
                        PaginationLink {
                            is_active: true,
                            class: "custom-link",
                            style: "min-width:60px",
                            r#as: |slot: Slot| rsx! { a { href: "#p1", ..slot.attributes, {slot.children} } },
                            "1"
                        }
                    }
                    PaginationItem {
                        PaginationEllipsis {}
                    }
                    PaginationItem {
                        PaginationNext { span { "More" } }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Chapter links""#,
            r#"<ul"#,
            r#"data-slot="pagination-content""#,
            r#"<li"#,
            r#"data-slot="pagination-item""#,
            r#"<a"#,
            r##"href="#p1""##,
            r#"data-slot="pagination-link""#,
            r#"data-part="item""#,
            r#"data-stable-hit="""#,
            r#"aria-current="page""#,
            r#"custom-link"#,
            "min-width:44px",
            "min-width:60px",
            "1</a>",
            r#"data-slot="pagination-ellipsis""#,
            "More</span></button>",
        ],
    );
    assert_lacks(
        &html,
        &[
            "data-composed=",
            r#"class="v-pager__pages""#,
            r#"data-icon-name="arrow-right""#,
        ],
    );
}

#[test]
fn caller_overrides_win_and_classes_join() {
    let html = render(|| {
        rsx! {
            Pagination { class: "extra-nav", aria_label: "Results pages",
                PaginationContent { class: "extra-list",
                    PaginationItem { class: "extra-item",
                        PaginationLink {
                            class: "extra-link",
                            variant: ButtonVariant::Secondary,
                            is_active: true,
                            "data-slot": "custom-page",
                            "7"
                        }
                    }
                    PaginationItem {
                        PaginationEllipsis { class: "extra-ellipsis", "data-slot": "gap" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"class="v-pager extra-nav""#,
            r#"aria-label="Results pages""#,
            r#"class="extra-list""#,
            r#"class="extra-item""#,
            r#"class="v-btn -secondary v-pager__link extra-link""#,
            r#"data-slot="custom-page""#,
            r#"aria-current="page""#,
            r#"class="v-ellipsis extra-ellipsis""#,
            r#"data-slot="gap""#,
        ],
    );
}
