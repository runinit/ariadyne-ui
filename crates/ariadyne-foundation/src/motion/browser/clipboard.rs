//! Copy from the trigger's own document, including inside modal focus scopes.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Document, FocusOptions, HtmlDocument, HtmlElement, HtmlInputElement, HtmlTextAreaElement,
};

#[doc(hidden)]
#[allow(missing_docs)]
pub async fn copy(trigger: &HtmlElement, text: &str) -> bool {
    let Some(document) = trigger.owner_document() else {
        return false;
    };
    if let Some(view) = document.default_view()
        && write_text(&view, text).await
    {
        return true;
    }
    copy_with_selection(&document, Some(trigger), text).unwrap_or(false)
}

#[doc(hidden)]
#[allow(missing_docs)]
pub async fn copy_text(trigger: Option<&HtmlElement>, text: &str) -> bool {
    if let Some(el) = trigger {
        return copy(el, text).await;
    }
    let Some(window) = web_sys::window() else {
        return false;
    };
    if write_text(&window, text).await {
        return true;
    }
    let Some(document) = window.document() else {
        return false;
    };
    copy_with_selection(&document, None, text).unwrap_or(false)
}

async fn write_text(view: &web_sys::Window, text: &str) -> bool {
    let clipboard = view.navigator().clipboard();
    // A missing method or a synchronous exception must also take the fallback path.
    if !clipboard.is_null()
        && !clipboard.is_undefined()
        && let Ok(method) = js_sys::Reflect::get(&clipboard, &"writeText".into())
        && let Some(write) = method.dyn_ref::<js_sys::Function>()
        && let Ok(value) = write.call1(&clipboard, &text.into())
        && let Ok(promise) = value.dyn_into::<js_sys::Promise>()
        && promise.await.is_ok()
    {
        return true;
    }
    false
}

fn copy_with_selection(
    document: &Document,
    trigger: Option<&HtmlElement>,
    text: &str,
) -> Result<bool, JsValue> {
    let active = document
        .active_element()
        .and_then(|el| el.dyn_into::<HtmlElement>().ok());
    let field = active.as_ref().and_then(field_selection);
    let selection = document.get_selection()?;
    let ranges: Vec<_> = selection
        .iter()
        .flat_map(|s| {
            (0..s.range_count()).filter_map(|i| s.get_range_at(i).ok().map(|r| r.clone_range()))
        })
        .collect();
    let scroll = document
        .default_view()
        .and_then(|view| Some((view.scroll_x().ok()?, view.scroll_y().ok()?, view)));
    let area = document
        .create_element("textarea")?
        .dyn_into::<HtmlTextAreaElement>()?;
    area.set_value(text);
    area.set_read_only(true);
    area.set_tab_index(-1);
    area.set_attribute("aria-hidden", "true")?;
    area.set_attribute("data-copy-fallback", "")?;
    area.style().set_css_text("position:fixed;inset-block-start:0;inset-inline-start:-9999px;width:1px;height:1px;padding:0;border:0;font-size:16px;opacity:0;");
    let Some(parent) = trigger
        .and_then(|el| el.parent_element())
        .or_else(|| document.body().map(Into::into))
    else {
        return Ok(false);
    };
    let focus = FocusOptions::new();
    focus.set_prevent_scroll(true);
    parent.append_child(&area)?;
    // Keep all fallible operations inside this closure so cleanup always runs.
    let result = (|| {
        area.focus_with_options(&focus)?;
        area.select();
        area.set_selection_range(0, text.encode_utf16().count() as u32)?;
        document
            .unchecked_ref::<HtmlDocument>()
            .exec_command("copy")
    })();
    area.remove();
    let connected = active.filter(|el| el.is_connected());
    if let Some(el) = &connected {
        let _ = el.focus_with_options(&focus);
    }
    if let Some(selection) = selection {
        let _ = selection.remove_all_ranges();
        for range in ranges {
            let _ = selection.add_range(&range);
        }
    }
    // Restoring document ranges may have reset a focused field's native selection.
    if let (Some(el), Some((start, end, direction))) = (connected, field) {
        if let Some(input) = el.dyn_ref::<HtmlInputElement>() {
            let _ = input.set_selection_range_with_direction(start, end, &direction);
        } else if let Some(area) = el.dyn_ref::<HtmlTextAreaElement>() {
            let _ = area.set_selection_range_with_direction(start, end, &direction);
        }
    }
    if let Some((x, y, view)) = scroll {
        view.scroll_to_with_x_and_y(x, y);
    }
    result
}

fn field_selection(el: &HtmlElement) -> Option<(u32, u32, String)> {
    let (start, end, direction) = if let Some(input) = el.dyn_ref::<HtmlInputElement>() {
        (
            input.selection_start(),
            input.selection_end(),
            input.selection_direction(),
        )
    } else {
        let area = el.dyn_ref::<HtmlTextAreaElement>()?;
        (
            area.selection_start(),
            area.selection_end(),
            area.selection_direction(),
        )
    };
    Some((
        start.ok()??,
        end.ok()??,
        direction.ok().flatten().unwrap_or_default(),
    ))
}
