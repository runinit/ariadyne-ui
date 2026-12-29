//! Multiline text input with optional owned scrollbar, composer frame, and character counter.
//!
//! [`TextareaScrollArea`] registers its inner [`Textarea`] through context rather than cloning a
//! child element, keeping the scrollbar attached to the native editor across surface changes.
//!
//! [`TextareaCount`] measures JavaScript UTF-16 code units (`str::encode_utf16().count()`), matching
//! upstream `value.length`, where characters outside the BMP count as 2.

use super::{ControlRadius, ElementScrollBar, FieldAppearance};
use crate::{
    attributes::merge,
    motion::use_behaviour,
    surface::{SurfaceRole, SurfaceStyle, render_surface_face, use_control_surface},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use web_sys::HtmlElement;

#[derive(Clone, Copy)]
struct TextareaComposerOwned;

#[derive(Clone, Copy)]
struct TextareaScrollCtx {
    element: Signal<Option<HtmlElement>>,
    refresh: Signal<u64>,
}

struct TextareaScrollGuard {
    ctx: Option<TextareaScrollCtx>,
    el: HtmlElement,
}

impl Drop for TextareaScrollGuard {
    fn drop(&mut self) {
        if let Some(mut ctx) = self.ctx
            && let Ok(mut slot) = ctx.element.try_write()
            && slot.as_ref() == Some(&self.el)
        {
            *slot = None;
        }
    }
}

/// Counts UTF-16 code units to match JavaScript's `String.prototype.length`.
fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

/// Styled native `<textarea>` control with optional field appearance and corner radius.
#[component]
pub fn Textarea(
    /// Surface treatment (`contour`, `editorial`, or `inset`).
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Controlled text value. Omit for an uncontrolled `<textarea>`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    /// Called on every input edit.
    oninput: Option<EventHandler<FormEvent>>,
    /// Called when the textarea commits a change.
    onchange: Option<EventHandler<FormEvent>>,
    #[props(extends = GlobalAttributes, extends = textarea)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let composer_owned = try_use_context::<TextareaComposerOwned>();
    let wrap_surface = crate::surface::use_field_surface_wrapper(surface);
    let (surface_attrs, has_cut_face) = use_control_surface(surface, radius, SurfaceRole::Field);
    let scroll_ctx = try_use_context::<TextareaScrollCtx>();
    let mount = use_behaviour(move |el: HtmlElement| {
        if let Some(mut ctx) = scroll_ctx
            && let Ok(mut slot) = ctx.element.try_write()
        {
            *slot = Some(el.clone());
        }
        TextareaScrollGuard {
            ctx: scroll_ctx,
            el,
        }
    });

    let mut prev_value = use_hook(|| CopyValue::new(None::<Option<String>>));
    use_effect(move || {
        let current = value();
        let (should_update, changed) = {
            let prev = prev_value.peek();
            match prev.as_ref() {
                None => (true, false),
                Some(prev) if *prev == current => (false, false),
                Some(_) => (true, true),
            }
        };
        if should_update {
            prev_value.set(Some(current));
        }
        if changed
            && let Some(mut ctx) = scroll_ctx
            && let Ok(mut refresh) = ctx.refresh.try_write()
        {
            *refresh = refresh.wrapping_add(1);
        }
    });

    let current_value = value();
    let mut base = attributes!(textarea {
        class: "v-textarea",
        "data-slot": "textarea",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-part": "root",
        onmounted: mount,
    });
    if let Some(ref text) = current_value {
        base.extend(attributes!(textarea {
            value: text.clone()
        }));
    }
    if let Some(oninput) = oninput {
        base.extend(attributes!(textarea { oninput }));
    }
    if let Some(onchange) = onchange {
        base.extend(attributes!(textarea { onchange }));
    }

    // Mirror controlled `value` into the text node when no children are supplied so SSR markup and
    // DOM `textContent` match React's controlled `<textarea>` representation.
    let content = match children {
        Some(children) => children,
        None => match current_value {
            Some(text) => rsx! { "{text}" },
            None => rsx! {},
        },
    };

    // InputGroupTextarea delegates its native editor here, but its group owns the frame.
    let group_owned = attributes.iter().any(|attr| {
        attr.name == "data-slot"
            && matches!(&attr.value, dioxus::core::AttributeValue::Text(slot) if slot == "input-group-textarea")
    });
    if composer_owned.is_some() || group_owned || !wrap_surface {
        base.extend(radius.map(ControlRadius::style));
        return rsx! { textarea { ..merge(vec![base, attributes]), {content} } };
    }

    let wrapper = attributes!(span {
        class: "v-field-surface v-field-surface--textarea",
        "data-slot": "textarea-surface",
    });
    let wrapper_attrs = merge(vec![wrapper, surface_attrs]);
    let merged = merge(vec![base, attributes]);
    rsx! {
        span { ..wrapper_attrs,
            textarea { ..merged, {content} }
            {render_surface_face(has_cut_face)}
        }
    }
}

/// Wraps a [`Textarea`] with an owned [`ElementScrollBar`] while keeping native editing,
/// resize, form submission, and focus intact.
#[component]
pub fn TextareaScrollArea(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let element = use_signal(|| None::<HtmlElement>);
    let refresh = use_signal(|| 0_u64);
    use_context_provider(|| TextareaScrollCtx { element, refresh });

    let base = attributes!(div {
        class: "v-textarea-scroll",
        "data-slot": "textarea-scroll-area",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
            ElementScrollBar {
                scroll_element: element,
                refresh_key: refresh,
            }
        }
    }
}

/// Shared surface framing a [`Textarea`] and its [`TextareaComposerBar`].
#[component]
pub fn TextareaComposer(
    /// Surface treatment (`contour`, `editorial`, or `inset`).
    appearance: Option<FieldAppearance>,
    /// Corner radius override via `--v-control-radius`.
    radius: Option<ControlRadius>,
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (surface_attrs, has_cut_face) = use_control_surface(surface, radius, SurfaceRole::Field);
    use_context_provider(|| TextareaComposerOwned);
    let base = attributes!(div {
        class: "v-composer",
        "data-slot": "textarea-composer",
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-part": "root",
    });
    let merged = merge(vec![base, surface_attrs, attributes]);
    rsx! {
        div { ..merged,
            {render_surface_face(has_cut_face)}
            {children}
        }
    }
}

/// Footer row inside a [`TextareaComposer`] holding counts, metadata, and actions.
#[component]
pub fn TextareaComposerBar(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-composer__bar",
        "data-slot": "textarea-composer-bar",
        "data-part": "footer",
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Displays the UTF-16 character count for a [`Textarea`], optionally alongside `max_length`.
#[component]
pub fn TextareaCount(
    /// Draft text whose UTF-16 length is shown (matching JS `value.length`).
    #[props(into)]
    value: ReadSignal<String>,
    /// Optional maximum character limit rendered as ` / {max_length}`.
    max_length: Option<usize>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(span {
        class: "v-composer__count",
        "data-slot": "textarea-count",
    });
    let text = value();
    let count = utf16_len(&text);

    rsx! {
        span { ..merge(vec![base, attributes]),
            "{count}"
            if let Some(max) = max_length {
                " / {max}"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::utf16_len;

    #[test]
    fn utf16_len_matches_js_string_length() {
        assert_eq!(utf16_len(""), 0);
        assert_eq!(utf16_len("hello"), 5);
        assert_eq!(utf16_len("café"), 4);
        assert_eq!(utf16_len("😀"), 2);
        assert_eq!(utf16_len("a😀b"), 4);
        assert_eq!(utf16_len("ライン"), 3);
    }
}
