//! Explicit orientation controls. The render prop receives the view and drag state.

use super::{Button, ButtonSize, ButtonVariant, Icon, Label, Meta, Slider, SliderOutput, icons};
use crate::{
    AsChild, Slot,
    attributes::merge,
    motion::{browser::dom, use_behaviour},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::JsCast;
use web_sys::{Element as WebElement, FocusOptions, HtmlElement};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// Orientation in degrees and scale relative to the resting size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SculptureView {
    /// Horizontal rotation.
    pub turn: f64,
    /// Vertical tilt.
    pub pitch: f64,
    /// Magnification.
    pub zoom: f64,
}

impl Default for SculptureView {
    fn default() -> Self {
        Self {
            turn: 0.0,
            pitch: 0.0,
            zoom: 1.0,
        }
    }
}

/// Current view passed to the stage renderer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SculptureOrbitState {
    /// Horizontal rotation in degrees.
    pub turn: f64,
    /// Vertical tilt in degrees.
    pub pitch: f64,
    /// Magnification.
    pub zoom: f64,
    /// True while a drag owns the pointer.
    pub interacting: bool,
}

/// Wrap rotation, limit tilt and zoom, and replace non-finite inputs with resting values.
pub fn normalize_sculpture_view(view: SculptureView) -> SculptureView {
    SculptureView {
        turn: if view.turn.is_finite() {
            ((view.turn + 180.0) % 360.0 + 360.0) % 360.0 - 180.0
        } else {
            0.0
        },
        pitch: if view.pitch.is_finite() {
            view.pitch.clamp(-80.0, 80.0)
        } else {
            0.0
        },
        zoom: if view.zoom.is_finite() {
            view.zoom.clamp(0.6, 1.15)
        } else {
            1.0
        },
    }
}

struct Gesture {
    viewport: HtmlElement,
    id: i32,
    origin: (f64, f64),
    initial: SculptureView,
    touch: bool,
    captured: bool,
}

impl Drop for Gesture {
    fn drop(&mut self) {
        let element: &WebElement = &self.viewport;
        if element.has_pointer_capture(self.id) {
            let _ = element.release_pointer_capture(self.id);
        }
    }
}

// Keep the mounted viewport because delegated events target the application root.
fn use_drag(
    disabled: bool,
    latest: CopyValue<SculptureView>,
    change: Callback<SculptureView>,
) -> (Callback<MountedEvent>, bool) {
    let mut gesture = use_hook(|| CopyValue::new(None::<Gesture>));
    let mut interacting = use_signal(|| false);
    let stop = use_callback(move |()| {
        gesture.set(None);
        if *interacting.peek() {
            interacting.set(false);
        }
    });
    use_effect(use_reactive!(|disabled| {
        if disabled {
            stop.call(());
        }
    }));

    let down = use_callback(
        move |(viewport, event): (HtmlElement, web_sys::PointerEvent)| {
            if disabled || event.button() != 0 || !event.is_primary() {
                return;
            }
            let touch = event.pointer_type() == "touch";
            let id = event.pointer_id();
            gesture.set(Some(Gesture {
                viewport: viewport.clone(),
                id,
                origin: dom::position(&event),
                initial: *latest.peek(),
                touch,
                captured: !touch,
            }));
            if !touch {
                let _ = viewport.set_pointer_capture(id);
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = viewport.focus_with_options(&options);
                interacting.set(true);
            }
        },
    );
    let drag = use_callback(move |event: web_sys::PointerEvent| {
        let mut guard = gesture.write();
        let Some(current) = guard.as_mut() else {
            return;
        };
        if disabled || current.id != event.pointer_id() {
            return;
        }
        let (x, y) = dom::position(&event);
        let (dx, dy) = (x - current.origin.0, y - current.origin.1);
        if current.touch && !current.captured {
            if dy.abs() > dx.abs() && dy.abs() > 7.0 {
                drop(guard);
                stop.call(());
                return;
            }
            if dx.abs() < 7.0 {
                return;
            }
            let _ = current.viewport.set_pointer_capture(current.id);
            current.captured = true;
            interacting.set(true);
        }
        let width = f64::from(current.viewport.client_width().max(200));
        let next = SculptureView {
            turn: current.initial.turn + dx / width * 240.0,
            pitch: current.initial.pitch
                + if current.touch {
                    0.0
                } else {
                    dy / width * 160.0
                },
            zoom: latest.peek().zoom,
        };
        drop(guard);
        change.call(next);
    });
    let mount = use_behaviour(move |viewport| {
        let target = viewport.clone();
        let target_vp = viewport.clone();
        let mut listeners = vec![
            dom::listen(&viewport, "pointerdown", move |event| {
                down.call((target.clone(), event))
            }),
            dom::listen(&viewport, "pointermove", move |event| drag.call(event)),
        ];
        for name in ["pointerup", "pointercancel"] {
            listeners.push(dom::listen(
                &viewport,
                name,
                move |event: web_sys::PointerEvent| {
                    if gesture
                        .peek()
                        .as_ref()
                        .is_some_and(|current| current.id == event.pointer_id())
                    {
                        stop.call(());
                    }
                },
            ));
        }
        listeners.push(dom::listen(
            &viewport,
            "lostpointercapture",
            move |event: web_sys::PointerEvent| {
                let on_viewport = event
                    .target()
                    .and_then(|t| t.dyn_into::<WebElement>().ok())
                    .is_some_and(|el| el.is_same_node(Some(target_vp.as_ref())));
                if on_viewport
                    && gesture
                        .peek()
                        .as_ref()
                        .is_some_and(|current| current.id == event.pointer_id() && current.captured)
                {
                    stop.call(());
                }
            },
        ));
        if let Some(window) = dom::window() {
            listeners.push(dom::listen(&window, "blur", move |_: web_sys::Event| {
                stop.call(())
            }));
        }
        if let Some(document) = dom::document() {
            listeners.push(dom::listen(
                &document,
                "visibilitychange",
                move |_: web_sys::Event| {
                    if dom::hidden() {
                        stop.call(());
                    }
                },
            ));
        }
        listeners
    });
    (mount, interacting() && !disabled)
}

/// Rotate, tilt and zoom a rendered object with a pointer, keyboard or labelled controls.
#[component]
pub fn SculptureOrbit(
    /// Render the object inside the focusable viewport.
    render: Callback<SculptureOrbitState, Element>,
    /// Externally controlled orientation.
    value: Option<SculptureView>,
    /// Starting orientation for an uncontrolled viewport.
    default_value: Option<SculptureView>,
    /// Receives each normalized edit.
    on_value_change: Option<EventHandler<SculptureView>>,
    #[props(default)] disabled: bool,
    #[props(default = "Sculpture view".to_string())] label: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_hook(|| {
        format!(
            "sculpture-orbit-{}",
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    // Controlled edits must leave the uncontrolled fallback intact.
    let mut local = use_signal(move || normalize_sculpture_view(default_value.unwrap_or_default()));
    let view = normalize_sculpture_view(match value {
        Some(view) => view,
        None => local(),
    });
    let mut latest = use_hook(|| CopyValue::new(view));
    latest.set(view);
    let change = use_callback(move |next| {
        if disabled {
            return;
        }
        let next = normalize_sculpture_view(next);
        latest.set(next);
        if value.is_none() {
            local.set(next);
        }
        if let Some(handler) = on_value_change {
            handler.call(next);
        }
    });
    let (mount, interacting) = use_drag(disabled, latest, change);
    let keydown = use_callback(move |event: KeyboardEvent| {
        let mods = event.modifiers();
        if disabled || mods.intersects(Modifiers::ALT | Modifiers::CONTROL | Modifiers::META) {
            return;
        }
        let step = if mods.contains(Modifiers::SHIFT) {
            20.0
        } else {
            5.0
        };
        let mut next = *latest.peek();
        match event.key() {
            Key::ArrowLeft => next.turn -= step,
            Key::ArrowRight => next.turn += step,
            Key::ArrowUp => next.pitch -= step,
            Key::ArrowDown => next.pitch += step,
            Key::Character(key) if key == "+" || key == "=" => next.zoom += 0.05,
            Key::Character(key) if key == "-" => next.zoom -= 0.05,
            Key::Home => next = SculptureView::default(),
            _ => return,
        }
        event.prevent_default();
        change.call(next);
    });
    let base = attributes!(div {
        class: "v-sculpture-orbit",
        "data-slot": "sculpture-orbit",
        "data-disabled": disabled.then_some("true"),
        role: "group",
        "aria-label": label.clone(),
    });
    let zoom_pct = (view.zoom * 100.0).round();
    let steps = [
        ("Turn left", icons::ARROW_LEFT, -15.0, 0.0),
        ("Turn right", icons::ARROW_RIGHT, 15.0, 0.0),
        ("Tilt up", icons::ARROW_UP, 0.0, -10.0),
        ("Tilt down", icons::ARROW_DOWN, 0.0, 10.0),
    ];
    rsx! {
        div { ..merge(vec![base, attributes]),
            div {
                onmounted: mount,
                class: "v-sculpture-orbit-view",
                "data-slot": "sculpture-orbit-viewport",
                role: "group",
                "aria-label": "{label}: rotation",
                "aria-describedby": "{id}-help",
                "aria-disabled": disabled.then_some("true"),
                tabindex: if disabled { "-1" } else { "0" },
                "data-dragging": interacting.then_some("true"),
                onkeydown: keydown,
                {render.call(SculptureOrbitState { turn: view.turn, pitch: view.pitch, zoom: view.zoom, interacting })}
            }
            div { class: "v-sculpture-orbit-tools",
                div { class: "v-sculpture-orbit-step", role: "group", "aria-label": "Turn and tilt",
                    for (name, icon, turn, pitch) in steps {
                        Button {
                            key: "{name}",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            disabled,
                            "aria-label": name,
                            onclick: move |_| {
                                let mut next = *latest.peek();
                                next.turn += turn;
                                next.pitch += pitch;
                                change.call(next);
                            },
                            Icon { icon }
                        }
                    }
                }
                div { class: "v-sculpture-orbit-zoom",
                    Label {
                        r#as: Some(AsChild::new(|slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } })),
                        id: "{id}-zoom",
                        "Zoom"
                    }
                    Slider {
                        min: 0.6, max: 1.15, step: 0.05,
                        value: vec![view.zoom],
                        on_value_change: move |v: Vec<f64>| {
                            let mut next = *latest.peek();
                            next.zoom = v.first().copied().unwrap_or(1.0);
                            change.call(next);
                        },
                        "aria-labelledby": "{id}-zoom",
                        disabled,
                    }
                    SliderOutput { "{zoom_pct}" "%" }
                }
                Button {
                    size: ButtonSize::Sm, variant: ButtonVariant::Secondary, disabled,
                    onclick: move |_| change.call(SculptureView::default()),
                    Icon { icon: icons::REFRESH }
                    "Reset view"
                }
            }
            Meta { id: "{id}-help", class: "v-sculpture-orbit-help",
                "Drag to turn. Arrow keys rotate, + / − zoom, Home resets. Touch: swipe sideways to turn."
            }
        }
    }
}
