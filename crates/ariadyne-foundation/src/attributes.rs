//! Combining a component's own attributes with its caller's.

pub use ariadyne_attributes::attributes;
use dioxus::{core::AttributeValue, html::PlatformEventData, prelude::*};
use std::fmt::Write as _;

/// K-way merges attribute lists by name and namespace. Later lists win for the same
/// `(name, namespace)` pair, while `class` text values are concatenated with a single space
/// and OR-ed volatility.
fn merge_attributes(mut lists: Vec<Vec<Attribute>>) -> Vec<Attribute> {
    let mut merged = Vec::new();
    for list in &mut lists {
        list.sort_by_key(|a| a.name);
    }
    let mut iters: Vec<_> = lists
        .into_iter()
        .map(|list| list.into_iter().peekable())
        .collect();

    while let Some(min_name) = iters
        .iter_mut()
        .filter_map(|it| it.peek().map(|a| a.name))
        .min()
    {
        let mut by_namespace: Vec<Attribute> = Vec::new();

        for iter in &mut iters {
            while let Some(attr) = iter.next_if(|a| a.name == min_name) {
                if let Some(existing) = by_namespace
                    .iter_mut()
                    .find(|a| a.namespace == attr.namespace)
                {
                    if attr.name == "class" {
                        let was_volatile = existing.volatile;
                        *existing = match (&existing.value, &attr.value) {
                            (AttributeValue::Text(a), AttributeValue::Text(b)) => Attribute {
                                name: attr.name,
                                namespace: attr.namespace,
                                volatile: was_volatile || attr.volatile,
                                value: AttributeValue::Text(join_class(a, b)),
                            },
                            _ => attr,
                        };
                    } else {
                        *existing = attr;
                    }
                } else {
                    by_namespace.push(attr);
                }
            }
        }

        merged.extend(by_namespace);
    }

    merged
}

fn join_class(a: &str, b: &str) -> String {
    let (a, b) = (a.trim(), b.trim());
    if !a.is_empty() && !b.is_empty() {
        format!("{a} {b}")
    } else {
        format!("{a}{b}")
    }
}

/// Later lists win, `class` values are joined, and event handlers all run, the caller's first.
pub fn merge(mut lists: Vec<Vec<Attribute>>) -> Vec<Attribute> {
    // Strip `None` optional `class` / `style` attributes (e.g. `class: Option<&str>` = `None`)
    // before handing off to `merge_attributes`, which would otherwise overwrite a component's
    // own `class` or `style` attribute with `AttributeValue::None`.
    for list in &mut lists {
        list.retain(|attr| {
            !(matches!(attr.value, AttributeValue::None)
                && matches!(attr.name, "class" | "style")
                && attr.namespace.is_none())
        });
    }
    // Fast-path: most renders have zero overlapping event listener names across lists, so avoid
    // cloning every listener or reallocating `lists` unless a collision actually exists.
    let mut seen: Vec<&'static str> = Vec::new();
    let mut has_collision = false;
    'scan: for attribute in lists.iter().flatten() {
        if !matches!(attribute.value, AttributeValue::Listener(_)) {
            continue;
        }
        if seen.contains(&attribute.name) {
            has_collision = true;
            break 'scan;
        }
        seen.push(attribute.name);
    }
    if has_collision {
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
        lists.push(handlers);
    }
    let mut joined_style: Option<String> = None;
    let mut style_count = 0usize;
    for attr in lists.iter().flatten() {
        if let AttributeValue::Text(text) = &attr.value
            && attr.name == "style"
            && attr.namespace.is_none()
        {
            style_count += 1;
            let trimmed = text.trim_end_matches(';');
            if !trimmed.is_empty() {
                match &mut joined_style {
                    Some(existing) => {
                        existing.push(';');
                        existing.push_str(trimmed);
                    }
                    None => joined_style = Some(trimmed.to_string()),
                }
            }
        }
    }
    let mut merged = merge_attributes(lists);
    if style_count > 1
        && let Some(joined) = joined_style
    {
        merged.retain(|attr| !(attr.name == "style" && attr.namespace.is_none()));
        merged.push(Attribute::new("style", joined, None, false));
    }
    join_styles(merged)
}

/// Writing a `style` string clears properties that were set on their own, so when the caller passes
/// one, everything goes into it.
fn join_styles(mut attributes: Vec<Attribute>) -> Vec<Attribute> {
    if !attributes.iter().any(|a| a.namespace == Some("style")) {
        return attributes;
    }
    let text = attributes
        .iter()
        .find_map(|attribute| match &attribute.value {
            AttributeValue::Text(text) if attribute.name == "style" => Some(text.clone()),
            _ => None,
        });
    let Some(text) = text else { return attributes };
    let mut joined = String::with_capacity(text.len() + 32);
    attributes.retain(|attribute| {
        if attribute.namespace != Some("style") {
            return attribute.name != "style";
        }
        match &attribute.value {
            AttributeValue::Text(value) => {
                let _ = write!(joined, "{}:{value};", attribute.name);
            }
            AttributeValue::Float(value) => {
                let _ = write!(joined, "{}:{value};", attribute.name);
            }
            AttributeValue::Int(value) => {
                let _ = write!(joined, "{}:{value};", attribute.name);
            }
            _ => {}
        }
        false
    });
    joined.push_str(&text);
    attributes.push(Attribute::new("style", joined, None, false));
    attributes
}

/// A CSS property set on its own. [`merge`] joins it with a caller's `style`.
pub fn style(name: &'static str, value: impl dioxus::core::IntoAttributeValue) -> Attribute {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn none_caller_class_preserves_base_class() {
        let base = vec![Attribute::new("class", "v-seg", None, false)];
        let caller = vec![Attribute::new("class", AttributeValue::None, None, false)];
        let merged = merge(vec![base, caller]);
        let class_val = merged.iter().find(|a| a.name == "class").map(|a| &a.value);
        assert_eq!(class_val, Some(&AttributeValue::Text("v-seg".to_string())));
    }

    #[test]
    fn some_caller_class_joins_with_base_class() {
        let base = vec![Attribute::new("class", "v-seg", None, false)];
        let caller = vec![Attribute::new("class", "-pink", None, false)];
        let merged = merge(vec![base, caller]);
        let class_val = merged.iter().find(|a| a.name == "class").map(|a| &a.value);
        assert_eq!(
            class_val,
            Some(&AttributeValue::Text("v-seg -pink".to_string()))
        );
    }

    #[test]
    fn multiple_style_strings_join_with_caller_last() {
        let base = vec![Attribute::new(
            "style",
            "--v-canvas:#faf4ed;--v-text:#111;",
            None,
            false,
        )];
        let caller = vec![Attribute::new(
            "style",
            "display:grid;--v-text:#222",
            None,
            false,
        )];
        let merged = merge(vec![base, caller]);
        let style_val = merged
            .iter()
            .find(|a| a.name == "style" && a.namespace.is_none())
            .map(|a| &a.value);
        assert_eq!(
            style_val,
            Some(&AttributeValue::Text(
                "--v-canvas:#faf4ed;--v-text:#111;display:grid;--v-text:#222".to_string()
            ))
        );
    }

    #[test]
    fn merge_attributes_overwrites_non_class_and_trims_classes() {
        let a = vec![
            Attribute::new("z", "1", None, false),
            Attribute::new("class", "  foo  ", None, true),
            Attribute::new("id", "first", None, false),
        ];
        let b = vec![
            Attribute::new("a", "2", None, false),
            Attribute::new("class", "  bar  ", None, false),
            Attribute::new("id", "second", None, false),
        ];
        let merged = merge_attributes(vec![a, b]);
        let names: Vec<_> = merged.iter().map(|attr| attr.name).collect();
        assert_eq!(names, vec!["a", "class", "id", "z"]);
        let class_attr = merged.iter().find(|attr| attr.name == "class").unwrap();
        assert_eq!(
            class_attr.value,
            AttributeValue::Text("foo bar".to_string())
        );
        assert!(class_attr.volatile);
        let id_attr = merged.iter().find(|attr| attr.name == "id").unwrap();
        assert_eq!(id_attr.value, AttributeValue::Text("second".to_string()));
    }

    #[test]
    fn merge_attributes_handles_empty_class() {
        let merged = merge_attributes(vec![
            vec![Attribute::new("class", "", None, false)],
            vec![Attribute::new("class", "bar", None, false)],
        ]);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].value, AttributeValue::Text("bar".to_string()));
    }
}
