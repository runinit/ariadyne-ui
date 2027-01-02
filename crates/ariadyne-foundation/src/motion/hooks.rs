//! Hooks that connect a component to the browser driver. Outside a browser they do nothing.

use super::{
    browser::{
        depth, disclosure, dom, flow_group, flow_presence, frame, morph, overlay,
        position as browser_position, press, store, surface,
    },
    choreography::Choreography,
    settings::MorphCategory,
};
use crate::position::PositionOptions;
use dioxus::prelude::*;
use std::any::Any;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

/// `web-sys` compiles everywhere but only works here.
#[doc(hidden)]
#[allow(missing_docs)]
pub const BROWSER: bool = cfg!(target_arch = "wasm32");

/// Give it to `onmounted`. The behaviour ends with the component.
pub type Mount = Callback<MountedEvent>;

/// Starts `behaviour` on the element and keeps what it returns until the component is gone.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_behaviour<G: 'static>(mut behaviour: impl FnMut(HtmlElement) -> G + 'static) -> Mount {
    use_behaviour_erased(Box::new(move |el| Box::new(behaviour(el))))
}

fn use_behaviour_erased(mut behaviour: Box<dyn FnMut(HtmlElement) -> Box<dyn Any>>) -> Mount {
    let mut guard = use_hook(|| CopyValue::new(None::<Box<dyn Any>>));
    use_callback(move |event: MountedEvent| {
        // End the old one first: both would write to the same element.
        guard.set(None);
        // An SVG element is not an HTML element, but has the same style and focus APIs.
        let element = event.data().downcast::<Element>().cloned();
        guard.set(element.map(|el| behaviour(el.unchecked_into())));
    })
}

/// Like [`use_behaviour`], and starts again whenever something that `behaviour` reads changes.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_live_behaviour<G: 'static>(
    behaviour: impl Fn(&HtmlElement) -> Option<G> + 'static,
) -> Mount {
    use_live_behaviour_erased(Box::new(move |el| {
        behaviour(el).map(|guard| Box::new(guard) as Box<dyn Any>)
    }))
}

type LiveBehaviour = dyn Fn(&HtmlElement) -> Option<Box<dyn Any>>;

fn use_live_behaviour_erased(behaviour: Box<LiveBehaviour>) -> Mount {
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut guard = use_hook(|| CopyValue::new(None::<Box<dyn Any>>));
    use_effect(move || {
        guard.set(None);
        guard.set(host().and_then(|el| behaviour(&el)));
    });
    use_callback(move |event: MountedEvent| {
        let element = event.data().downcast::<Element>().cloned();
        host.set(element.map(|el| el.unchecked_into()));
    })
}

/// Mount handler and state returned by [`use_depth`].
#[derive(Clone, Copy)]
pub struct Depth {
    /// Pass to `onmounted` on the target element.
    pub mount: Mount,
    /// True when depth is enabled and motion is not quiet.
    pub active: bool,
    /// True when reduced motion or Motion Off is active.
    pub quiet: bool,
}

/// Applies subtle pointer-relative tilt, lift, and specular light vars to an opt-in surface.
///
/// Outside a browser this returns a no-op mount handler and the resting state.
pub fn use_depth(enabled: bool) -> Depth {
    let timing = use_choreography();
    let quiet = timing().quiet;
    let mut owner = use_hook(|| CopyValue::new(None::<depth::Depth>));
    let mut state = use_hook(|| CopyValue::new((enabled, quiet)));
    state.set((enabled, quiet));

    use_effect(use_reactive((&enabled, &quiet), move |(enabled, quiet)| {
        if let Some(driver) = owner.peek().as_ref() {
            driver.sync(enabled, quiet);
        }
    }));

    let mount = use_callback(move |event: MountedEvent| {
        owner.set(None);
        if !BROWSER {
            return;
        }
        let element = event
            .data()
            .downcast::<Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el) = element {
            let (enabled, quiet) = *state.peek();
            owner.set(Some(depth::mount(el, enabled, quiet)));
        }
    });

    Depth {
        mount,
        active: enabled && !quiet,
        quiet,
    }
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

/// Animates a surface arriving and leaving, matching upstream `useFlowAppearance`.
///
/// Outside a browser this returns a no-op mount handler. When `on_exit_complete` is supplied,
/// closing calls it once the exit transition finishes (or immediately under reduced motion /
/// hidden tabs) so the caller can keep the overlay mounted while it leaves.
pub fn use_flow_appearance(
    open: ReadSignal<bool>,
    kind: FlowAppearanceKind,
    on_exit_complete: Option<Callback<()>>,
) -> Mount {
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut previous = use_hook(|| CopyValue::new(None::<bool>));
    let mut owner = use_hook(|| CopyValue::new(None::<flow_presence::FlowPresence>));
    let on_exit =
        on_exit_complete.map(|cb| std::rc::Rc::new(move || cb.call(())) as std::rc::Rc<dyn Fn()>);

    {
        let on_exit = on_exit.clone();
        use_effect(move || {
            let is_open = open();
            if let Some(presence) = owner.peek().as_ref() {
                presence.set(is_open, true, (!is_open).then(|| on_exit.clone()).flatten());
            }
            if !is_open {
                previous.set(Some(false));
            }
        });
    }

    use_effect(move || {
        owner.set(None);
        let Some(el) = host() else { return };
        if !BROWSER {
            return;
        }
        let is_open = *open.peek();
        let was = *previous.peek();
        previous.set(Some(is_open));
        owner.set(Some(flow_presence::mount(
            el,
            is_open,
            was,
            kind,
            on_exit.clone(),
        )));
    });

    use_callback(move |event: MountedEvent| {
        let element = event.data().downcast::<Element>().cloned();
        host.set(element.map(|el| el.unchecked_into()));
    })
}

/// Animates a disclosure panel's height between `0px` and `[data-disclosure-inner].offsetHeight`,
/// keeping closed descendants `inert` and `aria-hidden="true"`.
///
/// Outside a browser this returns a no-op mount handler. When `on_exit_complete` is supplied,
/// closing calls it once the height animation finishes (or immediately when quiet).
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_disclosure_height(on_exit_complete: Option<Callback<()>>) -> Mount {
    let timing = use_choreography();
    let mut owner = use_hook(|| CopyValue::new(None::<disclosure::DisclosureHeight>));
    let on_exit =
        on_exit_complete.map(|cb| std::rc::Rc::new(move || cb.call(())) as std::rc::Rc<dyn Fn()>);

    use_effect(move || {
        let quiet = timing().quiet;
        if let Some(height) = owner.peek().as_ref() {
            height.set_quiet(quiet);
        }
    });

    use_callback(move |event: MountedEvent| {
        owner.set(None);
        if !BROWSER {
            return;
        }
        let element = event
            .data()
            .downcast::<Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        if let Some(el) = element {
            owner.set(Some(disclosure::mount(
                el,
                timing.peek().quiet,
                on_exit.clone(),
            )));
        }
    })
}

/// Keep plain placement props live while the content stays mounted.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_position_options(options: PositionOptions) -> ReadSignal<PositionOptions> {
    let mut current = use_signal(|| options);
    if *current.peek() != options {
        current.set(options);
    }
    current.into()
}

/// Positions a `[data-radix-popper-content-wrapper]` next to `anchor` and optionally presents it
/// in the browser top layer (`popover="manual"`).
pub fn use_overlay_position(
    anchor: ReadSignal<Option<HtmlElement>>,
    wrapper: ReadSignal<Option<HtmlElement>>,
    content: ReadSignal<Option<HtmlElement>>,
    options: ReadSignal<PositionOptions>,
    prefix: &'static str,
    portal: bool,
    hide_when_detached: bool,
) {
    let resolved = use_memo(move || anchor().map(OverlayAnchor::Element));
    use_overlay_position_anchor(
        resolved.into(),
        wrapper,
        content,
        options,
        prefix,
        portal,
        hide_when_detached,
    );
}

/// Same as [`use_overlay_position`], allowing callers to suppress `data-radix-popper-side`/`align`
/// on the anchor when composed with a closed `Tooltip` trigger.
#[allow(clippy::too_many_arguments)]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_overlay_position_with_anchor_attrs(
    anchor: ReadSignal<Option<HtmlElement>>,
    wrapper: ReadSignal<Option<HtmlElement>>,
    content: ReadSignal<Option<HtmlElement>>,
    options: ReadSignal<PositionOptions>,
    prefix: &'static str,
    portal: bool,
    hide_when_detached: bool,
    write_anchor_attrs: ReadSignal<bool>,
) {
    let resolved = use_memo(move || anchor().map(OverlayAnchor::Element));
    use_overlay_position_anchor_inner(
        resolved.into(),
        wrapper,
        content,
        options,
        prefix,
        portal,
        hide_when_detached,
        Some(write_anchor_attrs),
    );
}

/// Positions a `[data-radix-popper-content-wrapper]` next to an [`OverlayAnchor`] (DOM element or
/// viewport point) and optionally presents it in the browser top layer (`popover="manual"`).
pub fn use_overlay_position_anchor(
    anchor: ReadSignal<Option<OverlayAnchor>>,
    wrapper: ReadSignal<Option<HtmlElement>>,
    content: ReadSignal<Option<HtmlElement>>,
    options: ReadSignal<PositionOptions>,
    prefix: &'static str,
    portal: bool,
    hide_when_detached: bool,
) {
    use_overlay_position_anchor_inner(
        anchor,
        wrapper,
        content,
        options,
        prefix,
        portal,
        hide_when_detached,
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn use_overlay_position_anchor_inner(
    anchor: ReadSignal<Option<OverlayAnchor>>,
    wrapper: ReadSignal<Option<HtmlElement>>,
    content: ReadSignal<Option<HtmlElement>>,
    options: ReadSignal<PositionOptions>,
    prefix: &'static str,
    portal: bool,
    hide_when_detached: bool,
    write_anchor_attrs: Option<ReadSignal<bool>>,
) {
    let mut guard = use_hook(|| CopyValue::new(None::<browser_position::PositionGuard>));
    use_effect(use_reactive(
        (&prefix, &portal, &hide_when_detached),
        move |(prefix, portal, hide_when_detached)| {
            if !BROWSER {
                return;
            }
            let (Some(anchor), Some(wrapper), Some(content)) = (anchor(), wrapper(), content())
            else {
                guard.set(None);
                return;
            };
            let config = browser_position::PositionConfig {
                options: options(),
                prefix,
                portal,
                hide_when_detached,
                write_anchor_attrs: write_anchor_attrs.is_none_or(|sig| sig()),
            };
            if let Some(previous) = guard.write().take() {
                previous.release_for_update(&wrapper, portal);
            }
            guard.set(Some(browser_position::mount(
                anchor, wrapper, content, config,
            )));
        },
    ));
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn focus_no_scroll(el: &HtmlElement) {
    overlay::focus_no_scroll(el);
}

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn focus_no_scroll(_el: &HtmlElement) {}

/// Whether an armed pointer gesture has finished, so its trailing click may be cleared.
#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct PointerGestureResetState {
    active: bool,
    expected_pointer_id: Option<i32>,
    scheduled: bool,
}

#[cfg(any(target_arch = "wasm32", test))]
impl PointerGestureResetState {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn new(expected_pointer_id: Option<i32>) -> Self {
        Self {
            active: true,
            expected_pointer_id,
            scheduled: false,
        }
    }

    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn should_finish(&mut self, pointer_id: Option<i32>) -> bool {
        if !self.active || self.scheduled {
            return false;
        }
        if let Some(expected) = self.expected_pointer_id
            && pointer_id != Some(expected)
        {
            return false;
        }
        self.scheduled = true;
        true
    }

    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn complete(&mut self) -> bool {
        if !self.active {
            return false;
        }
        self.active = false;
        true
    }

    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn cancel(&mut self) {
        self.active = false;
        self.scheduled = false;
    }
}

/// Keeps a pointerdown suppression flag true until the trailing click of the current pointer
/// gesture has been dispatched, then clears it even when that click is swallowed.
#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct PointerGestureResetGuard {
    inner: Option<std::rc::Rc<std::cell::RefCell<PointerGestureResetInner>>>,
}

#[cfg(target_arch = "wasm32")]
struct PointerGestureResetInner {
    state: PointerGestureResetState,
    up: Option<dom::Listener>,
    cancel: Option<dom::Listener>,
    timer: Option<super::browser::timer::Timer>,
}

#[cfg(target_arch = "wasm32")]
impl PointerGestureResetGuard {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn arm_for_pointer(pointer_id: Option<i32>, clear: impl FnMut() + 'static) -> Self {
        arm_pointer_gesture_reset_for_pointer(pointer_id, clear)
    }
}

#[cfg(target_arch = "wasm32")]
impl Drop for PointerGestureResetGuard {
    fn drop(&mut self) {
        let Some(inner) = self.inner.as_ref() else {
            return;
        };
        let released = inner.try_borrow_mut().ok().map(|mut inner| {
            inner.state.cancel();
            (inner.up.take(), inner.cancel.take(), inner.timer.take())
        });
        drop(released);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct PointerGestureResetGuard;

#[cfg(not(target_arch = "wasm32"))]
impl PointerGestureResetGuard {
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn arm_for_pointer(_pointer_id: Option<i32>, _clear: impl FnMut() + 'static) -> Self {
        PointerGestureResetGuard
    }
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn arm_pointer_gesture_reset(clear: impl FnMut() + 'static) -> PointerGestureResetGuard {
    arm_pointer_gesture_reset_for_pointer(None, clear)
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn arm_pointer_gesture_reset_for_pointer(
    pointer_id: Option<i32>,
    clear: impl FnMut() + 'static,
) -> PointerGestureResetGuard {
    use std::{cell::RefCell, rc::Rc};
    let clear = Rc::new(RefCell::new(clear));
    let Some(document) = dom::document() else {
        return PointerGestureResetGuard { inner: None };
    };
    let inner = Rc::new(RefCell::new(PointerGestureResetInner {
        state: PointerGestureResetState::new(pointer_id),
        up: None,
        cancel: None,
        timer: None,
    }));
    let schedule: Rc<dyn Fn(Option<i32>)> = {
        let inner = Rc::clone(&inner);
        let clear = Rc::clone(&clear);
        Rc::new(move |pointer_id: Option<i32>| {
            let should_finish = inner
                .try_borrow_mut()
                .is_ok_and(|mut inner| inner.state.should_finish(pointer_id));
            if !should_finish {
                return;
            }
            let timer_inner = Rc::clone(&inner);
            let timer_clear = Rc::clone(&clear);
            let timer = super::browser::timer::after(0.0, move || {
                let released = timer_inner.try_borrow_mut().ok().map(|mut inner| {
                    let completed = inner.state.complete();
                    (
                        inner.up.take(),
                        inner.cancel.take(),
                        inner.timer.take(),
                        completed,
                    )
                });
                let Some((up, cancel, timer, completed)) = released else {
                    return;
                };
                drop((up, cancel, timer));
                if completed && let Ok(mut clear) = timer_clear.try_borrow_mut() {
                    clear();
                }
            });
            if let Ok(mut inner) = inner.try_borrow_mut() {
                inner.timer = Some(timer);
            }
        })
    };
    let target: web_sys::EventTarget = document.into();
    let up_schedule = Rc::clone(&schedule);
    let up = dom::capture(&target, "pointerup", move |ev: web_sys::Event| {
        let pointer_id = ev
            .dyn_ref::<web_sys::PointerEvent>()
            .map(|pointer| pointer.pointer_id());
        up_schedule(pointer_id);
    });
    let cancel_schedule = Rc::clone(&schedule);
    let cancel = dom::capture(&target, "pointercancel", move |ev: web_sys::Event| {
        let pointer_id = ev
            .dyn_ref::<web_sys::PointerEvent>()
            .map(|pointer| pointer.pointer_id());
        cancel_schedule(pointer_id);
    });
    if let Ok(mut inner) = inner.try_borrow_mut() {
        inner.up = Some(up);
        inner.cancel = Some(cancel);
    }
    PointerGestureResetGuard { inner: Some(inner) }
}

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn arm_pointer_gesture_reset(clear: impl FnMut() + 'static) -> PointerGestureResetGuard {
    arm_pointer_gesture_reset_for_pointer(None, clear)
}

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn arm_pointer_gesture_reset_for_pointer(
    _pointer_id: Option<i32>,
    _clear: impl FnMut() + 'static,
) -> PointerGestureResetGuard {
    PointerGestureResetGuard::arm_for_pointer(None, _clear)
}

/// Registers an open overlay layer on the shared LIFO stack for single-layer `Escape` dismissal,
/// modal `Tab` trapping, and outside pointer-down handling.
pub fn use_overlay_layer(
    active: ReadSignal<bool>,
    content: ReadSignal<Option<HtmlElement>>,
    trigger: Option<ReadSignal<Option<HtmlElement>>>,
    config: OverlayLayerConfig,
    on_escape: Callback<()>,
    on_outside_pointer: Callback<bool>,
) {
    let mut guard = use_hook(|| CopyValue::new(None::<overlay::OverlayLayerGuard>));
    let on_escape = std::rc::Rc::new(move || on_escape.call(()));
    let on_outside_pointer =
        std::rc::Rc::new(move |right_click| on_outside_pointer.call(right_click));
    use_effect(move || {
        guard.set(None);
        if !BROWSER || !active() {
            return;
        }
        let Some(content) = content() else {
            return;
        };
        let trigger_el = trigger.and_then(|t| t.peek().clone());
        guard.set(Some(overlay::mount_layer(
            content,
            trigger_el,
            config,
            on_escape.clone(),
            on_outside_pointer.clone(),
        )));
    });
}

/// Holds a ref-counted scroll lock on `document.body` while `active` is `true`.
pub fn use_scroll_lock(active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<overlay::ScrollLockGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER && active() {
            guard.set(Some(overlay::acquire_scroll_lock()));
        }
    });
}

/// Holds a shared ref-counted `document.body.style.pointerEvents = "none"` lock while `active` is
/// `true`, preventing nested modal overlays from permanently freezing page interaction.
pub fn use_body_pointer_events_none(active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<overlay::BodyPointerEventsGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER && active() {
            guard.set(Some(overlay::acquire_body_pointer_events_none()));
        }
    });
}

/// Keeps a transparent pointer shield over the page while a portaled menu is `active`, falling back
/// to body `pointer-events: none` when not portaled or when another modal layer is underneath.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_modal_pointer_shield(
    active: ReadSignal<bool>,
    portal: bool,
    content_el: ReadSignal<Option<HtmlElement>>,
) {
    let mut guard = use_hook(|| CopyValue::new(None::<overlay::ModalPointerShieldGuard>));
    use_effect(move || {
        if !BROWSER || !active() {
            guard.set(None);
            return;
        }
        let content = content_el();
        let want_shield = portal && !overlay::runtime_has_other_modal_layer(content.as_ref());
        if guard
            .peek()
            .as_ref()
            .is_some_and(|existing| existing.is_shield() == want_shield)
        {
            return;
        }
        guard.set(None);
        guard.set(Some(overlay::acquire_modal_pointer_shield(
            portal,
            content.as_ref(),
        )));
    });
}

/// Disables hit-testing on a closing popper wrapper so top-layer exit animations do not
/// swallow clicks or taps aimed at controls underneath.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_closing_wrapper_passthrough(
    open: ReadSignal<bool>,
    wrapper_el: ReadSignal<Option<HtmlElement>>,
) {
    use_effect(move || {
        let is_open = open();
        let Some(wrapper) = wrapper_el() else {
            return;
        };
        if BROWSER {
            use dom::StyleExt;
            wrapper.style_to("pointer-events", if is_open { "" } else { "none" });
        }
    });
}

/// Presents `el` in the browser top layer (`popover="manual"`) while `active` is `true`.
pub fn use_top_layer(el: ReadSignal<Option<HtmlElement>>, active: ReadSignal<bool>) {
    let mut guard = use_hook(|| CopyValue::new(None::<overlay::TopLayerGuard>));
    use_effect(move || {
        guard.set(None);
        if BROWSER
            && active()
            && let Some(el) = el()
        {
            guard.set(Some(overlay::mount_top_layer(el)));
        }
    });
}

struct PreferencesHub {
    next_id: u64,
    subscribers: Vec<(u64, std::rc::Rc<dyn Fn()>)>,
    guards: Option<(
        dom::VisibilityChangeGuard,
        dom::ReducedGuard,
        store::Subscription,
    )>,
}

thread_local! {
    static PREFERENCES_HUB: std::cell::RefCell<PreferencesHub> = const {
        std::cell::RefCell::new(PreferencesHub {
            next_id: 1,
            subscribers: Vec::new(),
            guards: None,
        })
    };
}

fn notify_preferences() {
    let callbacks: Vec<std::rc::Rc<dyn Fn()>> = PREFERENCES_HUB.with(|hub| {
        hub.borrow()
            .subscribers
            .iter()
            .map(|(_, cb)| std::rc::Rc::clone(cb))
            .collect()
    });
    for cb in callbacks {
        cb();
    }
}

/// Guard returned by [`on_page_preferences`]; unsubscribes when dropped.
#[doc(hidden)]
#[allow(missing_docs)]
pub struct PreferencesGuard(u64);

impl Drop for PreferencesGuard {
    fn drop(&mut self) {
        let _ = PREFERENCES_HUB.try_with(|hub| {
            if let Ok(mut hub) = hub.try_borrow_mut() {
                hub.subscribers.retain(|(id, _)| *id != self.0);
                if hub.subscribers.is_empty() {
                    hub.guards.take();
                }
            }
        });
    }
}

/// Runs `update` whenever motion settings, reduced motion, or tab visibility change, sharing one
/// `visibilitychange` subscription, one reduced-motion subscription, and one motion-store
/// subscription across all subscribers.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn on_page_preferences(update: impl Fn() + 'static) -> PreferencesGuard {
    let cb: std::rc::Rc<dyn Fn()> = std::rc::Rc::new(update);
    let id = PREFERENCES_HUB.with(|hub| {
        let mut hub = hub.borrow_mut();
        let id = hub.next_id;
        hub.next_id = id.wrapping_add(1).max(1);
        if hub.guards.is_none() {
            hub.guards = Some((
                dom::on_visibility_change(notify_preferences),
                dom::on_reduced_shared(notify_preferences),
                store::subscribe(notify_preferences),
            ));
        }
        hub.subscribers.push((id, cb));
        id
    });
    PreferencesGuard(id)
}

/// Runs `update` whenever the settings, the system's reduced motion or the tab's visibility change.
fn use_preferences(update: Callback) {
    use_hook(|| CopyValue::new(BROWSER.then(|| on_page_preferences(move || update.call(())))));
}

fn choreography() -> Choreography {
    if BROWSER {
        Choreography::new(&store::settings(), dom::reduced())
    } else {
        Choreography::new(&Default::default(), false)
    }
}

/// The timing in force, following the user's settings.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_choreography() -> ReadSignal<Choreography> {
    let mut current = use_signal(choreography);
    use_preferences(use_callback(move |()| {
        let next = choreography();
        if current.try_read().is_ok_and(|c| *c != next)
            && let Ok(mut slot) = current.try_write()
        {
            *slot = next;
        }
    }));
    current.into()
}

/// Whether an optional effect should run on its element.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct Stage {
    /// Motion is on, the system allows it and the tab is showing.
    pub enabled: bool,
    pub in_view: bool,
}

/// Ambient CSS animations pause out of sight and ignore the separate flow setting.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_ambient_motion(paused: bool) -> (Mount, &'static str) {
    let snapshot = || {
        let visible = BROWSER
            && dom::document()
                .is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Visible);
        let quiet =
            BROWSER && (dom::reduced() || store::settings().motion.mode == super::MotionMode::Off);
        (visible, quiet)
    };
    let mut page = use_signal(snapshot);
    use_preferences(use_callback(move |()| {
        let next = snapshot();
        if page.try_read().is_ok_and(|p| *p != next)
            && let Ok(mut slot) = page.try_write()
        {
            *slot = next;
        }
    }));
    let mut in_view = use_signal(|| false);
    let intersect = use_callback(move |inside: bool| {
        if in_view.try_read().is_ok_and(|v| *v != inside)
            && let Ok(mut slot) = in_view.try_write()
        {
            *slot = inside;
        }
    });
    let mount = use_behaviour(move |el| {
        dom::Visibility::new(&el, 0.0, move |inside| intersect.call(inside))
    });
    let (visible, quiet) = page();
    (mount, ambient_motion(quiet, visible && in_view(), paused))
}

fn ambient_motion(quiet: bool, showing: bool, paused: bool) -> &'static str {
    if quiet {
        "static"
    } else if showing && !paused {
        "running"
    } else {
        "paused"
    }
}

#[test]
fn ambient_preferences_take_priority_over_visibility_and_pause() {
    assert_eq!(ambient_motion(true, true, false), "static");
    assert_eq!(ambient_motion(true, false, true), "static");
    assert_eq!(ambient_motion(false, false, false), "paused");
    assert_eq!(ambient_motion(false, true, true), "paused");
    assert_eq!(ambient_motion(false, true, false), "running");
}

/// Keeps an effect still while nobody can see it or motion is suppressed locally or globally.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_motion_visibility() -> (Mount, ReadSignal<Stage>) {
    use dom::ElementExt;

    const SUPPRESS: &str = r#"[data-flow="off"]"#;

    let local_off = use_hook(|| CopyValue::new(false));
    let enabled = move || {
        BROWSER
            && !dom::hidden()
            && !dom::reduced()
            && !store::settings().is_quiet()
            && !local_off.try_read().is_ok_and(|off| *off)
    };
    let mut stage = use_signal(|| Stage {
        enabled: enabled(),
        in_view: false,
    });
    let update = use_callback(move |next: Stage| {
        let different = stage
            .try_read()
            .ok()
            .is_some_and(|current| *current != next);
        if different {
            let _ = stage.try_write().map(|mut current| *current = next);
        }
    });
    use_preferences(use_callback(move |()| {
        let current = stage.try_read().ok().map(|cur| *cur);
        if let Some(current) = current {
            update.call(Stage {
                enabled: enabled(),
                ..current
            });
        }
    }));
    let mount = use_behaviour(move |el| {
        let el_node: Element = el.clone().unchecked_into();
        let el_for_obs = el_node.clone();
        let sync_local = std::rc::Rc::new(move || {
            let mut local_off = local_off;
            let off = el_node.within(SUPPRESS).is_some();
            let changed = local_off.try_read().ok().is_some_and(|cur| *cur != off);
            if changed {
                let _ = local_off.try_write().map(|mut cur| *cur = off);
            }
            let current = stage.try_read().ok().map(|cur| *cur);
            if let Some(current) = current {
                update.call(Stage {
                    enabled: enabled(),
                    ..current
                });
            }
        });
        sync_local();
        const ATTRS: &[&str] = &["data-flow"];
        let mutations = dom::AncestorWatch::new(&el_for_obs, None, ATTRS, {
            let sync_local = std::rc::Rc::clone(&sync_local);
            move || sync_local()
        });
        let visibility = dom::Visibility::new(&el, 0.1, move |in_view| {
            let current = stage.try_read().ok().map(|cur| *cur);
            if let Some(current) = current {
                update.call(Stage { in_view, ..current });
            }
        });
        (visibility, mutations)
    });
    (mount, stage.into())
}

/// Visibility and local/global stillness state for decorative guidance cues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct GuidanceMotion {
    pub enabled: bool,
    pub in_view: bool,
    pub quiet: bool,
}

/// Combines [`use_motion_visibility`] and [`use_choreography`] with local or ancestor
/// `[data-flow="off"]` / `[data-no-glide]` suppression.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_guidance_motion() -> (Mount, ReadSignal<GuidanceMotion>) {
    use dom::ElementExt;

    const SUPPRESS: &str = r#"[data-flow="off"],[data-no-glide]"#;

    let choreography = use_choreography();
    let (vis_mount, stage) = use_motion_visibility();
    let local_quiet = use_signal(|| false);
    let local_mount = use_behaviour(move |el| {
        let el_node: Element = el.clone().unchecked_into();
        let el_for_obs = el_node.clone();
        let sync_local = std::rc::Rc::new(move || {
            let mut local_quiet = local_quiet;
            let quiet = el_node.within(SUPPRESS).is_some();
            let changed = local_quiet.try_read().ok().is_some_and(|cur| *cur != quiet);
            if changed {
                let _ = local_quiet.try_write().map(|mut cur| *cur = quiet);
            }
        });
        sync_local();
        const ATTRS: &[&str] = &["data-flow", "data-no-glide"];
        dom::AncestorWatch::new(&el_for_obs, None, ATTRS, {
            let sync_local = std::rc::Rc::clone(&sync_local);
            move || sync_local()
        })
    });
    let state = use_memo(move || {
        let current = stage();
        GuidanceMotion {
            enabled: current.enabled,
            in_view: current.in_view,
            quiet: choreography().quiet || local_quiet(),
        }
    });
    let mount = use_callback(move |event: MountedEvent| {
        vis_mount.call(event.clone());
        local_mount.call(event);
    });
    (mount, state.into())
}

/// Calls `paint` with the milliseconds since `active` turned true, on every frame while it holds,
/// and with `None` when the element should return to rest.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_loop(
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

pub use browser_position::OverlayAnchor;
pub use flow_group::{FlowKind, FlowOptions};
pub use flow_presence::FlowAppearanceKind;
pub use overlay::{
    OverlayLayerConfig, capture_active_element, focus_first_or_self, focus_selector_or_first,
    focusable_descendants, restore_focus, trap_tab,
};
#[test]
fn pointer_gesture_reset_state_finishes_once_for_matching_pointer() {
    let mut state = PointerGestureResetState::new(Some(7));
    assert!(!state.should_finish(None));
    assert!(state.should_finish(Some(7)));
    assert!(!state.should_finish(Some(7)));
    assert!(!state.should_finish(Some(8)));
    assert!(state.complete());
    assert!(!state.complete());
    assert!(!state.should_finish(Some(7)));
}

#[test]
fn pointer_gesture_reset_state_ignores_unrelated_pointer_ids() {
    let mut state = PointerGestureResetState::new(Some(2));
    assert!(!state.should_finish(Some(1)));
    assert!(!state.should_finish(None));
    assert!(state.should_finish(Some(2)));
}

#[test]
fn pointer_gesture_reset_state_without_id_accepts_any_event() {
    let mut with_id = PointerGestureResetState::new(None);
    assert!(with_id.should_finish(Some(9)));
    let mut without_id = PointerGestureResetState::new(None);
    assert!(without_id.should_finish(None));
}

#[test]
fn pointer_gesture_reset_state_cancel_blocks_completion() {
    let mut state = PointerGestureResetState::new(Some(3));
    state.cancel();
    assert!(!state.should_finish(Some(3)));
    assert!(!state.complete());

    let mut scheduled = PointerGestureResetState::new(None);
    assert!(scheduled.should_finish(None));
    scheduled.cancel();
    assert!(!scheduled.should_finish(None));
    assert!(!scheduled.complete());
}

#[doc(hidden)]
pub use surface::{Channels, Surface};
