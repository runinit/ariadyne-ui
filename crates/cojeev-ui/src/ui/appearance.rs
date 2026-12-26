//! Global palette and contrast preferences with a reusable controls panel and header menu.
//!
//! Exports [`AppearanceControls`], [`AppearanceMenu`], [`AppearanceProvider`],
//! [`AppearanceSettings`], [`Palette`], [`PaletteName`], [`appearance_tokens`],
//! [`default_appearance`], [`normalize_appearance`], and [`palettes`].
//!
//! Mount [`AppearanceProvider`] once above the application so computed tokens also reach
//! portalled overlays.

use super::appearance_tokens::find_palette;
pub use super::appearance_tokens::{
    AppearanceSettings, Palette, PaletteName, appearance_tokens, default_appearance,
    normalize_appearance, palettes,
};
use super::{
    Align, AnimatedIcon, Button, ButtonSize, ButtonVariant, ItemAdornmentValue, Label, Popover,
    PopoverContent, PopoverTrigger, ScrollAreaList, Select, SelectContent, SelectItem,
    SelectTrigger, SelectValue, Shape, ShapeName, Slider, SliderThumbLabel, Tooltip,
    TooltipContent, TooltipProvider, TooltipTrigger, icons,
};
use crate::{
    attributes::{Slot, merge},
    motion::geometry::js_round,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "cojeev-appearance";
#[cfg(target_arch = "wasm32")]
const SETTINGS_EVENT: &str = "cojeev:appearance-settings";
const SWATCH_SHAPES: [ShapeName; 4] = [
    ShapeName::PebbleSoft,
    ShapeName::CloverSoft,
    ShapeName::ScallopedSquare,
    ShapeName::Petal7,
];
static NEXT_APPEARANCE_ID: AtomicUsize = AtomicUsize::new(1);

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::{
        AppearanceSettings, SETTINGS_EVENT, STORAGE_KEY, appearance_tokens, default_appearance,
        normalize_appearance,
    };
    use crate::motion::browser::dom::{self, Listener, Mutations, StyleExt};
    use std::{cell::RefCell, rc::Rc};
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{Event, StorageEvent};

    thread_local! {
        static SNAPSHOT: RefCell<Option<AppearanceSettings>> = const { RefCell::new(None) };
    }

    fn read_storage() -> AppearanceSettings {
        let raw = dom::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten());
        let Some(text) = raw else {
            return default_appearance();
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return default_appearance();
        };
        let Some(map) = value.as_object() else {
            return default_appearance();
        };
        let palette = map.get("palette").and_then(serde_json::Value::as_str);
        let contrast = map.get("contrast").and_then(serde_json::Value::as_f64);
        normalize_appearance(palette, contrast)
    }

    pub(super) fn get_snapshot() -> AppearanceSettings {
        SNAPSHOT.with(|cell| {
            if let Some(current) = *cell.borrow() {
                return current;
            }
            let next = read_storage();
            *cell.borrow_mut() = Some(next);
            next
        })
    }

    pub(super) fn clear_snapshot() {
        SNAPSHOT.with(|cell| {
            *cell.borrow_mut() = None;
        });
    }

    pub(super) fn set_appearance(value: AppearanceSettings) {
        let normalized = normalize_appearance(Some(value.palette.id()), Some(value.contrast));
        SNAPSHOT.with(|cell| {
            *cell.borrow_mut() = Some(normalized);
        });
        if let Some(storage) = dom::window().and_then(|w| w.local_storage().ok().flatten()) {
            let json = serde_json::json!({
                "palette": normalized.palette.id(),
                "contrast": normalized.contrast,
            });
            let _ = storage.set_item(STORAGE_KEY, &json.to_string());
        }
        dispatch_window_event(SETTINGS_EVENT);
    }

    fn dispatch_window_event(name: &str) {
        if let (Some(window), Ok(event)) = (dom::window(), Event::new(name)) {
            let _ = window.dispatch_event(&event);
        }
    }

    pub(super) fn subscribe(on_change: impl FnMut() + 'static) -> Vec<Listener> {
        let Some(window) = dom::window() else {
            return Vec::new();
        };
        let callback = Rc::new(RefCell::new(on_change));
        let settings_cb = Rc::clone(&callback);
        let settings_listener = dom::listen::<Event>(&window, SETTINGS_EVENT, move |_| {
            settings_cb.borrow_mut()();
        });
        let storage_cb = Rc::clone(&callback);
        let storage_listener = dom::listen::<StorageEvent>(&window, "storage", move |event| {
            let key = event.key();
            if key.is_none() || key.as_deref() == Some(STORAGE_KEY) {
                clear_snapshot();
                storage_cb.borrow_mut()();
            }
        });
        vec![settings_listener, storage_listener]
    }

    type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

    pub(super) struct ProviderGuard {
        previous: Rc<RefCell<Vec<(&'static str, String)>>>,
        frame_id: Rc<RefCell<Option<i32>>>,
        _raf_cb: RafCallback,
        _listeners: Vec<Listener>,
        _observer: Option<Mutations>,
    }

    impl Drop for ProviderGuard {
        fn drop(&mut self) {
            if let (Some(window), Some(id)) = (dom::window(), self.frame_id.borrow_mut().take()) {
                let _ = window.cancel_animation_frame(id);
            }
            if let Some(root) = dom::root() {
                for (name, value) in self.previous.borrow().iter() {
                    root.style_to(name, value);
                }
                let _ = root.remove_attribute("data-palette");
                let _ = root.remove_attribute("data-contrast");
            }
            dispatch_window_event("v-palette");
        }
    }

    pub(super) fn mount_provider() -> Option<ProviderGuard> {
        let root = dom::root()?;
        let previous: Rc<RefCell<Vec<(&'static str, String)>>> = Rc::new(RefCell::new(Vec::new()));
        let frame_id: Rc<RefCell<Option<i32>>> = Rc::new(RefCell::new(None));
        let raf_cb: RafCallback = Rc::new(RefCell::new(None));

        let apply_prev = Rc::clone(&previous);
        let apply_root = root.clone();
        let apply: Rc<dyn Fn()> = Rc::new(move || {
            let settings = get_snapshot();
            let dark = apply_root
                .get_attribute("data-mode")
                .is_some_and(|mode| mode == "dark");
            let tokens = appearance_tokens(settings, dark);
            let mut prev = apply_prev.borrow_mut();
            for (name, value) in tokens {
                if !prev.iter().any(|(existing, _)| *existing == name) {
                    prev.push((name, apply_root.inline(name)));
                }
                apply_root.style_to(name, &value);
            }
            drop(prev);
            let _ = apply_root.set_attribute("data-palette", settings.palette.id());
            let _ = apply_root.set_attribute("data-contrast", &settings.contrast.to_string());
            dispatch_window_event("v-palette");
            dispatch_window_event("cojeev:appearancechange");
        });

        let sched_frame = Rc::clone(&frame_id);
        let sched_cb = Rc::clone(&raf_cb);
        let sched_apply = Rc::clone(&apply);
        let listeners = subscribe(move || {
            let Some(window) = dom::window() else {
                return;
            };
            if let Some(id) = sched_frame.borrow_mut().take() {
                let _ = window.cancel_animation_frame(id);
            }
            let inner_frame = Rc::clone(&sched_frame);
            let inner_apply = Rc::clone(&sched_apply);
            let closure = Closure::<dyn FnMut(f64)>::new(move |_ts: f64| {
                *inner_frame.borrow_mut() = None;
                inner_apply();
            });
            if let Ok(id) = window.request_animation_frame(closure.as_ref().unchecked_ref()) {
                *sched_frame.borrow_mut() = Some(id);
                *sched_cb.borrow_mut() = Some(closure);
            }
        });

        // Theme changes must repaint in the same microtask, before a view-transition
        // takes its new-theme snapshot. Slider changes are coalesced to one frame.
        let obs_apply = Rc::clone(&apply);
        let observer = Mutations::new(move |_| obs_apply());
        if let Some(ref obs) = observer {
            obs.attributes(&root, &["data-mode"]);
        }

        apply();

        Some(ProviderGuard {
            previous,
            frame_id,
            _raf_cb: raf_cb,
            _listeners: listeners,
            _observer: observer,
        })
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod browser {
    use super::{AppearanceSettings, default_appearance};

    pub(super) fn get_snapshot() -> AppearanceSettings {
        default_appearance()
    }

    pub(super) fn set_appearance(_value: AppearanceSettings) {}

    pub(super) struct ProviderGuard;

    pub(super) fn mount_provider() -> Option<ProviderGuard> {
        None
    }
}

/// Applies the shared palette and contrast tokens to `document.documentElement` while mounted.
///
/// Mount once above the application so portalled overlays inherit the active appearance.
#[component]
pub fn AppearanceProvider(children: Element) -> Element {
    let _guard = use_hook(|| CopyValue::new(browser::mount_provider()));
    rsx! { {children} }
}

/// Reads the global appearance settings and subscribes to local and cross-tab updates.
fn use_global_appearance() -> Signal<AppearanceSettings> {
    let mut settings = use_signal(browser::get_snapshot);
    #[cfg(target_arch = "wasm32")]
    {
        let _listeners = use_hook(move || {
            CopyValue::new(browser::subscribe(move || {
                let next = browser::get_snapshot();
                if settings.try_read().is_ok_and(|s| *s != next) {
                    let _ = settings.try_write().map(|mut s| *s = next);
                }
            }))
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = &mut settings;
    settings
}

/// Interactive controls for choosing a colour palette and adjusting reading contrast.
#[component]
pub fn AppearanceControls(
    /// Controlled appearance settings. When omitted, reads and writes shared browser storage.
    #[props(default)]
    value: Option<AppearanceSettings>,
    /// Called whenever the user picks a palette, drags contrast, or resets appearance.
    #[props(default)]
    on_value_change: Option<Callback<AppearanceSettings>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let mut global_value = use_global_appearance();
    let base_id = use_hook(|| {
        let id = NEXT_APPEARANCE_ID.fetch_add(1, Ordering::Relaxed);
        format!("cojeev-appearance-{id}")
    });
    let palette_id = format!("{base_id}-palette");
    let contrast_id = format!("{base_id}-contrast");

    let controlled = value.is_some();
    let raw = match value {
        Some(v) => v,
        None => global_value(),
    };
    let settings = normalize_appearance(Some(raw.palette.id()), Some(raw.contrast));
    let palette = find_palette(settings.palette);
    let contrast_pct = js_round(settings.contrast) as i64;

    let mut update = move |next: AppearanceSettings| {
        if !controlled {
            browser::set_appearance(next);
            global_value.set(normalize_appearance(
                Some(next.palette.id()),
                Some(next.contrast),
            ));
        }
        if let Some(cb) = on_value_change {
            cb.call(next);
        }
    };

    let base = attributes!(div {
        class: "v-appearance",
        "data-slot": "appearance-controls",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            div { class: "v-appearance__heading",
                strong { "Make it comfortable." }
                p { "Choose a palette. Tune how clearly text and edges stand out." }
            }
            div { class: "v-appearance__field",
                Label { r#for: "{palette_id}", "Colour palette" }
                Select {
                    value: Some(settings.palette.id().to_string()),
                    on_value_change: move |name: String| {
                        let next_palette = normalize_appearance(Some(&name), None).palette;
                        update(AppearanceSettings {
                            palette: next_palette,
                            contrast: settings.contrast,
                        });
                    },
                    SelectTrigger { id: "{palette_id}",
                        SelectValue { "{palette.name}" }
                    }
                    SelectContent {
                        for p in palettes() {
                            SelectItem {
                                key: "{p.id.id()}",
                                value: p.id.id().to_string(),
                                adornment: Some(ItemAdornmentValue::None),
                                "{p.name}"
                            }
                        }
                    }
                }
                div { class: "v-appearance__swatches", "aria-hidden": "true",
                    for (i, color) in palette.accents.iter().enumerate() {
                        Shape {
                            key: "{palette.id.id()}-{i}",
                            name: SWATCH_SHAPES[i],
                            style: "color:{color};--c:{color}",
                        }
                    }
                }
                p { class: "v-appearance__description", "{palette.description}" }
            }
            div { class: "v-appearance__field",
                div { class: "v-appearance__label",
                    Label { id: "{contrast_id}", "Contrast" }
                    output {
                        "{contrast_pct}"
                        "%"
                    }
                }
                Slider {
                    aria_labelledby: "{contrast_id}",
                    thumb_label: SliderThumbLabel::text("Contrast"),
                    min: 0.0,
                    max: 100.0,
                    step: 5.0,
                    value: Some(vec![settings.contrast]),
                    on_value_change: move |values: Vec<f64>| {
                        let contrast = values.first().copied().unwrap_or(settings.contrast);
                        update(AppearanceSettings {
                            palette: settings.palette,
                            contrast,
                        });
                    },
                }
                div { class: "v-appearance__ends",
                    span { "Comfortable" }
                    span { "Strong" }
                }
            }
            div { class: "v-appearance__sample",
                strong { "A little colour. A clear thought." }
                p { "Readable labels, distinct panels, and room to focus." }
                span { "Selected item" }
            }
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| update(default_appearance()),
                AnimatedIcon { icon: icons::REFRESH_CW }
                "Reset appearance"
            }
        }
    }
}

/// Toolbar button that opens [`AppearanceControls`] inside a scrollable popover with a tooltip.
#[component]
pub fn AppearanceMenu(
    /// Renders an icon-only circular trigger button.
    #[props(default)]
    compact: bool,
    /// Collapses the text label below `640px`.
    #[props(default)]
    responsive: bool,
    /// Additional CSS classes applied to the trigger button.
    #[props(default, into)]
    class: Option<String>,
) -> Element {
    let trigger_class = match class {
        Some(extra) if !extra.is_empty() => format!("v-appearance-trigger {extra}"),
        _ => "v-appearance-trigger".to_string(),
    };
    let compact_attr = if compact { "true" } else { "false" };
    let responsive_attr = if responsive { "true" } else { "false" };

    rsx! {
        TooltipProvider {
            Popover {
                Tooltip {
                    TooltipTrigger {
                        r#as: move |tooltip_slot: Slot| {
                            let tc = trigger_class.clone();
                            rsx! {
                                PopoverTrigger {
                                    r#as: move |popover_slot: Slot| {
                                        let tc = tc.clone();
                                        let merged = merge(vec![
                                            attributes!(button {
                                                class: tc,
                                                aria_label: "Colours and contrast",
                                                title: "Colour and contrast",
                                                "data-compact": compact_attr,
                                                "data-responsive": responsive_attr,
                                                "data-morph": "both",
                                                "data-tier": "pill",
                                                "data-lobes": "3",
                                                "data-depth": ".008",
                                                "data-asym": ".05",
                                            }),
                                            popover_slot.attributes,
                                        ]);
                                        rsx! {
                                            Button {
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                attributes: merged,
                                                {popover_slot.children}
                                            }
                                        }
                                    },
                                    attributes: tooltip_slot.attributes,
                                    {tooltip_slot.children}
                                }
                            }
                        },
                        svg {
                            "data-slot": "appearance-palette-icon",
                            "viewBox": "0 0 24 24",
                            width: "22",
                            height: "22",
                            fill: "none",
                            "aria-hidden": "true",
                            "focusable": "false",
                            path {
                                d: "M12 3C6.8 3 3 6.7 3 11.5C3 16.7 6.7 21 11.8 21C13.4 21 14.3 20.2 14.3 19C14.3 18.1 13.5 17.6 13.5 16.7C13.5 15.7 14.3 15 15.4 15H17C19.6 15 21 13.4 21 11.2C21 6.6 17.1 3 12 3Z",
                                stroke: "currentColor",
                                "stroke-width": "1.65",
                                "stroke-linejoin": "round",
                            }
                            circle { cx: "7.2", cy: "10.5", r: "1.35", fill: "currentColor" }
                            circle { cx: "10.2", cy: "6.9", r: "1.35", fill: "currentColor" }
                            circle { cx: "15", cy: "7.3", r: "1.35", fill: "currentColor" }
                            circle { cx: "17.6", cy: "10.7", r: "1.35", fill: "currentColor" }
                        }
                        if !compact {
                            span { class: "v-appearance-trigger__label", "Colours" }
                        }
                    }
                    TooltipContent { "Colour and contrast" }
                }
                PopoverContent {
                    class: "v-appearance-popover",
                    align: Align::End,
                    aria_label: "Colours and contrast",
                    ScrollAreaList {
                        max_height: "min(620px, calc(var(--radix-popover-content-available-height, 80dvh) - 48px))",
                        AppearanceControls {}
                    }
                }
            }
        }
    }
}
