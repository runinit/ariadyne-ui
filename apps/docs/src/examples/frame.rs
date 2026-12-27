//! Keep each browser context alive while the workbench changes.
#[path = "../../../docs-embed/src/config.rs"]
#[allow(dead_code)] // The host only needs the encoding half of the protocol.
mod config;
use crate::{preview::StageMode, theme::use_docs_theme};
pub(crate) use config::EmbedConfig;
use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlIFrameElement, MessageEvent, Window};

#[component]
pub(super) fn EmbedFrame(request: EmbedConfig, #[props(default)] lazy: bool) -> Element {
    let global = use_docs_theme().mode;
    let mode = try_consume_context::<StageMode>()
        .map(|stage| (stage.0)())
        .filter(|m| m != "auto")
        .unwrap_or_else(|| global().as_str().into());
    let title = format!(
        "Ariadyne {} example",
        request.widget.as_deref().unwrap_or(&request.name)
    );
    let query = request.query();
    let src = use_hook(|| {
        #[cfg(target_arch = "wasm32")]
        let prefix = router().prefix().unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        let prefix = "";
        let prefix = prefix.trim_end_matches('/');
        format!("{prefix}/embed/?{query}&mode={mode}")
    });
    let mut frame = use_signal(|| None::<HtmlIFrameElement>);
    let is_shape_studio = request.widget.as_deref() == Some("shape-playground");
    let is_hero_assembly = request.widget.as_deref() == Some("hero-assembly");
    let mut height = use_signal(|| match request.widget.as_deref() {
        Some("shape-playground") => 760,
        Some("hero-assembly") => 520,
        _ if request.compact => 180,
        _ if request.name.ends_with("chart") => 360,
        _ => 240,
    });
    let send = use_callback({
        let query = query.clone();
        let mode = mode.clone();
        move |()| {
            if let Some(child) = frame
                .peek()
                .as_ref()
                .and_then(HtmlIFrameElement::content_window)
                && let Some(origin) = web_sys::window().and_then(|w| w.location().origin().ok())
            {
                for data in [
                    format!("ariadyne-embed-config:{query}"),
                    format!("ariadyne-embed-mode:{mode}"),
                ] {
                    let _ = child.post_message(&data.into(), &origin);
                }
            }
        }
    });
    use_effect(use_reactive((&query, &mode), move |_| send.call(())));
    debug_assert!(
        request.widget.is_some() || !super::is_inline(&request.name),
        "inline example {} must not mount EmbedFrame",
        request.name
    );
    let overlay = (crate::inventory::find_entry(&request.name).is_some_and(|e| e.phase == 3)
        && !super::is_inline(&request.name))
        || matches!(request.name.as_str(), "drawer" | "linear-modal");
    let max_h = if is_shape_studio {
        2400
    } else if is_hero_assembly {
        760
    } else if request.name == "adjuster" {
        3400
    } else if matches!(request.name.as_str(), "bento-builder" | "bento-grid") {
        if request.compact { 1200 } else { 2400 }
    } else if matches!(
        request.name.as_str(),
        "glass-sculpture"
            | "flow-sculpture"
            | "particle-sculpture"
            | "glyph-sculpture"
            | "dither-sculpture"
            | "ink-sculpture"
    ) {
        2200
    } else {
        1200
    };
    let receive = use_callback(move |msg: String| {
        if msg == "ariadyne-embed-ready" {
            send.call(());
        } else if let Some(px) = msg
            .strip_prefix("ariadyne-embed-height:")
            .and_then(|s| s.parse::<u32>().ok())
        {
            let next = px.clamp(if overlay { 360 } else { 160 }, max_h);
            if next != *height.peek() {
                height.set(next);
            }
        }
    });
    use_hook(|| {
        std::rc::Rc::new(if cfg!(target_arch = "wasm32") {
            listen(frame, receive)
        } else {
            None
        })
    });
    rsx! {
        iframe {
            class:"docs-embed-frame",title,src,
            "loading": if lazy {"lazy"} else {"eager"},
            height:"{height}",
            onmounted:move |event|{
                frame.set(event.data().downcast::<web_sys::Element>().cloned().and_then(|el|el.dyn_into().ok()));
                send.call(());
            },
            onload:move |_|send.call(()),
        }
    }
}

struct Listener(Window, Closure<dyn Fn(MessageEvent)>);
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .0
            .remove_event_listener_with_callback("message", self.1.as_ref().unchecked_ref());
    }
}
fn listen(frame: Signal<Option<HtmlIFrameElement>>, receive: Callback<String>) -> Option<Listener> {
    let window = web_sys::window()?;
    let origin = window.location().origin().ok()?;
    let handler = Closure::wrap(Box::new(move |event: MessageEvent| {
        if event.origin() == origin
            && let Some(child) = frame
                .peek()
                .as_ref()
                .and_then(HtmlIFrameElement::content_window)
            && event.source().as_ref() == Some(child.unchecked_ref())
            && let Some(data) = event.data().as_string()
        {
            receive.call(data);
        }
    }) as Box<dyn Fn(_)>);
    window
        .add_event_listener_with_callback("message", handler.as_ref().unchecked_ref())
        .ok()?;
    Some(Listener(window, handler))
}
