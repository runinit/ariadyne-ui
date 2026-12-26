//! Expandable image panels with a single selected story and wrapping keyboard navigation.

use super::reference_gallery::use_gallery_selection;
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

static NEXT_GALLERY_ID: AtomicUsize = AtomicUsize::new(1);

/// An image and its expandable story.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionGalleryItem {
    /// Stable identity across reordering.
    pub id: String,
    /// Image URL.
    pub src: String,
    /// Image alternative text.
    pub alt: String,
    /// Heading shown even when collapsed.
    pub title: String,
    /// Supporting copy in the open panel.
    pub description: Option<String>,
    /// Destination of the optional Explore link.
    pub href: Option<String>,
}

/// Panel arrangement above the mobile breakpoint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AccordionGalleryOrientation {
    /// Expand panels side by side.
    #[default]
    Horizontal,
    /// Stack panels at all widths.
    Vertical,
}

/// Select an image with a heading button, arrow keys, Home or End.
#[component]
pub fn AccordionGallery(
    /// Panels in display order.
    items: ReadSignal<Vec<AccordionGalleryItem>>,
    /// Initial panel for uncontrolled selection.
    #[props(default)]
    default_index: usize,
    /// Controlled selection, wrapped into range.
    selected_index: Option<usize>,
    /// Called when a different panel is requested.
    on_selection_change: Option<Callback<usize>>,
    /// Direction of expansion.
    #[props(default)]
    orientation: AccordionGalleryOrientation,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| {
        format!(
            "cojeev-gallery-{}",
            NEXT_GALLERY_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let (mount, stage) = crate::motion::use_motion_visibility();
    let panels = items.read();
    let count = panels.len();
    let (selected, select) =
        use_gallery_selection(count, default_index, selected_index, on_selection_change);
    let mut buttons = use_hook(|| CopyValue::new(HashMap::<String, HtmlElement>::new()));
    buttons
        .write()
        .retain(|key, _| panels.iter().any(|panel| &panel.id == key));
    let orientation = match orientation {
        AccordionGalleryOrientation::Horizontal => "horizontal",
        AccordionGalleryOrientation::Vertical => "vertical",
    };
    let base = attributes!(div {
        class: "v-accordion-gallery",
        "data-slot": "accordion-gallery",
        "data-motion": if stage().enabled && stage().in_view { "on" } else { "off" },
        "data-orientation": orientation,
        onmounted: mount,
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            if panels.is_empty() {
                p { "No gallery items." }
            }
            for (index, item) in panels.iter().enumerate() {
                section {
                    key: "{item.id}",
                    class: "v-accordion-gallery__panel",
                    "data-selected": if selected == index as isize { "true" } else { "false" },
                    img { class: "v-accordion-gallery__image", src: "{item.src}", alt: "{item.alt}" }
                    h3 { class: "v-accordion-gallery__heading",
                        button {
                            r#type: "button",
                            aria_expanded: if selected == index as isize { "true" } else { "false" },
                            aria_controls: "{id}-{index}",
                            onmounted: move |event: MountedEvent| {
                                if let Some(el) = event.downcast::<web_sys::Element>()
                                    .and_then(|el| el.clone().dyn_into::<HtmlElement>().ok())
                                    && let Some(panel) = items.peek().get(index)
                                {
                                    buttons.write().insert(panel.id.clone(), el);
                                }
                            },
                            onclick: move |_| select.call(index),
                            onkeydown: move |event: KeyboardEvent| {
                                let next = match event.key() {
                                    Key::ArrowRight | Key::ArrowDown => (index + 1) % count,
                                    Key::ArrowLeft | Key::ArrowUp => (index + count - 1) % count,
                                    Key::Home => 0,
                                    Key::End => count - 1,
                                    _ => return,
                                };
                                event.prevent_default();
                                select.call(next);
                                if let Some(panel) = items.peek().get(next)
                                    && let Some(button) = buttons.peek().get(&panel.id)
                                {
                                    let _ = button.focus();
                                }
                            },
                            span { class: "v-accordion-gallery__number", {format!("{:02}", index + 1)} }
                            span { "{item.title}" }
                        }
                    }
                    div {
                        id: "{id}-{index}",
                        class: "v-accordion-gallery__story",
                        hidden: (selected != index as isize).then_some(""),
                        if let Some(description) = item.description.as_deref().filter(|s| !s.is_empty()) {
                            p { "{description}" }
                        }
                        if let Some(href) = item.href.as_deref().filter(|s| !s.is_empty()) {
                            a { href: "{href}", "Explore {item.title}" span { aria_hidden: "true", " ↗" } }
                        }
                    }
                }
            }
        }
    }
}
