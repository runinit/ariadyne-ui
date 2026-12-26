//! Semantic HTML tables wrapped in a custom horizontal [`ScrollArea`] container.
//!
//! [`TableContainer`] composes [`ScrollArea`] with a horizontal [`ScrollBar`] and updates
//! `data-scrollable` (`"more"` or `"end"`) whenever the viewport resizes, mutates, or scrolls.

use super::{ScrollArea, ScrollAreaVariant, ScrollBar, ScrollDirection, ScrollOrientation};
use crate::{
    attributes::merge,
    motion::{
        BROWSER,
        browser::dom::{self, ElementExt, Listener, Resizes},
        use_behaviour,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use js_sys::Array;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{HtmlElement, MutationObserver, MutationObserverInit};

/// Visual composition preset applied to a [`Table`] via `data-appearance`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableAppearance {
    /// Compact register with tighter row height and thin dividers.
    Ledger,
    /// Spacious records layout with room for descriptions and actions.
    Rich,
    /// Side-by-side matrix with fixed column widths and highlighted column headers.
    Comparison,
}

impl TableAppearance {
    /// Returns the `data-appearance` attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ledger => "ledger",
            Self::Rich => "rich",
            Self::Comparison => "comparison",
        }
    }
}

/// Computes `data-scrollable` for a horizontal table viewport.
///
/// Returns `None` when remaining scroll room is below 2px, `"end"` when scrolled within 14px of
/// the far edge, and `"more"` otherwise. In RTL containers `scroll_left` is negative as the user
/// scrolls toward the end.
pub(crate) fn scrollable_state(
    scroll_width: f64,
    client_width: f64,
    scroll_left: f64,
    rtl: bool,
) -> Option<&'static str> {
    let room = scroll_width - client_width;
    if room < 2.0 {
        return None;
    }
    let travelled = if rtl { -scroll_left } else { scroll_left };
    Some(if travelled >= room - 14.0 {
        "end"
    } else {
        "more"
    })
}

fn extract_dir(attrs: &[Attribute]) -> ScrollDirection {
    attrs
        .iter()
        .rev()
        .find(|attr| attr.name == "dir")
        .and_then(|attr| match &attr.value {
            AttributeValue::Text(s) if s.eq_ignore_ascii_case("rtl") => Some(ScrollDirection::Rtl),
            AttributeValue::Text(s) if s.eq_ignore_ascii_case("ltr") => Some(ScrollDirection::Ltr),
            _ => None,
        })
        .unwrap_or(ScrollDirection::Ltr)
}

fn read_scroll_left(el: &web_sys::Element) -> f64 {
    js_sys::Reflect::get(el, &JsValue::from_str("scrollLeft"))
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or_else(|| f64::from(el.scroll_left()))
}

fn mark_scrollable(el: &HtmlElement) {
    let scroll_width = f64::from(el.scroll_width());
    let client_width = f64::from(el.client_width());
    let scroll_left = read_scroll_left(el);
    let rtl = el.computed("direction") == "rtl";
    match scrollable_state(scroll_width, client_width, scroll_left, rtl) {
        Some(state) => el.attr("data-scrollable", state),
        None => {
            let _ = el.remove_attribute("data-scrollable");
        }
    }
}

struct ChildSubtreeObserver {
    observer: MutationObserver,
    _closure: Closure<dyn FnMut(Array)>,
}

impl ChildSubtreeObserver {
    fn new(target: &web_sys::Element, mut f: impl FnMut() + 'static) -> Option<Self> {
        let closure = Closure::<dyn FnMut(Array)>::new(move |_: Array| f());
        let observer = MutationObserver::new(closure.as_ref().unchecked_ref()).ok()?;
        let options = MutationObserverInit::new();
        options.set_child_list(true);
        options.set_subtree(true);
        let _ = observer.observe_with_options(target, &options);
        Some(Self {
            observer,
            _closure: closure,
        })
    }
}

impl Drop for ChildSubtreeObserver {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

struct ContainerGuard {
    _resize: Rc<RefCell<Option<Resizes>>>,
    _mutation: Option<ChildSubtreeObserver>,
    _scroll: Listener,
}

fn observe_viewport(el: &HtmlElement, slot: &Rc<RefCell<Option<Resizes>>>) {
    let mark_el = el.clone();
    let observer = Resizes::new(move |_| mark_scrollable(&mark_el));
    if let Some(obs) = &observer {
        obs.observe(el);
        let children = el.children();
        for index in 0..children.length() {
            if let Some(child) = children.item(index) {
                obs.observe(&child);
            }
        }
    }
    *slot.borrow_mut() = observer;
    mark_scrollable(el);
}

/// Scrollable wrapper around a [`Table`], backed by [`ScrollArea`] with a horizontal [`ScrollBar`].
///
/// Updates `data-scrollable` on the viewport to `"more"` or `"end"` as content overflows or
/// scrolls, and shares explicit `dir="rtl"` / `dir="ltr"` with the enclosing scroll area.
#[component]
pub fn TableContainer(
    /// Called after the container updates `data-scrollable` on scroll.
    #[props(default)]
    onscroll: Option<EventHandler<Event<ScrollData>>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let scroll_dir = extract_dir(&attributes);
    let mut viewport_el = use_signal(|| None::<HtmlElement>);

    let mount_viewport = use_behaviour(move |el: HtmlElement| {
        if !BROWSER {
            return None;
        }
        viewport_el.set(Some(el.clone()));
        let resize_slot = Rc::new(RefCell::new(None::<Resizes>));
        observe_viewport(&el, &resize_slot);

        let mut_el = el.clone();
        let mut_slot = Rc::clone(&resize_slot);
        let mutation = ChildSubtreeObserver::new(&el, move || {
            observe_viewport(&mut_el, &mut_slot);
        });

        let scroll_el = el.clone();
        let scroll = dom::listen(&el, "scroll", move |_: web_sys::Event| {
            mark_scrollable(&scroll_el);
        });

        struct DropClear(Signal<Option<HtmlElement>>);
        impl Drop for DropClear {
            fn drop(&mut self) {
                let _ = self.0.try_write().map(|mut s| *s = None);
            }
        }
        let _clear = DropClear(viewport_el);

        Some((
            ContainerGuard {
                _resize: resize_slot,
                _mutation: mutation,
                _scroll: scroll,
            },
            _clear,
        ))
    });

    let handle_scroll = use_callback(move |event: Event<ScrollData>| {
        if BROWSER && let Some(el) = viewport_el.peek().as_ref() {
            mark_scrollable(el);
        }
        if let Some(handler) = onscroll {
            handler.call(event);
        }
    });

    let viewport_wrapper = use_callback(move |viewport: Element| {
        rsx! {
            {viewport}
            ScrollBar { orientation: ScrollOrientation::Horizontal }
        }
    });

    let own_viewport_attrs = attributes!(div {
        class: "v-table-viewport",
        "data-slot": "table-container",
        "data-part": "viewport",
        onmounted: move |event| mount_viewport.call(event),
        onscroll: move |event| handle_scroll.call(event),
    });
    let viewport_attributes = merge(vec![attributes, own_viewport_attrs]);

    rsx! {
        ScrollArea {
            dir: scroll_dir,
            variant: ScrollAreaVariant::Plain,
            class: "v-table-scroll v-table-wrap",
            viewport_attributes,
            viewport_wrapper,
            {children}
        }
    }
}

/// Root semantic `<table>` element with optional [`TableAppearance`] preset.
#[component]
pub fn Table(
    /// Optional visual composition preset (`ledger`, `rich`, or `comparison`).
    #[props(default)]
    appearance: Option<TableAppearance>,
    #[props(extends = GlobalAttributes, extends = table)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(table {
        class: "v-table",
        "data-slot": "table",
        "data-appearance": appearance.map(TableAppearance::as_str),
        "data-part": "root",
    });
    rsx! {
        table { ..merge(vec![base, attributes]), {children} }
    }
}

/// Header row group (`<thead>`) inside a [`Table`].
#[component]
pub fn TableHeader(
    #[props(extends = GlobalAttributes, extends = thead)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(thead {
        "data-slot": "table-header",
    });
    rsx! {
        thead { ..merge(vec![base, attributes]), {children} }
    }
}

/// Body row group (`<tbody>`) inside a [`Table`].
#[component]
pub fn TableBody(
    #[props(extends = GlobalAttributes, extends = tbody)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(tbody {
        "data-slot": "table-body",
    });
    rsx! {
        tbody { ..merge(vec![base, attributes]), {children} }
    }
}

/// Footer row group (`<tfoot>`) inside a [`Table`].
#[component]
pub fn TableFooter(
    #[props(extends = GlobalAttributes, extends = tfoot)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(tfoot {
        "data-slot": "table-footer",
    });
    rsx! {
        tfoot { ..merge(vec![base, attributes]), {children} }
    }
}

/// Table row (`<tr>`) inside a header, body, or footer group.
#[component]
pub fn TableRow(
    /// Called when the row is clicked.
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Called when a key is pressed while the row has focus.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = tr)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut base = attributes!(tr {
        "data-slot": "table-row",
    });
    if let Some(onclick) = onclick {
        base.extend(attributes!(tr {
            onclick: move |event: MouseEvent| onclick.call(event),
        }));
    }
    if let Some(onkeydown) = onkeydown {
        base.extend(attributes!(tr {
            onkeydown: move |event: KeyboardEvent| onkeydown.call(event),
        }));
    }
    rsx! {
        tr { ..merge(vec![base, attributes]), {children} }
    }
}

/// Header cell (`<th>`), defaulting to `scope="col"`. Pass `scope: "row"` for comparison rows.
#[component]
pub fn TableHead(
    /// Right-aligns the header with tabular numerals.
    #[props(default)]
    numeric: bool,
    #[props(extends = GlobalAttributes, extends = th)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(th {
        class: numeric.then_some("-num"),
        "data-slot": "table-head",
        scope: "col",
    });
    rsx! {
        th { ..merge(vec![base, attributes]), {children} }
    }
}

/// Standard table data cell (`<td>`).
#[component]
pub fn TableCell(
    /// Right-aligns the cell with tabular numerals and semibold weight.
    #[props(default)]
    numeric: bool,
    #[props(extends = GlobalAttributes, extends = td)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(td {
        class: numeric.then_some("-num"),
        "data-slot": "table-cell",
    });
    rsx! {
        td { ..merge(vec![base, attributes]), {children} }
    }
}

/// Descriptive table caption (`<caption>`).
#[component]
pub fn TableCaption(
    #[props(extends = GlobalAttributes, extends = caption)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(caption {
        "data-slot": "table-caption",
    });
    rsx! {
        caption { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollable_state_handles_room_and_end_threshold() {
        assert_eq!(scrollable_state(400.0, 400.0, 0.0, false), None);
        assert_eq!(scrollable_state(401.9, 400.0, 0.0, false), None);
        assert_eq!(scrollable_state(500.0, 400.0, 0.0, false), Some("more"));
        assert_eq!(scrollable_state(500.0, 400.0, 85.9, false), Some("more"));
        assert_eq!(scrollable_state(500.0, 400.0, 86.0, false), Some("end"));
        assert_eq!(scrollable_state(500.0, 400.0, 100.0, false), Some("end"));
    }

    #[test]
    fn scrollable_state_handles_rtl_negative_scroll_left() {
        assert_eq!(scrollable_state(500.0, 400.0, 0.0, true), Some("more"));
        assert_eq!(scrollable_state(500.0, 400.0, -85.0, true), Some("more"));
        assert_eq!(scrollable_state(500.0, 400.0, -86.0, true), Some("end"));
        assert_eq!(scrollable_state(500.0, 400.0, -100.0, true), Some("end"));
    }
}
