//! Keep each browser context alive while the workbench changes.
#[path = "../../../docs-embed/src/config.rs"]
#[allow(dead_code)] // The host only needs the encoding half of the protocol.
mod config;
use crate::{
    preview::{PrimaryEmbedReady, StageMode},
    theme::use_docs_theme,
};
pub(crate) use config::EmbedConfig;
use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlIFrameElement, MessageEvent, Window};

pub(crate) fn initial_embed_height(
    name: &str,
    widget: Option<&str>,
    compact: bool,
    overlay: bool,
) -> u32 {
    match widget {
        Some("shape-playground") => 760,
        Some("hero-assembly") => 520,
        _ if name == "organism-assembly" => {
            if compact {
                580
            } else {
                574
            }
        }
        _ if name == "organism-composition" => {
            if compact {
                500
            } else {
                502
            }
        }
        _ if overlay && !compact => 360,
        _ if compact => 180,
        _ if name.ends_with("chart") => 360,
        _ => 240,
    }
}

fn humanize(value: &str) -> String {
    let mut chars = value.replace('-', " ").chars().collect::<Vec<_>>();
    if let Some(first) = chars.first_mut() {
        *first = first.to_ascii_uppercase();
    }
    chars.into_iter().collect()
}

#[cfg(target_arch = "wasm32")]
struct ObserverGuard {
    observer: web_sys::IntersectionObserver,
    _closure: Closure<dyn FnMut(web_sys::js_sys::Array, web_sys::IntersectionObserver)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for ObserverGuard {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

#[component]
pub(super) fn EmbedFrame(
    request: EmbedConfig,
    #[props(default)] lazy: bool,
    #[props(default)] defer: bool,
) -> Element {
    let global = use_docs_theme().mode;
    let mode = try_consume_context::<StageMode>()
        .map(|stage| (stage.0)())
        .filter(|m| m != "auto")
        .unwrap_or_else(|| global().as_str().into());
    let ready_ctx = try_consume_context::<PrimaryEmbedReady>();
    let title = format!(
        "Ariadyne {} example",
        request.widget.as_deref().unwrap_or(&request.name)
    );
    let query = request.query();
    let prefix = use_hook(|| {
        #[cfg(target_arch = "wasm32")]
        let prefix = router().prefix().unwrap_or_default();
        #[cfg(not(target_arch = "wasm32"))]
        let prefix = String::new();
        prefix.trim_end_matches('/').to_string()
    });
    let initial_src = format!("{prefix}/embed/?{query}&mode={mode}");
    let src = use_hook({
        let initial_src = initial_src.clone();
        move || initial_src
    });
    let hash_match = use_hook({
        #[cfg(target_arch = "wasm32")]
        let (hash_name, hash_variant) = (request.name.clone(), request.variant.clone());
        move || {
            #[cfg(target_arch = "wasm32")]
            {
                let hash = web_sys::window()
                    .and_then(|w| w.location().hash().ok())
                    .unwrap_or_default();
                let target = hash.trim_start_matches('#').to_ascii_lowercase();
                let name = hash_name.to_ascii_lowercase();
                let variant = hash_variant.to_ascii_lowercase();
                !target.is_empty()
                    && (target == variant
                        || target == name
                        || target == format!("{name}-{variant}"))
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                false
            }
        }
    });
    let is_shape_studio = request.widget.as_deref() == Some("shape-playground");
    let is_hero_assembly = request.widget.as_deref() == Some("hero-assembly");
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
    let mut frame = use_signal(|| None::<HtmlIFrameElement>);
    let mut height = use_signal(|| {
        initial_embed_height(
            &request.name,
            request.widget.as_deref(),
            request.compact,
            overlay,
        )
    });
    let mut latest_query = use_signal(|| query.clone());
    let mut latest_mode = use_signal(|| mode.clone());
    let mut last_sent = use_signal(|| None::<(String, String)>);
    let mut activated = use_signal(|| hash_match);
    let mut focus_on_load = use_signal(|| false);
    let mut mounted_src = use_signal(|| hash_match.then(|| initial_src.clone()));
    let mut slot_el = use_signal(|| None::<web_sys::Element>);
    #[cfg(target_arch = "wasm32")]
    let observer_guard = use_hook(|| CopyValue::new(None::<ObserverGuard>));
    if latest_query.peek().as_str() != query.as_str() {
        latest_query.set(query.clone());
    }
    if latest_mode.peek().as_str() != mode.as_str() {
        latest_mode.set(mode.clone());
    }
    let notify_primary = if !defer && !request.compact && request.widget.is_none() {
        ready_ctx
    } else {
        None
    };
    let activate = use_callback({
        let prefix = prefix.clone();
        move |focus: bool| {
            if focus {
                focus_on_load.set(true);
            }
            if mounted_src.peek().is_none() {
                let query = latest_query.peek().clone();
                let mode = latest_mode.peek().clone();
                mounted_src.set(Some(format!("{prefix}/embed/?{query}&mode={mode}")));
            }
            if !*activated.peek() {
                activated.set(true);
            }
        }
    });
    let send = use_callback(move |()| {
        if let Some(child) = frame
            .peek()
            .as_ref()
            .and_then(HtmlIFrameElement::content_window)
            && let Some(origin) = web_sys::window().and_then(|w| w.location().origin().ok())
        {
            let query = latest_query.peek().clone();
            let mode = latest_mode.peek().clone();
            let unchanged = match last_sent.peek().as_ref() {
                Some((last_query, last_mode)) => last_query == &query && last_mode == &mode,
                None => false,
            };
            if unchanged {
                return;
            }
            for data in [
                format!("ariadyne-embed-config:{query}"),
                format!("ariadyne-embed-mode:{mode}"),
            ] {
                let _ = child.post_message(&data.into(), &origin);
            }
            last_sent.set(Some((query, mode)));
        }
    });
    let receive = use_callback(move |msg: String| {
        if msg == "ariadyne-embed-ready" {
            last_sent.set(None);
            if let Some(mut ready) = notify_primary
                && !*ready.0.peek()
            {
                ready.0.set(true);
            }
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
    use_effect(use_reactive((&query, &mode), move |_| send.call(())));
    debug_assert!(
        request.widget.is_some() || !super::is_inline(&request.name),
        "inline example {} must not mount EmbedFrame",
        request.name
    );
    use_hook(|| {
        std::rc::Rc::new(if cfg!(target_arch = "wasm32") {
            listen(frame, receive)
        } else {
            None
        })
    });
    #[cfg(target_arch = "wasm32")]
    use_effect(move || {
        let mut guard = observer_guard;
        if !defer {
            return;
        }
        if activated() {
            guard.set(None);
            return;
        }
        if !ready_ctx.is_none_or(|ctx| *ctx.0.read()) {
            return;
        }
        if guard.read().is_some() {
            return;
        }
        let Some(target) = slot_el() else {
            return;
        };
        let closure =
            Closure::<dyn FnMut(web_sys::js_sys::Array, web_sys::IntersectionObserver)>::new(
                move |entries: web_sys::js_sys::Array, observer: web_sys::IntersectionObserver| {
                    let intersecting = entries.iter().any(|entry| {
                        entry
                            .dyn_into::<web_sys::IntersectionObserverEntry>()
                            .is_ok_and(|entry| entry.is_intersecting())
                    });
                    if intersecting {
                        observer.disconnect();
                        activate.call(false);
                    }
                },
            );
        let options = web_sys::IntersectionObserverInit::new();
        options.set_root_margin("80px 0px");
        options.set_threshold(&wasm_bindgen::JsValue::from_f64(0.01));
        if let Ok(observer) = web_sys::IntersectionObserver::new_with_options(
            closure.as_ref().unchecked_ref(),
            &options,
        ) {
            observer.observe(&target);
            guard.set(Some(ObserverGuard {
                observer,
                _closure: closure,
            }));
        }
    });
    if defer {
        let variant_label = humanize(&request.variant);
        let component_label = humanize(&request.name);
        let placeholder_label = variant_label.clone();
        let active_src = mounted_src().unwrap_or_else(|| initial_src.clone());
        rsx! {
            div {
                class: "docs-embed-slot",
                "data-embed-state": if activated() { "active" } else { "deferred" },
                "data-embed-name": "{request.name}",
                "data-embed-variant": "{request.variant}",
                "data-embed-compact": if request.compact { "true" } else { "false" },
                style: "min-height:{height}px",
                onmounted: move |event| {
                    slot_el.set(event.data().downcast::<web_sys::Element>().cloned());
                },
                if activated() {
                    iframe {
                        class: "docs-embed-frame",
                        title,
                        src: active_src,
                        "loading": "eager",
                        height: "{height}",
                        onmounted: move |event| {
                            let el = event
                                .data()
                                .downcast::<web_sys::Element>()
                                .cloned()
                                .and_then(|el| el.dyn_into::<HtmlIFrameElement>().ok());
                            if *focus_on_load.peek() {
                                if let Some(ref iframe_el) = el {
                                    let opts = web_sys::FocusOptions::new();
                                    opts.set_prevent_scroll(true);
                                    let _ = iframe_el.focus_with_options(&opts);
                                }
                                focus_on_load.set(false);
                            }
                            frame.set(el);
                            last_sent.set(None);
                            send.call(());
                        },
                        onload: move |_| {
                            last_sent.set(None);
                            send.call(());
                        },
                    }
                } else {
                    div { class: "docs-embed-placeholder",
                        span { class: "docs-embed-placeholder-label", "{placeholder_label}" }
                        span { class: "docs-embed-placeholder-note", "Interactive preview loads when scrolled into view" }
                        button {
                            r#type: "button",
                            class: "docs-embed-activate",
                            aria_label: "Load live {component_label} ({variant_label}) preview",
                            onclick: move |_| activate.call(true),
                            "Load preview"
                        }
                    }
                }
            }
        }
    } else {
        rsx! {
            iframe {
                class:"docs-embed-frame",title,src,
                "loading": if lazy {"lazy"} else {"eager"},
                height:"{height}",
                onmounted:move |event|{
                    frame.set(event.data().downcast::<web_sys::Element>().cloned().and_then(|el|el.dyn_into().ok()));
                    last_sent.set(None);
                    send.call(());
                },
                onload:move |_|{
                    last_sent.set(None);
                    if let Some(mut ready) = notify_primary
                        && !*ready.0.peek()
                    {
                        ready.0.set(true);
                    }
                    send.call(());
                },
            }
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
