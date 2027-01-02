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

#[doc(hidden)]
#[allow(missing_docs)]
pub struct Page {
    announcing: Cell<bool>,
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn storage() -> Option<Storage> {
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
#[doc(hidden)]
#[allow(missing_docs)]
pub fn with<R>(f: impl FnOnce(&Store<Page>) -> R) -> R {
    SHARED.with(|shared| f(&shared.store))
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn settings() -> Rc<Settings> {
    with(Store::snapshot)
}

/// Calls the listener on every change until dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Subscription(u64);

#[doc(hidden)]
#[allow(missing_docs)]
pub fn subscribe(listener: impl Fn() + 'static) -> Subscription {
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
#[doc(hidden)]
#[allow(missing_docs)]
pub fn clear_root_token_cache() {
    ROOT_TOKENS.with(|cache| cache.borrow_mut().clear());
}

/// Parses a CSS duration token (`ms`, `s`, or unitless seconds) into finite non-negative
/// milliseconds.
#[must_use]
fn parse_duration_ms(raw: &str) -> Option<f64> {
    let value = raw.trim();
    if value.is_empty() {
        return None;
    }
    let (number, scale) = match value.strip_suffix("ms") {
        Some(number) => (number, 1.0),
        None => (value.strip_suffix('s').unwrap_or(value), 1000.0),
    };
    let parsed = number.parse::<f64>().ok()?;
    let ms = parsed * scale;
    (ms.is_finite() && ms >= 0.0).then_some(ms)
}

fn cached_root_token_ms(
    name: &'static str,
    fallback: f64,
    read: impl FnOnce(&str) -> Option<String>,
) -> f64 {
    if let Some(cached) = ROOT_TOKENS.with(|cache| {
        cache
            .borrow()
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| *v)
    }) {
        return cached;
    }
    let Some(value) = read(name).and_then(|raw| parse_duration_ms(&raw)) else {
        return fallback;
    };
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

/// A cached duration token in milliseconds, read once from `document.documentElement`.
///
/// Only parsed stylesheet values are cached; missing or unparseable values return `fallback`
/// without poisoning the cache if stylesheets finish loading later.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn root_token_ms(name: &'static str, fallback: f64) -> f64 {
    cached_root_token_ms(name, fallback, |token| {
        dom::root().map(|root| root.computed(token))
    })
}

/// A duration token in milliseconds, read from `element`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn token_ms(element: &Element, name: &str, fallback: f64) -> f64 {
    parse_duration_ms(&element.computed(name)).unwrap_or(fallback)
}

/// Writes the travelling surface's character where the stylesheet reads it. Unchanged values are
/// not written, because every write wakes the observers on the document element.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn apply(settings: &Settings) {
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
        let style = dom::computed_style(root.as_ref());
        let prop = |name: &str| {
            style
                .as_ref()
                .and_then(|s| s.get_property_value(name).ok())
                .unwrap_or_default()
        };
        let token = prop(&format!("--e-flow-{}", variant.as_str()));
        let ease = if token.trim().is_empty() {
            character.ease
        } else {
            token.trim()
        };
        (
            ease.to_string(),
            parse_duration_ms(&prop(&format!("--t-flow-{}", variant.as_str())))
                .unwrap_or(character.duration * 1000.0),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_duration_ms_handles_units_whitespace_and_invalid_values() {
        assert_eq!(parse_duration_ms("0ms"), Some(0.0));
        assert_eq!(parse_duration_ms("220ms"), Some(220.0));
        assert_eq!(parse_duration_ms(" 125.5ms "), Some(125.5));
        assert_eq!(parse_duration_ms("0.3s"), Some(300.0));
        assert_eq!(parse_duration_ms(" 1.25s "), Some(1250.0));
        assert_eq!(parse_duration_ms("0.5"), Some(500.0));

        assert_eq!(parse_duration_ms(""), None);
        assert_eq!(parse_duration_ms("   "), None);
        assert_eq!(parse_duration_ms("ms"), None);
        assert_eq!(parse_duration_ms("s"), None);
        assert_eq!(parse_duration_ms("auto"), None);
        assert_eq!(parse_duration_ms("200 ms"), None);
        assert_eq!(parse_duration_ms("-50ms"), None);
        assert_eq!(parse_duration_ms("-0.2s"), None);
        assert_eq!(parse_duration_ms("NaN"), None);
        assert_eq!(parse_duration_ms("inf"), None);
        assert_eq!(parse_duration_ms("-inf"), None);
        assert_eq!(parse_duration_ms("1e308s"), None);
    }

    #[test]
    fn cached_root_token_ms_does_not_cache_fallbacks_and_caches_parsed_values() {
        clear_root_token_cache();
        const TOKEN: &str = "--test-duration-token";

        // Missing or empty CSS custom property returns each caller's fallback without caching.
        assert_eq!(cached_root_token_ms(TOKEN, 180.0, |_| None), 180.0);
        assert_eq!(
            cached_root_token_ms(TOKEN, 320.0, |_| Some("   ".to_string())),
            320.0
        );
        assert_eq!(
            cached_root_token_ms(TOKEN, 240.0, |_| Some("invalid".to_string())),
            240.0
        );

        // Once stylesheets load and expose a valid duration, that value is cached.
        assert_eq!(
            cached_root_token_ms(TOKEN, 240.0, |_| Some("0.4s".to_string())),
            400.0
        );
        assert_eq!(
            cached_root_token_ms(TOKEN, 999.0, |_| Some("10ms".to_string())),
            400.0
        );

        // Clearing the cache allows a subsequent stylesheet update to take effect.
        clear_root_token_cache();
        assert_eq!(
            cached_root_token_ms(TOKEN, 999.0, |_| Some("95ms".to_string())),
            95.0
        );
        clear_root_token_cache();
    }
}
