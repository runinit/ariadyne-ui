//! Standalone live specimens for the documentation site.
mod config;
mod examples;
mod routing;
#[cfg(test)]
mod tests;

use ariadyne_ui::{
    AriadyneStyles,
    ui::{AppearanceProvider, ScrollbarProvider, TooltipProvider},
};
use config::EmbedConfig;
use dioxus::prelude::*;

// D14: link the embed layout stylesheet in the generated static `<head>` so first paint and
// initial measurements see the real stage padding without a late layout shift.
#[used]
static EMBED_CSS: Asset = asset!(
    "/assets/embed.css",
    AssetOptions::css().with_static_head(true)
);

fn main() {
    if let Some(window) = web_sys::window() {
        let (cfg, mode) = initial();
        let stored = window
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item("cojeev-docs-theme").ok().flatten())
            .filter(|m| matches!(m.as_str(), "dark" | "light"));
        let dark = window
            .match_media("(prefers-color-scheme: dark)")
            .ok()
            .flatten()
            .is_some_and(|m| m.matches());
        set_mode(
            mode.or(stored)
                .as_deref()
                .unwrap_or(if dark { "dark" } else { "light" }),
        );
        set_widget(cfg.widget.as_deref());
    }
    dioxus::launch(EmbedApp);
}

fn initial() -> (EmbedConfig, Option<String>) {
    EmbedConfig::parse(
        &web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default(),
    )
}

fn set_mode(mode: &str) {
    if matches!(mode, "dark" | "light")
        && let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("lang", "en");
        let _ = root.set_attribute("data-mode", mode);
    }
}

fn set_widget(widget: Option<&str>) {
    if let Some(root) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
    {
        if let Some(w) = widget {
            let _ = root.set_attribute("data-widget", w);
        } else {
            let _ = root.remove_attribute("data-widget");
        }
    }
}

#[component]
fn EmbedApp() -> Element {
    let mut config = use_signal(|| initial().0);
    let update = use_callback(move |next: EmbedConfig| {
        if *config.peek() != next {
            config.set(next);
        }
    });
    let connection = use_hook(|| std::rc::Rc::new(connect(update)));
    use_effect(move || {
        let current = config.read();
        set_widget(current.widget.as_deref());
        measure();
    });
    let current = config();
    // Changing the curve can replace the entire SVG path template.
    let chart_variant = if current.name.ends_with("-chart") {
        current.variant.as_str()
    } else {
        ""
    };
    rsx! {
        AriadyneStyles {}
        AppearanceProvider {
            TooltipProvider {
                ScrollbarProvider { scrollbar_size: 4.0,
                    div {
                        id: "embed-stage",
                        "data-widget": current.widget.clone(),
                        "data-name": "{current.name}",
                        "data-variant": "{current.variant}",
                        "data-appearance": "{current.appearance}",
                        onmounted: move |_| {
                            if let (Some(c), Some(el)) = (connection.as_ref(), stage()) {
                                c.observer.observe(&el);
                                measure();
                            }
                        },
                        // A keyed child owns the demo hooks. Reset leaves the observer and frame intact.
                        for revision in [current.revision] {
                            Specimen { key: "{current.name}-{revision}-{chart_variant}", config: current.clone() }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Specimen(config: EmbedConfig) -> Element {
    rsx! {
        div { class: "embed-content", {examples::render(&config)} }
    }
}

fn send(message: &str) {
    if let Some(w) = web_sys::window()
        && let Ok(Some(parent)) = w.parent()
        && parent != w
        && let Ok(origin) = w.location().origin()
    {
        let _ = parent.post_message(&message.into(), &origin);
    }
}

fn stage() -> Option<web_sys::HtmlElement> {
    use wasm_bindgen::JsCast;
    web_sys::window()?
        .document()?
        .get_element_by_id("embed-stage")?
        .dyn_into()
        .ok()
}

fn measure() {
    if let Some(el) = stage() {
        send(&format!("ariadyne-embed-height:{}", el.offset_height()));
    }
}

use wasm_bindgen::{JsCast, closure::Closure};
struct Connection {
    window: web_sys::Window,
    listener: Closure<dyn Fn(web_sys::MessageEvent)>,
    observer: web_sys::ResizeObserver,
    _resize: Closure<dyn Fn()>,
}
impl Drop for Connection {
    fn drop(&mut self) {
        self.observer.disconnect();
        let _ = self
            .window
            .remove_event_listener_with_callback("message", self.listener.as_ref().unchecked_ref());
    }
}
fn connect(update: Callback<EmbedConfig>) -> Option<Connection> {
    let window = web_sys::window()?;
    let origin = window.location().origin().ok()?;
    let parent = window.parent().ok()??;
    let listener = Closure::wrap(Box::new(move |event: web_sys::MessageEvent| {
        if event.origin() != origin || event.source().as_ref() != Some(parent.unchecked_ref()) {
            return;
        }
        let Some(data) = event.data().as_string() else {
            return;
        };
        if let Some(query) = data.strip_prefix("ariadyne-embed-config:") {
            update.call(EmbedConfig::parse(query).0);
        } else if let Some(mode) = data.strip_prefix("ariadyne-embed-mode:") {
            set_mode(mode);
        }
    }) as Box<dyn Fn(_)>);
    let resize = Closure::wrap(Box::new(measure) as Box<dyn Fn()>);
    let observer = web_sys::ResizeObserver::new(resize.as_ref().unchecked_ref()).ok()?;
    window
        .add_event_listener_with_callback("message", listener.as_ref().unchecked_ref())
        .ok()?;
    send("ariadyne-embed-ready");
    Some(Connection {
        window,
        listener,
        observer,
        _resize: resize,
    })
}
