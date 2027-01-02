//! Standalone live specimens for the documentation site.
mod config;
mod examples;
mod routing;
#[cfg(test)]
mod tests;

use ariadyne_ui::{
    AriadyneStyles,
    motion::browser::frame,
    theme::{ThemeMode, ThemeStorage},
    ui::{AppearanceProvider, ScrollbarProvider, TooltipProvider},
};
use config::EmbedConfig;
use dioxus::prelude::*;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

// D14: link the embed layout stylesheet in the generated static `<head>` so first paint and
// initial measurements see the real stage padding without a late layout shift.
#[used]
static EMBED_CSS: Asset = asset!(
    "/assets/embed.css",
    AssetOptions::css().with_static_head(true)
);

#[derive(Clone, Debug, PartialEq)]
struct AppliedRequest {
    id: u32,
    route: u32,
    config: EmbedConfig,
}

fn initial_request_from(config: EmbedConfig) -> AppliedRequest {
    AppliedRequest {
        id: 0,
        route: 0,
        config,
    }
}

fn should_accept(current: &AppliedRequest, id: u32, route: u32) -> bool {
    id > current.id && route >= current.route
}

fn specimen_key(request: &AppliedRequest) -> String {
    format!(
        "{}-{}-{}",
        request.config.name, request.config.revision, request.route
    )
}

fn is_embedded() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.parent().ok().flatten().map(|p| p != w))
            .unwrap_or(false)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

fn main() {
    if let Some(window) = web_sys::window() {
        let embedded = is_embedded();
        set_embedded(embedded);
        let (cfg, mode) = initial();
        let stored = if embedded {
            None
        } else {
            window
                .local_storage()
                .ok()
                .flatten()
                .and_then(|s| s.get_item("cojeev-docs-theme").ok().flatten())
                .filter(|m| matches!(m.as_str(), "dark" | "light"))
        };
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

fn set_embedded(embedded: bool) {
    if embedded
        && let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
    {
        let _ = root.set_attribute("data-embedded", "true");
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
    // dx already linked the full bundle in the static head. Rendering the
    // stylesheet again after startup would append it after the embed layout
    // and resolve its fonts under /embed/. Keep the fallback for custom hosts.
    let static_bundle = use_hook(|| {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|doc| {
                doc.query_selector(r#"link[rel="stylesheet"][href*="/assets/ariadyne-"]"#)
                    .ok()
                    .flatten()
            })
            .is_some()
    });
    let embedded = use_hook(is_embedded);
    let custom_themes = use_hook(|| vec![config::workflow_custom_theme()]);
    let initial_url = use_hook(initial);
    let mut request = use_signal(|| initial_request_from(initial_url.0.clone()));
    let mut presentation = use_signal(|| None::<config::PreviewPresentation>);
    let mut url_mode = use_signal(|| initial_url.1.as_deref().and_then(ThemeMode::parse));
    let controlled_prefs = use_memo(move || presentation().map(|p| p.to_preferences()));
    let controlled_mode = use_memo(move || presentation().map(|p| p.mode).or_else(&*url_mode));
    let controlled_density = use_memo(move || presentation().map(|p| p.density));
    let controlled_motion = use_memo(move || presentation().map(|p| p.motion));
    let update = use_callback(move |(id, route, config, mode): config::Request| {
        let accepted = {
            let current = request.peek();
            should_accept(&current, id, route)
        };
        if !accepted {
            return;
        }
        set_mode(&mode);
        if let Some(parsed_mode) = ThemeMode::parse(&mode) {
            url_mode.set(Some(parsed_mode));
            if presentation
                .peek()
                .as_ref()
                .is_some_and(|p| p.mode != parsed_mode)
                && let Some(ref mut p) = *presentation.write()
            {
                p.mode = parsed_mode;
            }
        }
        request.set(AppliedRequest { id, route, config });
    });
    let on_presentation = use_callback(move |pres: config::PreviewPresentation| {
        set_mode(pres.mode.as_str());
        presentation.set(Some(pres));
    });
    let connection = use_hook(|| Rc::new(connect(update, on_presentation)));
    let effect_connection = Rc::clone(&connection);
    use_effect(move || {
        let current = request.read();
        set_widget(current.config.widget.as_deref());
        if current.id == 0 {
            return;
        }
        if let Some(el) = stage() {
            let dom_id = el
                .get_attribute("data-request")
                .and_then(|value| value.parse::<u32>().ok());
            if dom_id != Some(current.id) {
                return;
            }
            let height = el.offset_height().max(0) as u32;
            if let Some(c) = effect_connection.as_ref() {
                c.last_posted.set((current.id, height));
            }
            send(&config::mounted(current.id, height));
        }
    });
    let current = request.read();
    let current_density = presentation().map(|p| p.density).unwrap_or_default();
    let current_motion = presentation().map(|p| p.motion).unwrap_or_default();
    let key = specimen_key(&current);
    let storage = if embedded {
        ThemeStorage::None
    } else {
        ThemeStorage::BrowserLocal
    };
    rsx! {
        if !static_bundle { AriadyneStyles {} }
        AppearanceProvider {
            themes: custom_themes,
            storage,
            preferences: controlled_prefs,
            mode: controlled_mode,
            density: controlled_density,
            motion: controlled_motion,
            TooltipProvider {
                ScrollbarProvider { scrollbar_size: 4.0,
                    div {
                        id: "embed-stage",
                        "data-request": "{current.id}",
                        "data-widget": current.config.widget.clone(),
                        "data-name": "{current.config.name}",
                        "data-variant": "{current.config.variant}",
                        "data-appearance": "{current.config.appearance}",
                        "data-density": current_density.as_str(),
                        "data-motion-policy": current_motion.as_str(),
                        "data-flow": current_motion.data_flow_attr(),
                        "data-motion": current_motion.data_motion_attr(),
                        onmounted: move |_| {
                            if let (Some(c), Some(el)) = (connection.as_ref(), stage()) {
                                c.observer.observe(&el);
                            }
                        },
                        // A keyed child owns the demo hooks. Route generation rekeys fast ABA;
                        // request edits that keep name/revision keep state alive.
                        for key in [key] {
                            Specimen {
                                key: "{key}",
                                config: current.config.clone(),
                            }
                        }
                    }
                }
            }
        }
    }
}

// The renderer can retain the most recently detached subtree until its node
// IDs are reused. Release its canvas backing stores when the demo leaves.
struct DemoRoot(web_sys::Element);

impl Drop for DemoRoot {
    fn drop(&mut self) {
        let Ok(canvases) = self.0.query_selector_all("canvas") else {
            return;
        };
        for i in 0..canvases.length() {
            if let Some(canvas) = canvases
                .item(i)
                .and_then(|node| node.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            {
                canvas.set_width(1);
                canvas.set_height(1);
            }
        }
    }
}

#[component]
fn Specimen(config: EmbedConfig) -> Element {
    let mut root = use_hook(|| CopyValue::new(None::<DemoRoot>));
    rsx! {
        div {
            class: "embed-content",
            onmounted: move |event| {
                root.set(event.data().downcast::<web_sys::Element>().cloned().map(DemoRoot));
            },
            {examples::render(&config)}
        }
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

fn measure(last_posted: &Cell<(u32, u32)>) {
    if let Some(el) = stage()
        && let Some(id) = el
            .get_attribute("data-request")
            .and_then(|value| value.parse::<u32>().ok())
        && id != 0
    {
        let height = el.offset_height().max(0) as u32;
        if height == 0 || last_posted.get() == (id, height) {
            return;
        }
        last_posted.set((id, height));
        send(&config::resize(id, height));
    }
}

use wasm_bindgen::{JsCast, closure::Closure};
struct Connection {
    window: web_sys::Window,
    listener: Closure<dyn Fn(web_sys::MessageEvent)>,
    observer: web_sys::ResizeObserver,
    _resize: Closure<dyn Fn()>,
    last_posted: Rc<Cell<(u32, u32)>>,
    pending_resize: Rc<RefCell<Option<frame::OnceHandle>>>,
}
impl Drop for Connection {
    fn drop(&mut self) {
        self.observer.disconnect();
        if let Ok(mut pending) = self.pending_resize.try_borrow_mut() {
            pending.take();
        }
        let _ = self
            .window
            .remove_event_listener_with_callback("message", self.listener.as_ref().unchecked_ref());
    }
}
fn connect(
    update: Callback<config::Request>,
    on_presentation: Callback<config::PreviewPresentation>,
) -> Option<Connection> {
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
        if let Some(parsed) = config::parse_config(&data) {
            update.call(parsed);
        } else if let Some(pres) = config::parse_presentation(&data) {
            on_presentation.call(pres);
        }
    }) as Box<dyn Fn(_)>);
    let last_posted = Rc::new(Cell::new((0u32, 0u32)));
    let pending_resize: Rc<RefCell<Option<frame::OnceHandle>>> = Rc::new(RefCell::new(None));
    let resize_last = Rc::clone(&last_posted);
    let resize_pending = Rc::clone(&pending_resize);
    let resize = Closure::wrap(Box::new(move || {
        if resize_pending.try_borrow().is_ok_and(|slot| slot.is_some()) {
            return;
        }
        let last = Rc::clone(&resize_last);
        let pending_weak = Rc::downgrade(&resize_pending);
        let handle = frame::once(move |_| {
            if let Some(pending) = pending_weak.upgrade()
                && let Ok(mut slot) = pending.try_borrow_mut()
            {
                slot.take();
            }
            measure(&last);
        });
        if let Ok(mut slot) = resize_pending.try_borrow_mut() {
            *slot = Some(handle);
        }
    }) as Box<dyn Fn()>);
    let observer = web_sys::ResizeObserver::new(resize.as_ref().unchecked_ref()).ok()?;
    window
        .add_event_listener_with_callback("message", listener.as_ref().unchecked_ref())
        .ok()?;
    send(config::LISTENING);
    Some(Connection {
        window,
        listener,
        observer,
        _resize: resize,
        last_posted,
        pending_resize,
    })
}
