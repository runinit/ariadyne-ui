//! Keep each browser context alive while the workbench changes.
#[path = "../../../docs-embed/src/config.rs"]
#[allow(dead_code)] // The host only needs the encoding half of the protocol.
mod config;
use crate::preview::{PrimaryEmbedReady, StageDensity, StageMode};
use ariadyne_ui::{
    hooks::set_if_changed,
    theme::{Density, MotionPolicy, ThemeMode},
};
pub(crate) use config::{EmbedConfig, workflow_custom_theme};
use dioxus::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlIFrameElement, MessageEvent, Window};

pub(crate) fn initial_embed_height(
    name: &str,
    variant: Option<&str>,
    widget: Option<&str>,
    compact: bool,
    overlay: bool,
) -> u32 {
    match widget {
        Some("shape-playground") => 760,
        Some("hero-assembly") => 520,
        Some("workflow-dashboard-chart") => 340,
        _ if name == "organism-assembly" => {
            if compact {
                match variant {
                    Some("profile") => 602,
                    Some("side-panel") => 674,
                    Some("dock") => 508,
                    Some("chat") => 676,
                    Some("focus") => 596,
                    Some("invite") => 686,
                    _ => 580,
                }
            } else {
                574
            }
        }
        _ if name == "organism-composition" => {
            if compact {
                match variant {
                    Some("profile") => 502,
                    Some("side-panel") => 574,
                    Some("dock") => 310,
                    Some("chat") => 576,
                    Some("focus") => 496,
                    Some("invite") => 586,
                    Some("dashboard") => 574,
                    _ => 500,
                }
            } else {
                502
            }
        }
        _ if compact && name == "radar-chart" => match variant {
            Some("ledger") => 675,
            _ => 695,
        },
        _ if compact && name.ends_with("chart") => match variant {
            Some("ledger") => 654,
            _ => 674,
        },
        _ if compact => 180,
        _ if name == "agent-chat" => 520,
        _ if name == "table" => 500,
        _ if name == "activity-feed" => 480,
        _ if name == "calendar" => 480,
        _ if name == "avatar" => 460,
        _ if name == "tree" => 440,
        _ if name == "item" => 440,
        _ if name == "milestone-path" => 420,
        _ if name == "chart" => 420,
        _ if name == "chart-tooltip" => 400,
        _ if name == "agent-state" => 380,
        _ if name == "toast" => 380,
        _ if name == "toggle" => 380,
        _ if name == "select" => 380,
        _ if name == "tooltip" => 360,
        _ if overlay => 360,
        _ if name.ends_with("chart") => 360,
        _ => 240,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum FocusTransferMode {
    #[default]
    None,
    Explicit,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    AutoIfStillOwned,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn activation_focus_mode(explicit: bool, slot_owned_focus: bool) -> FocusTransferMode {
    if explicit {
        FocusTransferMode::Explicit
    } else if slot_owned_focus {
        FocusTransferMode::AutoIfStillOwned
    } else {
        FocusTransferMode::None
    }
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn should_transfer_focus_on_mount(
    mode: FocusTransferMode,
    active_dropped_to_root: bool,
    active_inside_slot: bool,
) -> bool {
    match mode {
        FocusTransferMode::None => false,
        FocusTransferMode::Explicit => true,
        FocusTransferMode::AutoIfStillOwned => active_dropped_to_root || active_inside_slot,
    }
}

#[cfg(target_arch = "wasm32")]
fn element_inside_slot(slot: &web_sys::Element, active: &web_sys::Element) -> bool {
    let slot_js: &wasm_bindgen::JsValue = slot.as_ref();
    active
        .closest(".docs-embed-slot")
        .ok()
        .flatten()
        .is_some_and(|closest| {
            let closest_js: &wasm_bindgen::JsValue = closest.as_ref();
            closest_js == slot_js
        })
}

#[cfg(target_arch = "wasm32")]
fn active_dropped_to_root(doc: &web_sys::Document, active: Option<&web_sys::Element>) -> bool {
    let Some(active) = active else {
        return true;
    };
    let active_js: &wasm_bindgen::JsValue = active.as_ref();
    if let Some(body) = doc.body() {
        let body_js: &wasm_bindgen::JsValue = body.as_ref();
        if active_js == body_js {
            return true;
        }
    }
    if let Some(root) = doc.document_element() {
        let root_js: &wasm_bindgen::JsValue = root.as_ref();
        if active_js == root_js {
            return true;
        }
    }
    false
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

#[derive(Clone, Copy, Default, Debug)]
struct Handoff {
    id: u32,
    route: u32,
    displayed_route: Option<u32>,
    ready: bool,
    recoveries: u32,
    remount_key: u32,
}

impl Handoff {
    fn advance(&mut self, changed_route: bool) {
        self.id += 1;
        if changed_route {
            self.route += 1;
            self.recoveries = 0;
        }
        self.ready = false;
    }

    fn reply(&mut self, id: u32, mounted: bool) -> bool {
        if id != self.id || (!mounted && !self.ready) {
            return false;
        }
        self.displayed_route = Some(self.route);
        self.ready = true;
        self.recoveries = 0;
        true
    }

    fn pending(&self, id: u32) -> bool {
        self.displayed_route.is_some() && self.id == id && !self.ready && self.recoveries == 0
    }
}

// The owning scope drops the timer on unmount. Replacing it cancels a superseded request.
struct Deadline(Window, i32, #[allow(dead_code)] Closure<dyn FnMut()>);

impl Drop for Deadline {
    fn drop(&mut self) {
        self.0.clear_timeout_with_handle(self.1);
    }
}

fn deadline(id: u32, recover: Callback<u32>) -> Option<Deadline> {
    let window = web_sys::window()?;
    let callback = Closure::wrap(Box::new(move || recover.call(id)) as Box<dyn FnMut()>);
    let handle = window
        .set_timeout_with_callback_and_timeout_and_arguments_0(
            callback.as_ref().unchecked_ref(),
            4000,
        )
        .ok()?;
    Some(Deadline(window, handle, callback))
}

#[component]
pub(super) fn EmbedFrame(
    request: EmbedConfig,
    #[props(default)] lazy: bool,
    #[props(default)] defer: bool,
    #[props(default)] parked: bool,
) -> Element {
    let theme_ctx = ariadyne_ui::theme::use_theme();
    let stage_mode_override = try_consume_context::<StageMode>()
        .map(|stage| (stage.0)())
        .and_then(|m| ThemeMode::parse(&m));
    let effective_mode = stage_mode_override
        .or_else(|| theme_ctx.map(|ctx| (ctx.mode)()))
        .unwrap_or(ThemeMode::Light);
    let stage_density_override = try_consume_context::<StageDensity>().map(|stage| (stage.0)());
    let effective_density = stage_density_override.unwrap_or_else(|| {
        theme_ctx
            .map(|ctx| (ctx.density)())
            .unwrap_or(Density::Standard)
    });
    let effective_motion = theme_ctx
        .map(|ctx| (ctx.motion)())
        .unwrap_or(MotionPolicy::Inherit);
    let prefs = theme_ctx.map(|ctx| (ctx.preferences)()).unwrap_or_default();
    let presentation = config::PreviewPresentation {
        version: config::PRESENTATION_VERSION,
        mode: effective_mode,
        light_variant: prefs.light_variant,
        dark_variant: prefs.dark_variant,
        contrast: if prefs.contrast.is_finite() {
            prefs.contrast.clamp(0.0, 100.0)
        } else {
            60.0
        },
        density: effective_density,
        motion: effective_motion,
    };
    let mode = effective_mode.as_str();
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
    let mut src = use_signal({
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
    let overlay = crate::inventory::find_entry(&request.name).is_some_and(|e| e.phase == 3)
        && !super::is_inline(&request.name);
    let max_h = if is_shape_studio {
        2400
    } else if is_hero_assembly {
        760
    } else if request.name == "adjuster" {
        3400
    } else if request.name == "appearance" {
        1800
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
    let initial_height = initial_embed_height(
        &request.name,
        Some(request.variant.as_str()),
        request.widget.as_deref(),
        request.compact,
        overlay,
    );
    let mut height = use_signal(|| initial_height);
    let mut latest_query = use_hook(|| CopyValue::new(query.clone()));
    let mut latest_mode = use_hook(|| CopyValue::new(mode.to_string()));
    let mut latest_name = use_hook(|| CopyValue::new(request.name.clone()));
    let mut latest_presentation = use_hook(|| CopyValue::new(presentation.clone()));
    // Start at id=1 without a cold-boot render mutation so docs-embed answers with MOUNTED(1, h).
    let mut handoff = use_signal(|| Handoff {
        id: 1,
        ..Handoff::default()
    });
    let mut timer = use_hook(|| CopyValue::new(None::<Deadline>));
    let mut activated = use_signal(|| hash_match);
    let mut focus_on_load = use_signal(|| FocusTransferMode::None);
    let mut mounted_src = use_signal(|| hash_match.then(|| initial_src.clone()));
    let mut slot_el = use_signal(|| None::<web_sys::Element>);
    let mut pending_listening = use_hook(|| CopyValue::new(Vec::<wasm_bindgen::JsValue>::new()));
    #[cfg(target_arch = "wasm32")]
    let observer_guard = use_hook(|| CopyValue::new(None::<ObserverGuard>));
    let notify_primary = if !defer && !request.compact && request.widget.is_none() {
        ready_ctx
    } else {
        None
    };
    if !parked && *latest_query.read() != query {
        let changed_route = *latest_name.read() != request.name;
        latest_name.set(request.name.clone());
        latest_query.set(query.clone());
        latest_mode.set(mode.to_string());
        latest_presentation.set(presentation.clone());
        handoff.write().advance(changed_route);
        timer.set(None);
        if changed_route {
            height.set(initial_height);
        }
        if let Some(ready) = notify_primary {
            set_if_changed(ready.0, false);
        }
    } else if *latest_presentation.read() != presentation {
        // Presentation edits (mode, palette, contrast) travel over a separate message
        // so live demos never advance handoff, lose readiness, or remount.
        latest_presentation.set(presentation.clone());
        latest_mode.set(mode.to_string());
    }
    let current = handoff();
    let id = current.id;
    let activate = use_callback({
        let prefix = prefix.clone();
        move |mode: FocusTransferMode| {
            match mode {
                FocusTransferMode::Explicit => focus_on_load.set(FocusTransferMode::Explicit),
                FocusTransferMode::AutoIfStillOwned => {
                    if *focus_on_load.peek() == FocusTransferMode::None {
                        focus_on_load.set(FocusTransferMode::AutoIfStillOwned);
                    }
                }
                FocusTransferMode::None => {}
            }
            if mounted_src.peek().is_none() {
                let query = latest_query.read().clone();
                let mode = latest_mode.read().clone();
                mounted_src.set(Some(format!("{prefix}/embed/?{query}&mode={mode}")));
            }
            if !*activated.peek() {
                activated.set(true);
            }
        }
    });
    // A document announces its listener after installing it. A slow startup
    // should receive only the latest state, never the intervening routes.
    let mut listening = use_hook(|| CopyValue::new(false));
    let send = use_callback(move |()| {
        if *listening.read()
            && let Some(child) = frame
                .peek()
                .as_ref()
                .and_then(HtmlIFrameElement::content_window)
            && let Some(origin) = web_sys::window().and_then(|w| w.location().origin().ok())
        {
            let state = *handoff.peek();
            let data = config::configure(
                state.id,
                state.route,
                &latest_query.read(),
                &latest_mode.read(),
            );
            let _ = child.post_message(&data.into(), &origin);
        }
    });
    let send_presentation = use_callback(move |pres: config::PreviewPresentation| {
        if *listening.read()
            && let Some(child) = frame
                .peek()
                .as_ref()
                .and_then(HtmlIFrameElement::content_window)
            && let Some(origin) = web_sys::window().and_then(|w| w.location().origin().ok())
        {
            let data = config::encode_presentation(&pres);
            let _ = child.post_message(&data.into(), &origin);
        }
    });
    let receive = use_callback(move |msg: String| {
        if msg == config::LISTENING {
            listening.set(true);
            send.call(());
            let pres = latest_presentation.read().clone();
            send_presentation.call(pres);
            return;
        }
        let Some((reply_id, px, mounted)) = config::parse_reply(&msg) else {
            return;
        };
        let mut state = *handoff.peek();
        if !state.reply(reply_id, mounted) {
            return;
        }
        if px > 0 {
            let next = px.clamp(if overlay { 360 } else { 160 }, max_h);
            if next != *height.peek() {
                height.set(next);
            }
        }
        if mounted && !handoff.peek().ready {
            timer.set(None);
            handoff.set(state);
            if let Some(ready) = notify_primary {
                set_if_changed(ready.0, true);
            }
        } else if state.recoveries != handoff.peek().recoveries {
            handoff.write().recoveries = state.recoveries;
        }
    });
    let on_frame_mounted = use_callback(move |el: Option<HtmlIFrameElement>| {
        let matched_early = el
            .as_ref()
            .and_then(HtmlIFrameElement::content_window)
            .is_some_and(|child| {
                let child_js: &wasm_bindgen::JsValue = child.unchecked_ref();
                let mut pending = pending_listening.write();
                if let Some(pos) = pending.iter().position(|src| src == child_js) {
                    pending.swap_remove(pos);
                    true
                } else {
                    false
                }
            });
        frame.set(el);
        if matched_early {
            listening.set(true);
            send.call(());
            let pres = latest_presentation.read().clone();
            send_presentation.call(pres);
        } else if *listening.read() && !handoff.peek().ready {
            send.call(());
        }
    });
    let recover = use_callback({
        let prefix = prefix.clone();
        move |expired| {
            if handoff.peek().pending(expired) {
                listening.set(false);
                pending_listening.write().clear();
                frame.set(None);
                let query = latest_query.read().clone();
                let mode = latest_mode.read().clone();
                src.set(format!("{prefix}/embed/?{query}&mode={mode}"));
                height.set(initial_height);
                let mut state = handoff.write();
                state.recoveries += 1;
                state.remount_key += 1;
            }
        }
    });
    use_effect(use_reactive((&id, &parked), move |(id, is_parked)| {
        if is_parked {
            timer.set(None);
            return;
        }
        if !handoff.peek().ready {
            send.call(());
        } else if let Some(ready) = notify_primary {
            set_if_changed(ready.0, true);
        }
        if notify_primary.is_some() && handoff.peek().pending(id) {
            timer.set(deadline(id, recover));
        }
    }));
    use_effect(use_reactive((&presentation,), move |(pres,)| {
        send_presentation.call(pres);
    }));
    debug_assert!(
        request.widget.is_some() || !super::is_inline(&request.name),
        "inline example {} must not mount EmbedFrame",
        request.name
    );
    use_hook(|| {
        std::rc::Rc::new(if cfg!(target_arch = "wasm32") {
            listen(frame, pending_listening, receive)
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
        let slot_target = target.clone();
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
                        // Check focus ownership synchronously against the captured DOM node before
                        // activation removes the placeholder button (no raw-closure signal reads).
                        let slot_owned_focus = web_sys::window()
                            .and_then(|w| w.document())
                            .and_then(|doc| doc.active_element())
                            .is_some_and(|active| element_inside_slot(&slot_target, &active));
                        activate.call(activation_focus_mode(false, slot_owned_focus));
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
        let active_variant = if !request.variant.is_empty() && request.variant != "default" {
            request.variant.as_str()
        } else if !request.appearance.is_empty() && request.appearance != "default" {
            request.appearance.as_str()
        } else if !request.secondary.is_empty() && request.secondary != "default" {
            request.secondary.as_str()
        } else {
            request.variant.as_str()
        };
        let variant_label = humanize(active_variant);
        let component_label = humanize(&request.name);
        let placeholder_label = variant_label.clone();
        let active_src = mounted_src().unwrap_or_else(|| initial_src.clone());
        rsx! {
            div {
                class: "docs-embed-slot",
                "data-embed-state": if activated() { "active" } else { "deferred" },
                "data-embed-name": "{request.name}",
                "data-embed-variant": "{active_variant}",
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
                            let mode = *focus_on_load.peek();
                            focus_on_load.set(FocusTransferMode::None);
                            #[cfg(target_arch = "wasm32")]
                            if mode != FocusTransferMode::None {
                                let (dropped_to_root, inside_slot) = web_sys::window()
                                    .and_then(|w| w.document())
                                    .map(|doc| {
                                        let active = doc.active_element();
                                        let dropped = active_dropped_to_root(&doc, active.as_ref());
                                        let inside = active
                                            .as_ref()
                                            .zip(slot_el.peek().as_ref())
                                            .is_some_and(|(active, slot)| {
                                                element_inside_slot(slot, active)
                                            });
                                        (dropped, inside)
                                    })
                                    .unwrap_or((false, false));
                                if should_transfer_focus_on_mount(
                                    mode,
                                    dropped_to_root,
                                    inside_slot,
                                ) && let Some(ref iframe_el) = el
                                {
                                    let opts = web_sys::FocusOptions::new();
                                    opts.set_prevent_scroll(true);
                                    let _ = iframe_el.focus_with_options(&opts);
                                }
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            let _ = mode;
                            on_frame_mounted.call(el);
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
                            onclick: move |_| activate.call(FocusTransferMode::Explicit),
                            "Load preview"
                        }
                    }
                }
            }
        }
    } else {
        let primary = notify_primary.is_some();
        let show_primary_attrs = primary && !parked;
        let ready = current.ready;
        let hide = show_primary_attrs
            && current.route != 0
            && current.displayed_route != Some(current.route);
        rsx! {
            for generation in [current.remount_key] {
                iframe {
                    key: "{generation}",
                    class: "docs-embed-frame",
                    title: title.clone(),
                    src: src(),
                    "loading": if lazy { "lazy" } else { "eager" },
                    height: "{height}",
                    "data-request": show_primary_attrs.then_some(id),
                    "data-ready": show_primary_attrs.then_some(if ready { "true" } else { "false" }),
                    "data-recoveries": show_primary_attrs.then_some(current.recoveries),
                    visibility: hide.then_some("hidden"),
                    onmounted: move |event| {
                        let el = event
                            .data()
                            .downcast::<web_sys::Element>()
                            .cloned()
                            .and_then(|el| el.dyn_into().ok());
                        on_frame_mounted.call(el);
                    },
                }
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
fn listen(
    frame: Signal<Option<HtmlIFrameElement>>,
    pending_listening: CopyValue<Vec<wasm_bindgen::JsValue>>,
    receive: Callback<String>,
) -> Option<Listener> {
    let window = web_sys::window()?;
    let origin = window.location().origin().ok()?;
    let handler = Closure::wrap(Box::new(move |event: MessageEvent| {
        if event.origin() != origin {
            return;
        }
        let Some(data) = event.data().as_string() else {
            return;
        };
        if let Some(child) = frame
            .peek()
            .as_ref()
            .and_then(HtmlIFrameElement::content_window)
        {
            if event.source().as_ref() == Some(child.unchecked_ref()) {
                receive.call(data);
            }
        } else if data == config::LISTENING
            && let Some(source) = event.source()
        {
            let source_js: &wasm_bindgen::JsValue = source.unchecked_ref();
            let mut pending_listening = pending_listening;
            let mut pending = pending_listening.write();
            if !pending.iter().any(|existing| existing == source_js) {
                pending.push(source_js.clone());
            }
        }
    }) as Box<dyn Fn(_)>);
    window
        .add_event_listener_with_callback("message", handler.as_ref().unchecked_ref())
        .ok()?;
    Some(Listener(window, handler))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_and_fast_return_reject_old_mounts_and_early_sizes() {
        let mut state = Handoff::default();
        state.advance(false);
        assert_eq!((state.id, state.route), (1, 0));
        assert!(!state.pending(1));
        assert!(state.reply(1, true));
        state.advance(false);
        assert_eq!((state.id, state.route), (2, 0));
        assert_eq!(state.displayed_route, Some(0));
        state.advance(true);
        state.advance(true);
        assert_eq!((state.id, state.route), (4, 2));
        assert!(!state.reply(1, true));
        assert!(!state.reply(3, true));
        assert!(!state.reply(4, false));
        assert!(!state.ready);
        assert!(state.reply(4, true));
        assert_eq!(state.displayed_route, Some(2));
        assert!(!state.reply(3, false));
        assert!(state.reply(4, false));
    }

    #[test]
    fn only_current_unacknowledged_warm_requests_can_recover_once() {
        let mut state = Handoff::default();
        state.advance(false);
        state.advance(true);
        assert!(!state.pending(2));
        assert!(state.reply(2, true));
        state.advance(true);
        assert!(state.pending(3));
        assert!(state.reply(3, true));
        assert!(!state.pending(3));
        state.advance(true);
        assert!(!state.pending(3));
        assert!(state.pending(4));
        state.recoveries += 1;
        assert!(!state.pending(4));
    }

    #[test]
    fn recoveries_reset_on_reply_or_route_change_without_resetting_remount_key() {
        let mut state = Handoff {
            id: 1,
            remount_key: 1,
            recoveries: 1,
            ..Handoff::default()
        };
        assert!(state.reply(1, true));
        assert_eq!(state.recoveries, 0);
        assert_eq!(state.remount_key, 1);

        state.recoveries = 1;
        state.advance(true);
        assert_eq!(state.recoveries, 0);
        assert_eq!(state.remount_key, 1);
    }

    #[test]
    fn activation_focus_mode_tracks_explicit_and_owned_auto_activation() {
        assert_eq!(
            activation_focus_mode(true, false),
            FocusTransferMode::Explicit
        );
        assert_eq!(
            activation_focus_mode(true, true),
            FocusTransferMode::Explicit
        );
        assert_eq!(
            activation_focus_mode(false, true),
            FocusTransferMode::AutoIfStillOwned
        );
        assert_eq!(activation_focus_mode(false, false), FocusTransferMode::None);
    }

    #[test]
    fn should_transfer_focus_on_mount_respects_mode_and_live_focus() {
        for (dropped, inside) in [(false, false), (true, false), (false, true), (true, true)] {
            assert!(!should_transfer_focus_on_mount(
                FocusTransferMode::None,
                dropped,
                inside
            ));
            assert!(should_transfer_focus_on_mount(
                FocusTransferMode::Explicit,
                dropped,
                inside
            ));
        }

        assert!(!should_transfer_focus_on_mount(
            FocusTransferMode::AutoIfStillOwned,
            false,
            false
        ));
        assert!(should_transfer_focus_on_mount(
            FocusTransferMode::AutoIfStillOwned,
            true,
            false
        ));
        assert!(should_transfer_focus_on_mount(
            FocusTransferMode::AutoIfStillOwned,
            false,
            true
        ));
        assert!(should_transfer_focus_on_mount(
            FocusTransferMode::AutoIfStillOwned,
            true,
            true
        ));
    }
}
