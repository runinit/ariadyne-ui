//! Hooks that connect a component to the browser driver. Outside a browser they do nothing.

use super::{
    browser::{dom, flow_group, frame, morph, press, store, surface},
    choreography::Choreography,
    settings::MorphCategory,
};
use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// `web-sys` compiles everywhere but only works here.
pub(crate) const BROWSER: bool = cfg!(target_arch = "wasm32");

/// Give it to `onmounted`. The behaviour ends with the component.
pub type Mount = Callback<MountedEvent>;

/// Starts `behaviour` on the element and keeps what it returns until the component is gone.
pub(crate) fn use_behaviour<G: 'static>(
    mut behaviour: impl FnMut(HtmlElement) -> G + 'static,
) -> Mount {
    let mut guard = use_hook(|| CopyValue::new(None::<G>));
    use_callback(move |event: MountedEvent| {
        // End the old one first: both would write to the same element.
        guard.set(None);
        // An SVG element is not an HTML element, but has the same style and focus APIs.
        let element = event.data().downcast::<Element>().cloned();
        guard.set(element.map(|el| behaviour(el.unchecked_into())));
    })
}

/// Like [`use_behaviour`], and starts again whenever something that `behaviour` reads changes.
pub(crate) fn use_live_behaviour<G: 'static>(
    behaviour: impl Fn(&HtmlElement) -> Option<G> + 'static,
) -> Mount {
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut guard = use_hook(|| CopyValue::new(None::<G>));
    use_effect(move || {
        guard.set(None);
        guard.set(host().and_then(|el| behaviour(&el)));
    });
    use_callback(move |event: MountedEvent| {
        let element = event.data().downcast::<Element>().cloned();
        host.set(element.map(|el| el.unchecked_into()));
    })
}

/// Bends the element's outline towards the pointer.
pub fn use_morph(category: MorphCategory) -> Mount {
    use_behaviour(move |el| morph::mount(el, category))
}

/// Gives briefly when the element is released or changes state.
pub fn use_flow_press() -> Mount {
    use_behaviour(press::mount)
}

/// Lets one surface travel to the active item of the element's group.
pub fn use_flow_group(options: FlowOptions) -> Mount {
    use_behaviour(move |el| flow_group::mount(el, options))
}

/// Runs `update` whenever the settings, the system's reduced motion or the tab's visibility change.
fn use_preferences(update: Callback) {
    use_hook(|| {
        CopyValue::new(BROWSER.then(|| {
            let hidden = dom::document().map(|d| {
                dom::listen(&d, "visibilitychange", move |_: web_sys::Event| {
                    update.call(())
                })
            });
            (
                hidden,
                dom::on_reduced(move |_| update.call(())),
                store::subscribe(move || update.call(())),
            )
        }))
    });
}

fn choreography() -> Choreography {
    if BROWSER {
        Choreography::new(&store::settings(), dom::reduced())
    } else {
        Choreography::new(&Default::default(), false)
    }
}

/// The timing in force, following the user's settings.
pub(crate) fn use_choreography() -> ReadSignal<Choreography> {
    let mut current = use_signal(choreography);
    use_preferences(use_callback(move |()| {
        let next = choreography();
        if *current.peek() != next {
            current.set(next);
        }
    }));
    current.into()
}

/// Whether an optional effect should run on its element.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stage {
    /// Motion is on, the system allows it and the tab is showing.
    pub enabled: bool,
    pub in_view: bool,
}

/// Keeps an effect still while nobody can see it.
pub(crate) fn use_motion_visibility() -> (Mount, ReadSignal<Stage>) {
    let enabled = || BROWSER && !dom::hidden() && !dom::reduced() && !store::settings().is_quiet();
    let mut stage = use_signal(|| Stage {
        enabled: enabled(),
        in_view: false,
    });
    let update = use_callback(move |next: Stage| {
        if *stage.peek() != next {
            stage.set(next);
        }
    });
    use_preferences(use_callback(move |()| {
        let next = Stage {
            enabled: enabled(),
            ..*stage.peek()
        };
        update.call(next);
    }));
    let mount = use_behaviour(move |el| {
        dom::Visibility::new(&el, 0.1, move |in_view| {
            let next = Stage {
                in_view,
                ..*stage.peek()
            };
            update.call(next);
        })
    });
    (mount, stage.into())
}

/// Calls `paint` with the milliseconds since `active` turned true, on every frame while it holds,
/// and with `None` when the element should return to rest.
pub(crate) fn use_loop(
    active: ReadSignal<bool>,
    paint: impl Fn(&HtmlElement, Option<f64>) + 'static,
) -> Mount {
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut running = use_hook(|| CopyValue::new(None::<frame::Ticker>));
    let paint = std::rc::Rc::new(paint);
    use_effect(move || {
        let was_running = running.write().take().is_some();
        let Some(el) = host() else { return };
        if active() {
            let paint = paint.clone();
            running.set(Some(frame::repeat(move |elapsed| {
                paint(&el, Some(elapsed))
            })));
        } else if was_running {
            paint(&el, None);
        }
    });
    use_callback(move |event: MountedEvent| {
        host.set(
            event
                .data()
                .downcast::<Element>()
                .map(|el| el.clone().unchecked_into()),
        )
    })
}

pub use flow_group::{FlowKind, FlowOptions};
pub(crate) use surface::{Channels, Surface};
