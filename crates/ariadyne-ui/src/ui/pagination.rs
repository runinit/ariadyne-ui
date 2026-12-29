//! Numbered page navigation with direct page links, chapter progress, and exact jump entry.
//!
//! Page counts and indices use `usize` rather than JavaScript numbers; `0` clamps to `1`, and
//! out-of-range page values clamp into `1..=total`. [`PaginationJump`] validates raw floating-point
//! input from the browser's numeric field so non-integers, blanks, and out-of-range values show an
//! inline status error instead of clamping silently.

use super::{Button, ButtonType, ButtonVariant, Icon, IconSize, Input, icons};
use crate::attributes::{AsChild, merge, style};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

static NEXT_PAGINATION_ID: AtomicUsize = AtomicUsize::new(1);

/// Presentation of a [`Pagination`] bar's built-in center controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaginationAppearance {
    /// Fixed seven-slot row of direct page buttons.
    #[default]
    Pages,
    /// Reading position indicator with padded numbers and progress track.
    Chapter,
    /// Numeric input with validation and a submit button.
    Jump,
}

impl PaginationAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Pages => "pages",
            Self::Chapter => "chapter",
            Self::Jump => "jump",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageSlot {
    Page(usize),
    StartGap,
    EndGap,
}

impl PageSlot {
    fn gap_key(self) -> &'static str {
        match self {
            Self::StartGap => "start-gap",
            Self::EndGap => "end-gap",
            Self::Page(_) => "",
        }
    }
}

/// Computes the fixed seven-slot window so Previous/Next hit targets do not shift.
fn page_window(current: usize, total: usize) -> Vec<PageSlot> {
    let total = total.max(1);
    let current = current.clamp(1, total);
    if total <= 7 {
        (1..=total).map(PageSlot::Page).collect()
    } else if current <= 4 {
        vec![
            PageSlot::Page(1),
            PageSlot::Page(2),
            PageSlot::Page(3),
            PageSlot::Page(4),
            PageSlot::Page(5),
            PageSlot::EndGap,
            PageSlot::Page(total),
        ]
    } else if current >= total - 3 {
        vec![
            PageSlot::Page(1),
            PageSlot::StartGap,
            PageSlot::Page(total - 4),
            PageSlot::Page(total - 3),
            PageSlot::Page(total - 2),
            PageSlot::Page(total - 1),
            PageSlot::Page(total),
        ]
    } else {
        vec![
            PageSlot::Page(1),
            PageSlot::StartGap,
            PageSlot::Page(current - 1),
            PageSlot::Page(current),
            PageSlot::Page(current + 1),
            PageSlot::EndGap,
            PageSlot::Page(total),
        ]
    }
}

/// Validates a numeric jump entry against `1..=total`.
fn validate_jump_page(value: f64, total: usize) -> Result<usize, String> {
    if !value.is_finite() || value.fract() != 0.0 || value < 1.0 || value > total as f64 {
        Err(format!("Choose a whole page from 1 to {total}."))
    } else {
        Ok(value as usize)
    }
}

/// Moves between numbered pages and announces the current position.
#[component]
pub fn Pagination(
    /// Controlled current page (1-indexed).
    #[props(default)]
    page: ReadSignal<Option<usize>>,
    /// Initial page when uncontrolled (1-indexed).
    #[props(default = 1)]
    default_page: usize,
    /// Total number of pages. Values below `1` clamp to `1`.
    #[props(default)]
    total_pages: ReadSignal<Option<usize>>,
    /// Called with the clamped 1-indexed page when navigation changes it.
    #[props(default)]
    on_page_change: Callback<usize>,
    /// Direct pages, a reading position, or exact entry for a large collection.
    #[props(default)]
    appearance: PaginationAppearance,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    /// Custom pagination parts. Omit to render the built-in navigation bar.
    children: Option<Element>,
) -> Element {
    let total_memo = use_memo(move || total_pages().unwrap_or(1).max(1));
    let (raw_page, set_raw_page) = use_controlled(page, default_page, on_page_change);
    let current_memo = use_memo(move || raw_page().clamp(1, total_memo()));

    let change = use_callback(move |next: usize| {
        let total = total_memo();
        let current = current_memo();
        let clamped = next.clamp(1, total);
        if clamped != current {
            set_raw_page.call(clamped);
        }
    });

    let total = total_memo();
    let current = current_memo();
    let composed = children.is_none();

    let base = attributes!(nav {
        class: "v-pager",
        "data-slot": "pagination",
        "data-part": "root",
        "data-pager": "",
        "data-pages": total.to_string(),
        "data-page": current.to_string(),
        "data-appearance": appearance.as_str(),
        // `data-composed` is not in tools/css.py's BOOLEAN list, so emit only when true.
        "data-composed": composed.then_some("true"),
        aria_label: "Pagination",
    });

    rsx! {
        nav { ..merge(vec![base, attributes]),
            if let Some(children) = children {
                {children}
            } else {
                PaginationPrevious {
                    disabled: current == 1,
                    onclick: move |_| change.call(current.saturating_sub(1)),
                }
                match appearance {
                    PaginationAppearance::Pages => rsx! {
                        div { class: "v-pager__pages",
                            for slot in page_window(current, total) {
                                match slot {
                                    PageSlot::Page(n) => rsx! {
                                        PaginationLink {
                                            key: "{n}",
                                            is_active: n == current,
                                            aria_label: format!("Page {n}"),
                                            onclick: move |_| change.call(n),
                                            "{n}"
                                        }
                                    },
                                    PageSlot::StartGap | PageSlot::EndGap => rsx! {
                                        PaginationEllipsis { key: "{slot.gap_key()}" }
                                    },
                                }
                            }
                        }
                    },
                    PaginationAppearance::Chapter => rsx! {
                        div { class: "v-pager__chapter", aria_hidden: "true",
                            span { "Chapter" }
                            strong {
                                "{current:02}"
                                " "
                                small {
                                    "/ "
                                    "{total:02}"
                                }
                            }
                            span { class: "v-pager__track",
                                span { style: "transform: scaleX({current as f64 / total as f64})" }
                            }
                        }
                    },
                    PaginationAppearance::Jump => rsx! {
                        PaginationJump {
                            current: current_memo,
                            total: total_memo,
                            on_change: change,
                        }
                    },
                }
                PaginationNext {
                    disabled: current == total,
                    onclick: move |_| change.call(current.saturating_add(1)),
                }
                span { class: "v-pager__info", aria_live: "polite",
                    "Page "
                    "{current}"
                    " of "
                    "{total}"
                }
            }
        }
    }
}

#[component]
fn PaginationJump(
    current: ReadSignal<usize>,
    total: ReadSignal<usize>,
    on_change: Callback<usize>,
) -> Element {
    let id = use_hook(|| {
        format!(
            "v-pager-jump-{}",
            NEXT_PAGINATION_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let hint_id = format!("{id}-hint");
    let mut error = use_signal(String::new);
    #[cfg(target_arch = "wasm32")]
    let mut input_el = use_signal(|| None::<web_sys::HtmlInputElement>);

    use_effect(move || {
        let value = current();
        #[cfg(target_arch = "wasm32")]
        if let Some(el) = input_el.read().as_ref() {
            el.set_value(&value.to_string());
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = value;
    });

    let submit = use_callback(move |()| {
        let max = total();
        #[cfg(target_arch = "wasm32")]
        let raw = input_el
            .peek()
            .as_ref()
            .map(web_sys::HtmlInputElement::value_as_number);
        #[cfg(not(target_arch = "wasm32"))]
        let raw: Option<f64> = None;

        if let Some(raw) = raw {
            match validate_jump_page(raw, max) {
                Ok(page) => {
                    error.set(String::new());
                    on_change.call(page);
                }
                Err(message) => {
                    error.set(message);
                    #[cfg(target_arch = "wasm32")]
                    if let Some(el) = input_el.peek().as_ref() {
                        let _ = el.focus();
                    }
                }
            }
        }
    });

    let err = error();
    let max = total();
    let initial = use_hook(|| current().to_string());
    let input_attrs = attributes!(input {
        onmounted: move |event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            input_el.set(
                event
                    .downcast::<web_sys::Element>()
                    .and_then(|el| el.clone().dyn_into::<web_sys::HtmlInputElement>().ok()),
            );
            #[cfg(not(target_arch = "wasm32"))]
            let _ = event;
        },
    });

    rsx! {
        div { class: "v-pager__jump",
            label { r#for: "{id}", "Go to page" }
            div { class: "v-pager__entry",
                Input {
                    id: "{id}",
                    r#type: "number",
                    min: "1",
                    max: "{max}",
                    step: "1",
                    default_value: initial,
                    aria_invalid: if err.is_empty() { "false" } else { "true" },
                    aria_describedby: "{hint_id}",
                    attributes: input_attrs,
                    oninput: move |_| error.set(String::new()),
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Enter {
                            event.prevent_default();
                            submit.call(());
                        }
                    },
                }
                span {
                    "of "
                    "{max}"
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| submit.call(()),
                    "Go"
                }
            }
            span { id: "{hint_id}", class: "v-pager__hint", role: "status",
                if err.is_empty() {
                    "Enter an exact page number."
                } else {
                    "{err}"
                }
            }
        }
    }
}

/// Unordered list container for custom composed pagination items.
#[component]
pub fn PaginationContent(
    #[props(extends = GlobalAttributes, extends = ul)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(ul {
        "data-slot": "pagination-content",
    });
    rsx! {
        ul { ..merge(vec![base, attributes]), {children} }
    }
}

/// List item wrapper inside [`PaginationContent`].
#[component]
pub fn PaginationItem(
    #[props(extends = GlobalAttributes, extends = li)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(li {
        "data-slot": "pagination-item",
    });
    rsx! {
        li { ..merge(vec![base, attributes]), {children} }
    }
}

/// Interactive page control rendered as a 44px [`Button`] (or custom element via `as`).
#[component]
pub fn PaginationLink(
    /// Marks this control as the active page with `aria-current="page"` and accent styling.
    #[props(default)]
    is_active: bool,
    /// Overrides the default variant (`Accent` when active, `Outline` otherwise).
    variant: Option<ButtonVariant>,
    /// Disables interaction.
    #[props(default)]
    disabled: bool,
    /// Called when activated while enabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut base = attributes!(button {
        class: "v-pager__link",
        "data-slot": "pagination-link",
        "data-stable-hit": "",
        "data-part": "item",
        aria_current: is_active.then_some("page"),
    });
    base.extend([
        style("min-width", "44px"),
        style("min-height", "44px"),
        style("padding-inline", "10px"),
        style("transform", "none"),
    ]);

    rsx! {
        Button {
            r#type: ButtonType::Button,
            variant: variant.unwrap_or(if is_active {
                ButtonVariant::Accent
            } else {
                ButtonVariant::Outline
            }),
            disabled,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Button navigating to the previous page.
#[component]
pub fn PaginationPrevious(
    /// Marks the control as active.
    #[props(default)]
    is_active: bool,
    /// Overrides the button variant.
    variant: Option<ButtonVariant>,
    /// Disables navigation when on the first page.
    #[props(default)]
    disabled: bool,
    /// Called when activated while enabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    /// Custom content. Defaults to a small left arrow icon.
    children: Option<Element>,
) -> Element {
    let base = attributes!(button {
        aria_label: "Previous",
        "data-pager-direction": "previous",
    });
    let content = children.unwrap_or_else(|| {
        rsx! {
            Icon { icon: icons::ARROW_LEFT, size: IconSize::Sm }
        }
    });
    rsx! {
        PaginationLink {
            is_active,
            variant,
            disabled,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {content}
        }
    }
}

/// Button navigating to the next page.
#[component]
pub fn PaginationNext(
    /// Marks the control as active.
    #[props(default)]
    is_active: bool,
    /// Overrides the button variant.
    variant: Option<ButtonVariant>,
    /// Disables navigation when on the last page.
    #[props(default)]
    disabled: bool,
    /// Called when activated while enabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    /// Custom content. Defaults to a small right arrow icon.
    children: Option<Element>,
) -> Element {
    let base = attributes!(button {
        aria_label: "Next",
        "data-pager-direction": "next",
    });
    let content = children.unwrap_or_else(|| {
        rsx! {
            Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
        }
    });
    rsx! {
        PaginationLink {
            is_active,
            variant,
            disabled,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {content}
        }
    }
}

/// Decorative ellipsis marking skipped page numbers.
#[component]
pub fn PaginationEllipsis(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(span {
        class: "v-ellipsis",
        "data-slot": "pagination-ellipsis",
        aria_hidden: "true",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), "\u{2026}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot_labels(slots: Vec<PageSlot>) -> Vec<String> {
        slots
            .into_iter()
            .map(|slot| match slot {
                PageSlot::Page(n) => n.to_string(),
                PageSlot::StartGap => "start-gap".to_string(),
                PageSlot::EndGap => "end-gap".to_string(),
            })
            .collect()
    }

    #[test]
    fn page_window_shows_all_when_total_is_seven_or_less() {
        assert_eq!(slot_labels(page_window(1, 0)), ["1"]);
        assert_eq!(slot_labels(page_window(1, 1)), ["1"]);
        assert_eq!(slot_labels(page_window(3, 5)), ["1", "2", "3", "4", "5"]);
        assert_eq!(
            slot_labels(page_window(4, 7)),
            ["1", "2", "3", "4", "5", "6", "7"]
        );
    }

    #[test]
    fn page_window_keeps_seven_slots_at_start_middle_and_end() {
        assert_eq!(
            slot_labels(page_window(1, 12)),
            ["1", "2", "3", "4", "5", "end-gap", "12"]
        );
        assert_eq!(
            slot_labels(page_window(4, 12)),
            ["1", "2", "3", "4", "5", "end-gap", "12"]
        );
        assert_eq!(
            slot_labels(page_window(5, 12)),
            ["1", "start-gap", "4", "5", "6", "end-gap", "12"]
        );
        assert_eq!(
            slot_labels(page_window(8, 12)),
            ["1", "start-gap", "7", "8", "9", "end-gap", "12"]
        );
        assert_eq!(
            slot_labels(page_window(9, 12)),
            ["1", "start-gap", "8", "9", "10", "11", "12"]
        );
        assert_eq!(
            slot_labels(page_window(12, 12)),
            ["1", "start-gap", "8", "9", "10", "11", "12"]
        );
    }

    #[test]
    fn page_window_clamps_out_of_range_current() {
        assert_eq!(
            slot_labels(page_window(0, 12)),
            ["1", "2", "3", "4", "5", "end-gap", "12"]
        );
        assert_eq!(
            slot_labels(page_window(99, 12)),
            ["1", "start-gap", "8", "9", "10", "11", "12"]
        );
    }

    #[test]
    fn validate_jump_page_accepts_integers_in_range_and_rejects_others() {
        assert_eq!(validate_jump_page(1.0, 12), Ok(1));
        assert_eq!(validate_jump_page(6.0, 12), Ok(6));
        assert_eq!(validate_jump_page(12.0, 12), Ok(12));
        for bad in [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.5, 13.0] {
            assert_eq!(
                validate_jump_page(bad, 12),
                Err("Choose a whole page from 1 to 12.".to_string()),
                "expected error for {bad}"
            );
        }
    }
}
