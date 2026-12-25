//! Combining a component's own attributes with its caller's.

use dioxus::{core::AttributeValue, html::PlatformEventData, prelude::*};
use dioxus_primitives::merge_attributes;

/// Later lists win, `class` values are joined, and event handlers all run, the caller's first.
pub(crate) fn merge(lists: Vec<Vec<Attribute>>) -> Vec<Attribute> {
    let mut handlers: Vec<Attribute> = Vec::new();
    for attribute in lists.iter().flatten() {
        let AttributeValue::Listener(later) = &attribute.value else {
            continue;
        };
        match handlers
            .iter_mut()
            .find(|handler| handler.name == attribute.name)
        {
            Some(handler) => {
                if let AttributeValue::Listener(earlier) = handler.value.clone() {
                    let later = later.clone();
                    handler.value =
                        AttributeValue::listener(move |event: Event<PlatformEventData>| {
                            later.call(event.clone().into_any());
                            earlier.call(event.into_any());
                        });
                }
            }
            None => handlers.push(attribute.clone()),
        }
    }
    let mut lists = lists;
    lists.push(handlers);
    join_styles(merge_attributes(lists))
}

/// Writing a `style` string clears properties that were set on their own, so when the caller passes
/// one, everything goes into it.
fn join_styles(mut attributes: Vec<Attribute>) -> Vec<Attribute> {
    let text = attributes
        .iter()
        .find_map(|attribute| match &attribute.value {
            AttributeValue::Text(text) if attribute.name == "style" => Some(text.clone()),
            _ => None,
        });
    let Some(text) = text else { return attributes };
    let mut joined = String::new();
    attributes.retain(|attribute| {
        let value = match &attribute.value {
            _ if attribute.namespace != Some("style") => return attribute.name != "style",
            AttributeValue::Text(value) => value.clone(),
            AttributeValue::Float(value) => value.to_string(),
            AttributeValue::Int(value) => value.to_string(),
            _ => return false,
        };
        joined.push_str(&format!("{}:{value};", attribute.name));
        false
    });
    attributes.push(Attribute::new("style", joined + &text, None, false));
    attributes
}

/// A CSS property set on its own. [`merge`] joins it with a caller's `style`.
pub(crate) fn style(name: &'static str, value: impl dioxus::core::IntoAttributeValue) -> Attribute {
    Attribute::new(name, value, Some("style"), false)
}

/// What a component hands to its `as` prop to render as another element.
#[derive(Clone, PartialEq)]
pub struct Slot {
    /// Spread these on the element.
    pub attributes: Vec<Attribute>,
    /// Render these inside the element.
    pub children: Element,
}

/// Renders a component as another element, such as a link:
/// `r#as: |slot: Slot| rsx! { a { href: "/", ..slot.attributes, {slot.children} } }`.
pub type AsChild = Callback<Slot, Element>;
