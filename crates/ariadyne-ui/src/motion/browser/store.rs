//! The page's motion settings: kept in `localStorage`, shown on the document element.

use super::dom::{self, ElementExt, Listener, StyleExt};
use crate::motion::settings::{
    FLOW_KEY, FlowVariant, Host, MORPH_KEY, MOTION_KEY, Settings, Store,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, Storage, StorageEvent};

pub(crate) struct Page {
    announcing: Cell<bool>,
}

pub(crate) fn storage() -> Option<Storage> {
    if !crate::motion::BROWSER {
        return None;
    }
    dom::window()?.local_storage().ok()?
}

impl Host for Page {
    fn read(&self, key: &str) -> Option<String> {
        storage()?.get_item(key).ok()?
    }
    // Controls stay live when storage is full or blocked; the choice is just not kept.
    fn write(&self, key: &str, value: &str) {
        let _ = storage().map(|s| s.set_item(key, value));
    }
    fn remove(&self, key: &str) {
        let _ = storage().map(|s| s.remove_item(key));
    }
    fn announce(&self, event: &str) {
        self.announcing.set(true);
        if let (Some(window), Ok(event)) = (dom::window(), Event::new(event)) {
            let _ = window.dispatch_event(&event);
        }
        self.announcing.set(false);
    }
    fn apply(&self, settings: &Settings) {
        apply(settings);
    }
}

struct Shared {
    store: Store<Page>,
    _listeners: Vec<Listener>,
}

thread_local! {
    static SHARED: Shared = {
        let reload = || SHARED.with(|shared| shared.store.reload());
        // Another script on the page, such as upstream's own settings panel, may write the same keys.
        let external = move |_: Event| {
            if !SHARED.with(|shared| shared.store.host.announcing.get()) {
                reload();
            }
        };
        let listeners = dom::window().map(|window| vec![
            dom::listen(&window, "storage", move |event: StorageEvent| {
                if event.key().is_none_or(|key| [MOTION_KEY, MORPH_KEY, FLOW_KEY].contains(&key.as_str())) {
                    reload();
                }
            }),
            dom::listen(&window, "v-motion-change", external),
            dom::listen(&window, "v-flow", external),
        ]);
        Shared { store: Store::new(Page { announcing: Cell::new(false) }), _listeners: listeners.unwrap_or_default() }
    };
}

/// Runs `f` with the page's settings store.
pub(crate) fn with<R>(f: impl FnOnce(&Store<Page>) -> R) -> R {
    SHARED.with(|shared| f(&shared.store))
}

pub(crate) fn settings() -> Rc<Settings> {
    with(Store::snapshot)
}

/// Calls the listener on every change until dropped.
pub(crate) struct Subscription(u64);

pub(crate) fn subscribe(listener: impl Fn() + 'static) -> Subscription {
    Subscription(with(|store| store.subscribe(listener)))
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let _ = SHARED.try_with(|shared| shared.store.unsubscribe(self.0));
    }
}

thread_local! {
    static ROOT_TOKENS: RefCell<Vec<(&'static str, f64)>> = const { RefCell::new(Vec::new()) };
}

/// Clears cached root duration tokens (e.g. when settings or stylesheets update).
pub(crate) fn clear_root_token_cache() {
    ROOT_TOKENS.with(|cache| cache.borrow_mut().clear());
}

/// A cached duration token in milliseconds, read once from `document.documentElement`.
pub(crate) fn root_token_ms(name: &'static str, fallback: f64) -> f64 {
    if let Some(cached) = ROOT_TOKENS.with(|cache| {
        cache
            .borrow()
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| *v)
    }) {
        return cached;
    }
    let value = dom::root().map_or(fallback, |root| token_ms(&root, name, fallback));
    ROOT_TOKENS.with(|cache| {
        let mut entries = cache.borrow_mut();
        if let Some((_, slot)) = entries.iter_mut().find(|(k, _)| *k == name) {
            *slot = value;
        } else {
            entries.push((name, value));
        }
    });
    value
}

/// A duration token in milliseconds, read from `element`.
pub(crate) fn token_ms(element: &Element, name: &str, fallback: f64) -> f64 {
    let value = element.computed(name);
    let value = value.trim();
    let (number, scale) = match value.strip_suffix("ms") {
        Some(number) => (number, 1.0),
        None => (value.strip_suffix('s').unwrap_or(value), 1000.0),
    };
    number.parse::<f64>().map_or(fallback, |v| v * scale)
}

/// Writes the travelling surface's character where the stylesheet reads it. Unchanged values are
/// not written, because every write wakes the observers on the document element.
pub(crate) fn apply(settings: &Settings) {
    clear_root_token_cache();
    let Some(root) = dom::root() else { return };
    let flow = &settings.flow;
    let variant = if settings.is_quiet() {
        FlowVariant::Off
    } else {
        flow.variant
    };
    let character = variant.character();
    let (ease, duration) = if variant == FlowVariant::Off {
        (character.ease.to_string(), 0.0)
    } else {
        let token = root.computed(&format!("--e-flow-{}", variant.as_str()));
        let ease = if token.trim().is_empty() {
            character.ease
        } else {
            token.trim()
        };
        (
            ease.to_string(),
            token_ms(
                &root,
                &format!("--t-flow-{}", variant.as_str()),
                character.duration * 1000.0,
            ),
        )
    };
    for (name, value) in [
        ("data-flow", variant.as_str()),
        ("data-flow-hover", if flow.hover { "on" } else { "off" }),
    ] {
        if root.get_attribute(name).as_deref() != Some(value) {
            root.attr(name, value);
        }
    }
    for (name, value) in [
        ("--flow-speed", flow.speed.to_string()),
        ("--flow-intensity", flow.intensity.to_string()),
        ("--flow-hover", flow.hover_strength.to_string()),
        ("--flow-ease", ease),
        (
            "--flow-dur",
            format!("{:.3}s", duration / 1000.0 / flow.speed),
        ),
        ("--flow-land", character.land.to_string()),
        ("--flow-glow", character.glow.to_string()),
    ] {
        if root.unchecked_ref::<web_sys::HtmlElement>().inline(name) != value {
            root.style_to(name, &value);
        }
    }
}
