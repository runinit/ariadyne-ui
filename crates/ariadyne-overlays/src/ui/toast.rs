//! Brief status notifications rendered in a dismissible viewport region.
//!
//! Exports [`Toast`], [`ToastAction`], [`ToastClose`], [`ToastDescription`], [`ToastIndicator`],
//! [`ToastProvider`], [`ToastTitle`], [`ToastViewport`], plus [`ToastVariant`],
//! [`ToastAppearance`], [`ToastSwipeDirection`], [`ToastLifetime`] and [`ToastAnnounceType`].
//!
//! The shared controlled state hook manages declarative toasts independently of
//! `dioxus_primitives::toast::ToastProvider`. The primitive requires an imperative `add_toast`
//! queue (`use_toast`), uses `F6` instead of `F8`, wraps items in `div[role="alertdialog"]`,
//! and omits controlled `open`/`default_open`/`on_open_change`, `ToastAction`, `ToastIndicator`,
//! pause/resume on hover/focus/visibility, swipe-to-dismiss gestures, and the Radix DOM/attribute
//! contract expected by `styles/toast.css`.

use super::{
    Button, ButtonSize, ButtonVariant, Icon, IconSize,
    event_helpers::{is_key_default_prevented, is_pointer_default_prevented},
    icons,
};
use crate::attributes::attributes;
use crate::{
    Controlled,
    attributes::{AsChild, Slot, merge, style},
    controlled::use_controlled_state,
    motion::{FlowAppearanceKind, MorphCategory, use_flow_appearance, use_morph},
    surface::BridgedSurfaceContext,
    theme::{ThemeScopePresentation, use_theme_scope_presentation},
};
use dioxus::prelude::*;
use std::{cell::Cell, rc::Rc, time::Duration};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element as WebElement, HtmlElement};

#[cfg(target_arch = "wasm32")]
use crate::motion::browser::{
    dom::{self, ElementExt, Listener},
    timer::{self, Timer},
};

const BROWSER: bool = cfg!(target_arch = "wasm32");
const DEFAULT_SWIPE_THRESHOLD: f64 = 50.0;
const FOCUS_PROXY_STYLE: &str = "position: fixed; border: 0px; width: 1px; height: 1px; padding: 0px; margin: -1px; overflow: hidden; clip: rect(0px, 0px, 0px, 0px); white-space: nowrap; word-wrap: normal;";

/// Surface tone of a [`Toast`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastVariant {
    /// Ink surface with light text.
    #[default]
    Default,
    /// Light canvas surface with a subtle border.
    Cream,
    /// Destructive surface for errors.
    Danger,
}

impl ToastVariant {
    fn modifier(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Cream => " -cream",
            Self::Danger => " -danger",
        }
    }
}

/// Structured layout arrangement of a [`Toast`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastAppearance {
    /// Single-row pill acknowledgement with indicator, title and close control.
    Compact,
    /// Card with indicator, title, description, follow-up action and close control.
    Actionable,
    /// Receipt-style card with a dashed detail footer area.
    Receipt,
}

impl ToastAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Actionable => "actionable",
            Self::Receipt => "receipt",
        }
    }
}

/// Direction a user swipes to dismiss a [`Toast`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastSwipeDirection {
    /// Swipe towards the right edge.
    #[default]
    Right,
    /// Swipe towards the left edge.
    Left,
    /// Swipe towards the top edge.
    Up,
    /// Swipe towards the bottom edge.
    Down,
}

impl ToastSwipeDirection {
    fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Up => "up",
            Self::Down => "down",
        }
    }
}

/// Live-region urgency for screen-reader announcements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastAnnounceType {
    /// Urgent notification announced assertively.
    #[default]
    Foreground,
    /// Non-urgent notification announced politely.
    Background,
}

impl ToastAnnounceType {
    #[cfg(target_arch = "wasm32")]
    fn aria_live(self) -> &'static str {
        match self {
            Self::Foreground => "assertive",
            Self::Background => "polite",
        }
    }
}

/// How long a toast stays open before automatic dismissal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToastLifetime {
    /// Dismiss after this much unpaused time. Zero schedules immediate dismissal.
    AutoDismiss(Duration),
    /// Remain open until explicitly dismissed.
    Persistent,
}

impl ToastLifetime {
    /// Five seconds of unpaused display time.
    pub const DEFAULT: Self = Self::AutoDismiss(Duration::from_millis(5000));

    /// Dismiss after the given number of milliseconds.
    #[must_use]
    pub const fn from_millis(ms: u64) -> Self {
        Self::AutoDismiss(Duration::from_millis(ms))
    }

    /// Dismiss after the given number of seconds.
    #[must_use]
    pub const fn from_secs(secs: u64) -> Self {
        Self::AutoDismiss(Duration::from_secs(secs))
    }
}

impl Default for ToastLifetime {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl From<Duration> for ToastLifetime {
    fn from(duration: Duration) -> Self {
        Self::AutoDismiss(duration)
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn effective_duration(lifetime: Option<ToastLifetime>, provider: ToastLifetime) -> f64 {
    match lifetime.unwrap_or(provider) {
        ToastLifetime::Persistent => f64::INFINITY,
        ToastLifetime::AutoDismiss(duration) => duration.as_secs_f64() * 1000.0,
    }
}

#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn remaining_after_pause(remaining_ms: f64, start_ms: f64, now_ms: f64) -> f64 {
    if !remaining_ms.is_finite() {
        return remaining_ms;
    }
    (remaining_ms - (now_ms - start_ms).max(0.0)).max(0.0)
}

pub(crate) fn clamp_swipe_delta(dx: f64, dy: f64, direction: ToastSwipeDirection) -> (f64, f64) {
    match direction {
        ToastSwipeDirection::Left => (dx.min(0.0), 0.0),
        ToastSwipeDirection::Right => (dx.max(0.0), 0.0),
        ToastSwipeDirection::Up => (0.0, dy.min(0.0)),
        ToastSwipeDirection::Down => (0.0, dy.max(0.0)),
    }
}

pub(crate) fn is_delta_in_direction(
    dx: f64,
    dy: f64,
    direction: ToastSwipeDirection,
    threshold: f64,
) -> bool {
    let abs_x = dx.abs();
    let abs_y = dy.abs();
    let is_delta_x = abs_x > abs_y;
    match direction {
        ToastSwipeDirection::Left | ToastSwipeDirection::Right => is_delta_x && abs_x > threshold,
        ToastSwipeDirection::Up | ToastSwipeDirection::Down => !is_delta_x && abs_y > threshold,
    }
}

pub(crate) fn format_hotkey_label(hotkey: &[&str]) -> String {
    hotkey.join("+").replace("Key", "").replace("Digit", "")
}

pub(crate) fn move_start_buffer(pointer_type: &str) -> f64 {
    if pointer_type == "touch" { 10.0 } else { 2.0 }
}

// Context and slot portaling.

#[derive(Clone, PartialEq)]
struct ToastSlotState {
    is_open: bool,
    present: bool,
    variant: ToastVariant,
    appearance: Option<ToastAppearance>,
    lifetime: Option<ToastLifetime>,
    announce_type: ToastAnnounceType,
    on_escape_key_down: Option<EventHandler<KeyboardEvent>>,
    on_pause: Option<EventHandler<()>>,
    on_resume: Option<EventHandler<()>>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    onpointerdown: Option<EventHandler<PointerEvent>>,
    onpointermove: Option<EventHandler<PointerEvent>>,
    onpointerup: Option<EventHandler<PointerEvent>>,
    attributes: Vec<Attribute>,
    children: Element,
    scope_presentation: Option<ThemeScopePresentation>,
    set_open: Callback<bool>,
    on_exit_complete: Callback<()>,
}

#[derive(Clone, Copy)]
struct ToastProviderCtx {
    scope_id: ScopeId,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    label: Signal<String>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    lifetime: Signal<ToastLifetime>,
    swipe_direction: Signal<ToastSwipeDirection>,
    swipe_threshold: Signal<f64>,
    viewport: Signal<Option<HtmlElement>>,
    toast_count: Signal<usize>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    is_close_paused: Signal<bool>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pause_gen: Signal<u64>,
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    resume_gen: Signal<u64>,
    slots: Signal<Vec<(usize, Signal<ToastSlotState>)>>,
    in_viewport: bool,
}

#[derive(Clone, Copy)]
struct ToastInteractiveCtx {
    on_close: Callback<()>,
}

struct SlotRegistrationGuard {
    id: usize,
    sig: Signal<ToastSlotState>,
    slots: Signal<Vec<(usize, Signal<ToastSlotState>)>>,
}

impl Drop for SlotRegistrationGuard {
    fn drop(&mut self) {
        let _ = self
            .slots
            .try_write()
            .map(|mut list| list.retain(|(id, _)| *id != self.id));
        self.sig.manually_drop();
    }
}

struct ToastCountGuard {
    count: Signal<usize>,
}

impl Drop for ToastCountGuard {
    fn drop(&mut self) {
        let _ = self
            .count
            .try_write()
            .map(|mut count| *count = count.saturating_sub(1));
    }
}

#[cfg(target_arch = "wasm32")]
struct ViewportBehaviour {
    _hotkey: Listener,
    _tab: Listener,
    _pause_resume: Vec<Listener>,
    _visibility: Option<dom::VisibilityChangeGuard>,
}

#[cfg(target_arch = "wasm32")]
struct AnnouncerGuard {
    node: Option<WebElement>,
    _timer: Option<Timer>,
    _delay_timer: Option<Timer>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for AnnouncerGuard {
    fn drop(&mut self) {
        if let Some(node) = self.node.take() {
            node.remove();
        }
    }
}

/// Provides shared defaults, timing coordination and viewport registration for [`Toast`] items.
#[component]
pub fn ToastProvider(
    /// Accessible prefix announced before a toast message.
    #[props(default = "Notification".to_owned())]
    label: String,
    /// Default lifetime for toasts that do not specify their own.
    #[props(default)]
    lifetime: ToastLifetime,
    /// Swipe direction that dismisses toasts.
    #[props(default)]
    swipe_direction: ToastSwipeDirection,
    /// Distance in pixels required to complete a swipe dismissal.
    #[props(default = DEFAULT_SWIPE_THRESHOLD)]
    swipe_threshold: f64,
    children: Element,
) -> Element {
    let scope_id = use_hook(dioxus::core::current_scope_id);
    let label_sig = use_signal(|| label.clone());
    let lifetime_sig = use_signal(|| lifetime);
    let direction_sig = use_signal(|| swipe_direction);
    let mut threshold_sig = use_signal(|| swipe_threshold);
    use_effect(use_reactive(
        (&label, &lifetime, &swipe_direction, &swipe_threshold),
        move |(next_label, next_lifetime, next_direction, next_threshold)| {
            ariadyne_foundation::hooks::set_if_changed(label_sig, next_label);
            ariadyne_foundation::hooks::set_if_changed(lifetime_sig, next_lifetime);
            ariadyne_foundation::hooks::set_if_changed(direction_sig, next_direction);
            if (*threshold_sig.peek() - next_threshold).abs() > f64::EPSILON {
                threshold_sig.set(next_threshold);
            }
        },
    ));

    let viewport = use_signal(|| None::<HtmlElement>);
    let toast_count = use_signal(|| 0usize);
    let is_close_paused = use_signal(|| false);
    let pause_gen = use_signal(|| 0u64);
    let resume_gen = use_signal(|| 0u64);
    let slots = use_signal(Vec::<(usize, Signal<ToastSlotState>)>::new);

    use_context_provider(|| ToastProviderCtx {
        scope_id,
        label: label_sig,
        lifetime: lifetime_sig,
        swipe_direction: direction_sig,
        swipe_threshold: threshold_sig,
        viewport,
        toast_count,
        is_close_paused,
        pause_gen,
        resume_gen,
        slots,
        in_viewport: false,
    });

    rsx! { {children} }
}

/// Fixed notification region where [`Toast`] items appear.
///
/// Pressing the configured `hotkey` (default `F8`) moves focus to the viewport.
#[component]
pub fn ToastViewport(
    /// Key combination that focuses the viewport.
    #[props(default = vec!["F8"])]
    hotkey: Vec<&'static str>,
    /// Accessible region label. `{hotkey}` is replaced with the formatted key label.
    #[props(default = "Notifications ({hotkey})".to_owned())]
    label: String,
    #[props(extends = GlobalAttributes, extends = ol)] attributes: Vec<Attribute>,
    #[props(default)] children: Element,
) -> Element {
    let mut provider = use_context::<ToastProviderCtx>();
    let mut wrapper_ref = use_signal(|| None::<HtmlElement>);
    let mut viewport_ref = use_signal(|| None::<HtmlElement>);
    let mut head_proxy_ref = use_signal(|| None::<HtmlElement>);
    let mut tail_proxy_ref = use_signal(|| None::<HtmlElement>);

    // Provide a nested context so any <Toast> placed directly inside <ToastViewport> renders inline.
    use_context_provider(|| ToastProviderCtx {
        in_viewport: true,
        ..provider
    });

    let hotkey_label = format_hotkey_label(&hotkey);
    let aria_label = label.replace("{hotkey}", &hotkey_label);
    let slot_entries = provider.slots.read().clone();
    let has_active_slot = slot_entries.iter().any(|(_, sig)| sig.read().present);
    let has_toasts = has_active_slot || *provider.toast_count.read() > 0;

    #[cfg(target_arch = "wasm32")]
    {
        let mut guard = use_hook(|| CopyValue::new(None::<ViewportBehaviour>));
        let hotkey_owned: Vec<String> = hotkey.iter().map(|s| (*s).to_owned()).collect();
        let pause_cb = use_callback(move |()| {
            if !*provider.is_close_paused.peek() {
                let _ = provider.is_close_paused.try_write().map(|mut p| *p = true);
                let _ = provider
                    .pause_gen
                    .try_write()
                    .map(|mut g| *g = g.wrapping_add(1));
            }
        });
        let resume_cb = use_callback(move |()| {
            if *provider.is_close_paused.peek() {
                let _ = provider.is_close_paused.try_write().map(|mut p| *p = false);
                let _ = provider
                    .resume_gen
                    .try_write()
                    .map(|mut g| *g = g.wrapping_add(1));
            }
        });

        use_effect(move || {
            guard.set(None);
            let slots_now = provider.slots.read();
            let has_toasts = slots_now.iter().any(|(_, sig)| sig.read().present)
                || *provider.toast_count.read() > 0;
            drop(slots_now);
            let _ = (head_proxy_ref(), tail_proxy_ref());
            let Some(wrapper) = wrapper_ref() else {
                return;
            };
            let Some(viewport) = viewport_ref() else {
                return;
            };
            let Some(doc) = dom::document() else {
                return;
            };
            let Some(win) = dom::window() else {
                return;
            };

            let hk_keys = hotkey_owned.clone();
            let hk_vp = viewport.clone();
            let hotkey_listener = dom::listen(&doc, "keydown", move |e: web_sys::KeyboardEvent| {
                if matches_hotkey(&e, &hk_keys) {
                    let _ = hk_vp.focus();
                }
            });

            let tab_vp = viewport.clone();
            let tab_head = head_proxy_ref.peek().clone();
            let tab_tail = tail_proxy_ref.peek().clone();
            let tab_listener =
                dom::listen_active(&viewport, "keydown", move |e: web_sys::KeyboardEvent| {
                    if e.key() != "Tab" || e.alt_key() || e.ctrl_key() || e.meta_key() {
                        return;
                    }
                    let backwards = e.shift_key();
                    let active = dom::document().and_then(|d| d.active_element());
                    let target_is_vp = e
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                        .is_some_and(|n| n.is_same_node(Some(tab_vp.as_ref())));
                    if target_is_vp && backwards {
                        if let Some(head) = tab_head.as_ref() {
                            let _ = head.focus();
                        }
                        return;
                    }
                    let candidates = sorted_tabbable_candidates(&tab_vp, backwards);
                    let idx = active
                        .as_ref()
                        .and_then(|act| {
                            candidates
                                .iter()
                                .position(|c| c.is_same_node(Some(act.as_ref())))
                        })
                        .map_or(0, |i| i + 1);
                    if focus_first(&candidates[idx..]) {
                        e.prevent_default();
                    } else if backwards {
                        if let Some(head) = tab_head.as_ref() {
                            let _ = head.focus();
                        }
                    } else if let Some(tail) = tab_tail.as_ref() {
                        let _ = tail.focus();
                    }
                });

            let mut pause_resume = Vec::new();
            if has_toasts {
                let p_focusin = pause_cb;
                pause_resume.push(dom::listen(
                    &wrapper,
                    "focusin",
                    move |_: web_sys::Event| {
                        p_focusin.call(());
                    },
                ));

                let r_focusout = resume_cb;
                let w_focusout = wrapper.clone();
                pause_resume.push(dom::listen(
                    &wrapper,
                    "focusout",
                    move |e: web_sys::FocusEvent| {
                        let related = e
                            .related_target()
                            .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
                        let still_inside = related
                            .as_ref()
                            .is_some_and(|node| w_focusout.contains(Some(node)));
                        if !still_inside && !dom::hidden() {
                            r_focusout.call(());
                        }
                    },
                ));

                let p_move = pause_cb;
                pause_resume.push(dom::listen(
                    &wrapper,
                    "pointermove",
                    move |_: web_sys::Event| {
                        p_move.call(());
                    },
                ));

                let r_leave = resume_cb;
                let w_leave = wrapper.clone();
                pause_resume.push(dom::listen(
                    &wrapper,
                    "pointerleave",
                    move |_: web_sys::Event| {
                        let focused_inside = dom::document()
                            .and_then(|d| d.active_element())
                            .is_some_and(|el| w_leave.contains(Some(&el)));
                        if !focused_inside && !dom::hidden() {
                            r_leave.call(());
                        }
                    },
                ));

                let p_blur = pause_cb;
                pause_resume.push(dom::listen(&win, "blur", move |_: web_sys::Event| {
                    p_blur.call(());
                }));

                let r_focus = resume_cb;
                let w_focus = wrapper.clone();
                pause_resume.push(dom::listen(&win, "focus", move |_: web_sys::Event| {
                    if !dom::hidden() {
                        let focused_inside = dom::document()
                            .and_then(|d| d.active_element())
                            .is_some_and(|el| w_focus.contains(Some(&el)));
                        if !focused_inside {
                            r_focus.call(());
                        }
                    }
                }));

                let p_vis = pause_cb;
                let r_vis = resume_cb;
                let w_vis = wrapper.clone();
                let visibility = Some(dom::on_visibility_change(move || {
                    if dom::hidden() {
                        p_vis.call(());
                    } else {
                        let focused_inside = dom::document()
                            .and_then(|d| d.active_element())
                            .is_some_and(|el| w_vis.contains(Some(&el)));
                        if !focused_inside {
                            r_vis.call(());
                        }
                    }
                }));

                guard.set(Some(ViewportBehaviour {
                    _hotkey: hotkey_listener,
                    _tab: tab_listener,
                    _pause_resume: pause_resume,
                    _visibility: visibility,
                }));
            } else {
                guard.set(Some(ViewportBehaviour {
                    _hotkey: hotkey_listener,
                    _tab: tab_listener,
                    _pause_resume: pause_resume,
                    _visibility: None,
                }));
            }
        });
    }

    let on_wrapper_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        wrapper_ref.set(el);
    });
    let on_viewport_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        viewport_ref.set(el.clone());
        let _ = provider.viewport.try_write().map(|mut v| *v = el);
    });
    let on_head_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        head_proxy_ref.set(el);
    });
    let on_tail_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        tail_proxy_ref.set(el);
    });

    let on_head_focus = use_callback(move |event: FocusEvent| {
        handle_focus_proxy(event, viewport_ref.peek().as_ref(), false);
    });
    let on_tail_focus = use_callback(move |event: FocusEvent| {
        handle_focus_proxy(event, viewport_ref.peek().as_ref(), true);
    });

    let base = attributes!(ol {
        class: "v-toaster",
        "data-slot": "toast-viewport",
        "data-part": "viewport",
        tabindex: "-1",
        onmounted: on_viewport_mount,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div {
            role: "region",
            aria_label: aria_label,
            tabindex: "-1",
            style: (!has_toasts).then_some("pointer-events: none;"),
            onmounted: on_wrapper_mount,
            if has_toasts {
                span {
                    tabindex: "0",
                    style: FOCUS_PROXY_STYLE,
                    onmounted: on_head_mount,
                    onfocus: on_head_focus,
                }
            }
            ol { ..merged,
                for (id, slot_sig) in slot_entries {
                    ToastSlotHost { key: "{id}", slot: slot_sig }
                }
                {children}
            }
            if has_toasts {
                span {
                    tabindex: "0",
                    style: FOCUS_PROXY_STYLE,
                    onmounted: on_tail_mount,
                    onfocus: on_tail_focus,
                }
            }
        }
    }
}

#[component]
fn ToastSlotHost(slot: Signal<ToastSlotState>) -> Element {
    let state = slot.read().clone();
    if !state.present {
        return rsx! {};
    }
    rsx! {
        ToastImpl { state }
    }
}

/// An individual notification surface with auto-dismiss, pause/resume, Escape and swipe handling.
#[component]
pub fn Toast(
    /// Controlled open state.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Initial open state when uncontrolled.
    #[props(default = true)]
    default_open: bool,
    /// Called whenever the toast opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Keeps the toast mounted even while closed.
    #[props(default)]
    force_mount: bool,
    /// Surface colour treatment.
    #[props(default)]
    variant: ToastVariant,
    /// Structured layout arrangement.
    appearance: Option<ToastAppearance>,
    /// Overrides the provider's lifetime. Omit to inherit it.
    #[props(default)]
    lifetime: Option<ToastLifetime>,
    /// Announcement urgency for assistive technology.
    #[props(default)]
    r#type: ToastAnnounceType,
    /// Called when `Escape` is pressed while focus is inside the toast.
    on_escape_key_down: Option<EventHandler<KeyboardEvent>>,
    /// Called when the dismiss timer pauses.
    on_pause: Option<EventHandler<()>>,
    /// Called when the dismiss timer resumes.
    on_resume: Option<EventHandler<()>>,
    /// Called before Escape handling. Prevent the default action to veto dismissal.
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Called before starting a swipe.
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Called before moving a swipe.
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Called before completing a swipe.
    onpointerup: Option<EventHandler<PointerEvent>>,
    #[props(extends = GlobalAttributes, extends = li)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let provider = use_context::<ToastProviderCtx>();
    let scope_presentation = use_theme_scope_presentation();
    let (open_memo, set_open) = use_controlled_state(open, default_open, on_open_change);
    let is_open = open_memo();
    let mut exiting = use_signal(|| false);
    let mut prev_open = use_hook(|| CopyValue::new(is_open));

    use_effect(use_reactive(&is_open, move |open_now| {
        if *prev_open.peek() && !open_now && BROWSER {
            ariadyne_foundation::hooks::set_if_changed(exiting, true);
        } else if open_now {
            ariadyne_foundation::hooks::set_if_changed(exiting, false);
        }
        prev_open.set(open_now);
    }));

    let present = force_mount || is_open || exiting();
    let on_exit_complete = use_callback(move |()| {
        let _ = exiting.try_write().map(|mut e| *e = false);
    });

    let state = ToastSlotState {
        is_open,
        present,
        variant,
        appearance,
        lifetime,
        announce_type: r#type,
        on_escape_key_down,
        on_pause,
        on_resume,
        onkeydown,
        onpointerdown,
        onpointermove,
        onpointerup,
        attributes,
        children,
        scope_presentation,
        set_open,
        on_exit_complete,
    };

    if provider.in_viewport {
        if !present {
            return rsx! {};
        }
        return rsx! {
            ToastImpl { state }
        };
    }

    rsx! {
        ToastPortalSlot { state }
    }
}

#[component]
fn ToastPortalSlot(state: ToastSlotState) -> Element {
    let mut provider = use_context::<ToastProviderCtx>();
    // Sibling of <ToastViewport>: register into the provider's slot list only while `present` so
    // dismissed-and-reopened toasts append to the end, matching Radix Presence + createPortal.
    // On wasm, dioxus-core's `load_placeholders` instantiates dynamic nodes in a template in
    // reverse order, so inserting at index 0 during initial render preserves source order; SSR
    // walks templates forward.
    let slot_id = crate::id::use_instance_uid();
    let mut registered = use_hook(|| CopyValue::new(false));
    let slot_sig = use_hook(|| {
        let sig = Signal::new_in_scope(state.clone(), provider.scope_id);
        if state.present {
            let _ = provider.slots.try_write().map(|mut list| {
                if BROWSER {
                    list.insert(0, (slot_id, sig));
                } else {
                    list.push((slot_id, sig));
                }
            });
            registered.set(true);
        }
        sig
    });
    let _guard = use_hook(|| {
        CopyValue::new(SlotRegistrationGuard {
            id: slot_id,
            sig: slot_sig,
            slots: provider.slots,
        })
    });
    use_effect(use_reactive(&state, move |next_state| {
        ariadyne_foundation::hooks::set_if_changed(slot_sig, next_state.clone());
        if next_state.present && !*registered.peek() {
            let _ = provider
                .slots
                .try_write()
                .map(|mut list| list.push((slot_id, slot_sig)));
            registered.set(true);
        } else if !next_state.present && *registered.peek() {
            let _ = provider
                .slots
                .try_write()
                .map(|mut list| list.retain(|(id, _)| *id != slot_id));
            registered.set(false);
        }
    }));

    rsx! {}
}

#[component]
fn ToastImpl(state: ToastSlotState) -> Element {
    let mut provider = use_context::<ToastProviderCtx>();
    let viewport_scope = use_theme_scope_presentation();
    let surface = state
        .scope_presentation
        .as_ref()
        .or(viewport_scope.as_ref())
        .and_then(|s| s.surface);
    let bridged_surface = use_memo(use_reactive(&surface, |surface| surface));
    use_context_provider(|| BridgedSurfaceContext(bridged_surface.into()));
    let mut toast_el = use_signal(|| None::<HtmlElement>);
    let is_open_val = state.is_open;
    let open_sig = use_memo(use_reactive(&is_open_val, |is_open| is_open));
    let morph = use_morph(MorphCategory::Surfaces);
    let flow = use_flow_appearance(open_sig.into(), FlowAppearanceKind::Enter, None);

    // Match Radix Presence exit retention: keep <li> mounted until the CSS `v-toast-retain`
    // animation (`--flow-exit-duration`, 0.22s) finishes, or unmount immediately when quiet.
    #[cfg(target_arch = "wasm32")]
    {
        let mut exit_guard = use_hook(|| CopyValue::new(None::<(Option<Listener>, Option<Timer>)>));
        let on_exit = state.on_exit_complete;
        use_effect(move || {
            exit_guard.set(None);
            if open_sig() {
                return;
            }
            let Some(el) = toast_el() else {
                on_exit.call(());
                return;
            };
            let anim_name = el.computed("animation-name");
            if anim_name.is_empty()
                || anim_name == "none"
                || crate::motion::browser::flow::is_quiet(Some(&el))
                || dom::hidden()
            {
                let t = timer::after(0.0, move || on_exit.call(()));
                exit_guard.set(Some((None, Some(t))));
            } else {
                let target_el = el.clone();
                let l = dom::listen(&el, "animationend", move |e: web_sys::Event| {
                    let is_self = e
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                        .is_some_and(|n| n.is_same_node(Some(target_el.as_ref())));
                    if is_self {
                        on_exit.call(());
                    }
                });
                exit_guard.set(Some((Some(l), None)));
            }
        });
    }

    let _count_guard = use_hook(|| {
        let _ = provider.toast_count.try_write().map(|mut c| *c += 1);
        CopyValue::new(ToastCountGuard {
            count: provider.toast_count,
        })
    });

    let set_open = state.set_open;
    let handle_close = use_callback(move |()| {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(el) = toast_el.peek().as_ref()
                && let Some(active) = dom::document().and_then(|d| d.active_element())
                && el.contains(Some(&active))
                && let Some(vp) = provider.viewport.peek().as_ref()
            {
                let _ = vp.focus();
            }
        }
        set_open.call(false);
    });

    use_context_provider(|| ToastInteractiveCtx {
        on_close: handle_close,
    });

    // Auto-dismiss timer with pause/resume synchronization.
    #[cfg(target_arch = "wasm32")]
    {
        let mut active_timer = use_hook(|| CopyValue::new(None::<Timer>));
        let mut timer_start_ms = use_hook(|| CopyValue::new(0.0f64));
        let mut remaining_ms = use_hook(|| CopyValue::new(f64::INFINITY));
        let mut last_pause_gen = use_hook(|| CopyValue::new(*provider.pause_gen.peek()));
        let mut last_resume_gen = use_hook(|| CopyValue::new(*provider.resume_gen.peek()));
        let mut last_open = use_hook(|| CopyValue::new(false));
        let mut last_duration = use_hook(|| CopyValue::new(0.0f64));
        let on_pause = state.on_pause;
        let on_resume = state.on_resume;
        let lifetime = use_memo(use_reactive(&state.lifetime, |value| value));

        use_effect(move || {
            let is_open = open_sig();
            let effective = effective_duration(lifetime(), (provider.lifetime)());
            let p_gen = (provider.pause_gen)();
            let r_gen = (provider.resume_gen)();
            let paused = *provider.is_close_paused.peek();

            let open_changed = *last_open.peek() != is_open;
            let duration_changed = *last_duration.peek() != effective;

            if open_changed || duration_changed {
                last_open.set(is_open);
                last_duration.set(effective);
                active_timer.set(None);
                remaining_ms.set(effective);
                if is_open && effective.is_finite() && !paused {
                    timer_start_ms.set(dom::now());
                    active_timer.set(Some(timer::after(effective, move || {
                        handle_close.call(());
                    })));
                }
            }

            if p_gen != *last_pause_gen.peek() {
                last_pause_gen.set(p_gen);
                if active_timer.peek().is_some() {
                    let rem = remaining_after_pause(
                        *remaining_ms.peek(),
                        *timer_start_ms.peek(),
                        dom::now(),
                    );
                    remaining_ms.set(rem);
                    active_timer.set(None);
                }
                if let Some(cb) = on_pause {
                    cb.call(());
                }
            }

            if r_gen != *last_resume_gen.peek() {
                last_resume_gen.set(r_gen);
                if is_open && remaining_ms.peek().is_finite() {
                    let rem = *remaining_ms.peek();
                    if rem <= 0.0 {
                        handle_close.call(());
                    } else {
                        timer_start_ms.set(dom::now());
                        active_timer.set(Some(timer::after(rem, move || {
                            handle_close.call(());
                        })));
                    }
                }
                if let Some(cb) = on_resume {
                    cb.call(());
                }
            }
        });

        // Temporary live-region announcer mounted on document.body (matching Radix ToastAnnounce).
        let mut announcer_guard = use_hook(|| CopyValue::new(None::<AnnouncerGuard>));
        let announce_type = state.announce_type;
        let label_sig = provider.label;
        use_effect(move || {
            announcer_guard.set(None);
            let Some(el) = toast_el() else { return };
            let Some(doc) = dom::document() else { return };
            let Some(body) = doc.body() else { return };
            let Ok(span) = doc.create_element("span") else {
                return;
            };
            span.attr("role", "status");
            span.attr("aria-live", announce_type.aria_live());
            span.attr(
                "style",
                "position: absolute; border: 0px; width: 1px; height: 1px; padding: 0px; margin: -1px; overflow: hidden; clip: rect(0px, 0px, 0px, 0px); white-space: nowrap; word-wrap: normal;",
            );
            let _ = body.append_child(&span);

            let text = collect_announce_text(&el);
            let prefix = label_sig.peek().clone();
            let span_clone = span.clone();
            let delay_timer = timer::after(16.0, move || {
                if span_clone.text_content().unwrap_or_default().is_empty() {
                    span_clone.set_text_content(Some(&format!("{prefix} {}", text.join(""))));
                }
            });
            let remove_span = span.clone();
            let remove_timer = timer::after(1000.0, move || {
                remove_span.remove();
            });
            announcer_guard.set(Some(AnnouncerGuard {
                node: Some(span),
                _timer: Some(remove_timer),
                _delay_timer: Some(delay_timer),
            }));
        });
    }

    // Pointer swipe state (always operates on mounted `toast_el`, never `current_target()`).
    let pointer_start = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
    let swipe_delta = use_hook(|| Rc::new(Cell::new(None::<(f64, f64)>)));
    let suppress_click = use_hook(|| Rc::new(Cell::new(false)));
    let swipe_direction = (provider.swipe_direction)();

    #[cfg(target_arch = "wasm32")]
    let mut click_guard = use_hook(|| CopyValue::new(None::<Listener>));
    #[cfg(target_arch = "wasm32")]
    let sup_click_mount = suppress_click.clone();
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (&suppress_click, state.on_exit_complete);
    let on_mount = use_callback(move |event: MountedEvent| {
        let el = event
            .data()
            .downcast::<WebElement>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        #[cfg(target_arch = "wasm32")]
        {
            click_guard.set(None);
            if let Some(html_el) = el.as_ref() {
                let flag = sup_click_mount.clone();
                click_guard.set(Some(dom::listen_active(
                    html_el,
                    "click",
                    move |e: web_sys::Event| {
                        if flag.take() {
                            e.prevent_default();
                            e.stop_propagation();
                        }
                    },
                )));
            }
        }
        toast_el.set(el);
        morph.call(event.clone());
        flow.call(event);
    });

    let caller_keydown = state.onkeydown;
    let on_escape = state.on_escape_key_down;
    let onkeydown = use_callback(move |event: KeyboardEvent| {
        if let Some(cb) = caller_keydown {
            cb.call(event.clone());
        }
        if event.key() == Key::Escape && !is_key_default_prevented(&event) {
            if let Some(cb) = on_escape {
                cb.call(event.clone());
            }
            if !is_key_default_prevented(&event) {
                event.stop_propagation();
                handle_close.call(());
            }
        }
    });

    let caller_pdown = state.onpointerdown;
    let p_start_down = pointer_start.clone();
    let onpointerdown = use_callback(move |event: PointerEvent| {
        if let Some(cb) = caller_pdown {
            cb.call(event.clone());
        }
        if is_pointer_default_prevented(&event) {
            return;
        }
        if event.trigger_button() != Some(dioxus::html::input_data::MouseButton::Primary) {
            return;
        }
        let coords = event.client_coordinates();
        p_start_down.set(Some((coords.x, coords.y)));
    });

    let caller_pmove = state.onpointermove;
    let p_start_move = pointer_start.clone();
    let s_delta_move = swipe_delta.clone();
    let onpointermove = use_callback(move |event: PointerEvent| {
        if let Some(cb) = caller_pmove {
            cb.call(event.clone());
        }
        if is_pointer_default_prevented(&event) {
            return;
        }
        let Some((sx, sy)) = p_start_move.get() else {
            return;
        };
        let coords = event.client_coordinates();
        let dx = coords.x - sx;
        let dy = coords.y - sy;
        let direction = *provider.swipe_direction.peek();
        let (cx, cy) = clamp_swipe_delta(dx, dy, direction);
        let buffer = move_start_buffer(&event.pointer_type());
        let started = s_delta_move.get().is_some();

        if started {
            s_delta_move.set(Some((cx, cy)));
            apply_swipe_move(toast_el.peek().as_ref(), cx, cy);
        } else if is_delta_in_direction(cx, cy, direction, buffer) {
            s_delta_move.set(Some((cx, cy)));
            apply_swipe_start(toast_el.peek().as_ref(), event.pointer_id());
        } else if dx.abs() > buffer || dy.abs() > buffer {
            p_start_move.set(None);
        }
    });

    let caller_pup = state.onpointerup;
    let p_start_up = pointer_start.clone();
    let s_delta_up = swipe_delta.clone();
    let sup_click_up = suppress_click.clone();
    let onpointerup = use_callback(move |event: PointerEvent| {
        if let Some(cb) = caller_pup {
            cb.call(event.clone());
        }
        if is_pointer_default_prevented(&event) {
            return;
        }
        release_capture(toast_el.peek().as_ref(), event.pointer_id());
        let delta = s_delta_up.take();
        p_start_up.set(None);
        if let Some((cx, cy)) = delta {
            sup_click_up.set(true);
            let direction = *provider.swipe_direction.peek();
            let threshold = *provider.swipe_threshold.peek();
            if is_delta_in_direction(cx, cy, direction, threshold) {
                apply_swipe_end(toast_el.peek().as_ref(), cx, cy);
                set_open.call(false);
            } else {
                apply_swipe_cancel(toast_el.peek().as_ref());
            }
        }
    });

    let p_start_cancel = pointer_start;
    let s_delta_cancel = swipe_delta;
    let on_pointercancel = use_callback(move |event: PointerEvent| {
        release_capture(toast_el.peek().as_ref(), event.pointer_id());
        if s_delta_cancel.take().is_some() {
            apply_swipe_cancel(toast_el.peek().as_ref());
        }
        p_start_cancel.set(None);
    });

    let class = format!("v-toast{}", state.variant.modifier());
    let mut base = attributes!(li {
        class,
        "data-slot": "toast",
        "data-part": "root",
        "data-state": if state.is_open { "open" } else { "closed" },
        "data-swipe-direction": swipe_direction.as_str(),
        "data-appearance": state.appearance.map(ToastAppearance::as_str),
        "data-radix-collection-item": "",
        tabindex: "0",
        onmounted: on_mount,
        onkeydown: onkeydown,
        onpointerdown: onpointerdown,
        onpointermove: onpointermove,
        onpointerup: onpointerup,
        onpointercancel: on_pointercancel,
    });
    if let Some(ref origin_scope) = state.scope_presentation
        && viewport_scope.as_ref() != Some(origin_scope)
    {
        let mut inline_style = origin_scope.inline_style.clone();
        if let Some(surface) = origin_scope.surface {
            inline_style.push_str(&surface.inline_style());
        }
        base.extend(attributes!(li {
            "data-theme": origin_scope.theme_id.clone(),
            "data-variant": origin_scope.variant_id.clone(),
            "data-mode": origin_scope.mode.as_str(),
            "data-contrast": origin_scope.contrast.to_string(),
            "data-density": origin_scope.density.as_str(),
            "data-motion-policy": origin_scope.motion.as_str(),
            "data-flow": origin_scope.motion.data_flow_attr(),
            "data-motion": origin_scope.motion.data_motion_attr(),
            style: inline_style,
        }));
    }
    base.push(style("user-select", "none"));
    base.push(style("touch-action", "none"));
    let merged = merge(vec![base, state.attributes]);

    rsx! {
        li { ..merged,
            {state.children}
        }
    }
}

/// Concise heading inside a [`Toast`].
#[component]
pub fn ToastTitle(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-slot": "toast-title",
        "data-part": "title",
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Supporting sentence inside a [`Toast`].
#[component]
pub fn ToastDescription(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-slot": "toast-description",
        "data-part": "description",
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Follow-up action button inside a [`Toast`]. Clicking it dismisses the toast.
#[component]
pub fn ToastAction(
    /// Accessible description read by screen readers for this action.
    alt_text: String,
    /// Optional click handler run before dismissing the toast.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let interactive = use_context::<ToastInteractiveCtx>();
    let on_click = use_callback(move |event: MouseEvent| {
        if let Some(handler) = onclick {
            handler.call(event);
        }
        interactive.on_close.call(());
    });
    if alt_text.trim().is_empty() {
        return rsx! {};
    }

    let base = attributes!(button {
        "data-radix-toast-announce-exclude": "",
        "data-radix-toast-announce-alt": alt_text,
        "data-slot": "toast-action",
        "data-part": "action",
    });

    match r#as {
        Some(render) => {
            let mut slot_attrs = base;
            slot_attrs.extend(attributes!(button {
                r#type: "button",
                onclick: on_click,
            }));
            render.call(Slot {
                attributes: merge(vec![slot_attrs, attributes]),
                children,
            })
        }
        None => rsx! {
            Button {
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                onclick: on_click,
                attributes: merge(vec![base, attributes]),
                {children}
            }
        },
    }
}

/// Dismiss control inside a [`Toast`]. Defaults to a 44×44 ghost button with an `x` icon.
#[component]
pub fn ToastClose(
    /// Optional click handler run before dismissing the toast.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    #[props(default)] children: Option<Element>,
) -> Element {
    let interactive = use_context::<ToastInteractiveCtx>();
    let on_click = use_callback(move |event: MouseEvent| {
        if let Some(handler) = onclick {
            handler.call(event);
        }
        interactive.on_close.call(());
    });

    let base = attributes!(button {
        "data-radix-toast-announce-exclude": "",
        "data-slot": "toast-close",
        "data-part": "close",
        aria_label: "Dismiss",
    });

    match r#as {
        Some(render) => {
            let mut slot_attrs = base;
            slot_attrs.extend(attributes!(button {
                r#type: "button",
                onclick: on_click,
            }));
            render.call(Slot {
                attributes: merge(vec![slot_attrs, attributes]),
                children: children.unwrap_or_else(|| rsx! {}),
            })
        }
        None => {
            let mut btn_attrs = base;
            btn_attrs.push(style("min-width", "44px"));
            btn_attrs.push(style("min-height", "44px"));
            btn_attrs.push(style("padding", "0px"));
            rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    onclick: on_click,
                    attributes: merge(vec![btn_attrs, attributes]),
                    {children.unwrap_or_else(|| rsx! {
                        Icon { icon: icons::X, size: IconSize::Sm }
                    })}
                }
            }
        }
    }
}

/// Decorative status indicator chip inside a [`Toast`].
#[component]
pub fn ToastIndicator(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    #[props(default)] children: Option<Element>,
) -> Element {
    let base = attributes!(span {
        class: "v-toast__indicator",
        "data-slot": "toast-indicator",
        "aria-hidden": "true",
    });
    rsx! {
        span { ..merge(vec![base, attributes]),
            {children.unwrap_or_else(|| rsx! {
                Icon { icon: icons::CHECK, size: IconSize::Sm }
            })}
        }
    }
}

// Browser helpers.

#[cfg(target_arch = "wasm32")]
fn matches_hotkey(event: &web_sys::KeyboardEvent, hotkey: &[String]) -> bool {
    if hotkey.is_empty() {
        return false;
    }
    let code = event.code();
    let key = event.key();
    hotkey.iter().all(|part| match part.as_str() {
        "altKey" => event.alt_key(),
        "ctrlKey" => event.ctrl_key(),
        "metaKey" => event.meta_key(),
        "shiftKey" => event.shift_key(),
        other => code == other || key == other,
    })
}

#[cfg(target_arch = "wasm32")]
fn sorted_tabbable_candidates(viewport: &HtmlElement, backwards: bool) -> Vec<HtmlElement> {
    let Ok(items) = viewport.query_selector_all(r#"[data-slot="toast"]"#) else {
        return Vec::new();
    };
    let mut groups: Vec<Vec<HtmlElement>> = Vec::new();
    for i in 0..items.length() {
        let Some(item) = items.item(i).and_then(|n| n.dyn_into::<HtmlElement>().ok()) else {
            continue;
        };
        let mut group = vec![item.clone()];
        group.extend(crate::motion::focusable_descendants(&item));
        if backwards {
            group.reverse();
        }
        groups.push(group);
    }
    if !backwards {
        groups.reverse();
    }
    groups.into_iter().flatten().collect()
}

#[cfg(target_arch = "wasm32")]
fn focus_first(candidates: &[HtmlElement]) -> bool {
    let prev = dom::document().and_then(|d| d.active_element());
    for candidate in candidates {
        if prev
            .as_ref()
            .is_some_and(|p| p.is_same_node(Some(candidate.as_ref())))
        {
            return true;
        }
        let _ = candidate.focus();
        let now = dom::document().and_then(|d| d.active_element());
        if prev != now {
            return true;
        }
    }
    false
}

#[cfg(target_arch = "wasm32")]
fn handle_focus_proxy(event: FocusEvent, viewport: Option<&HtmlElement>, backwards: bool) {
    let Some(vp) = viewport else { return };
    let related = event
        .data()
        .downcast::<web_sys::FocusEvent>()
        .and_then(|fe| fe.related_target())
        .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
    let from_outside = !related.as_ref().is_some_and(|n| vp.contains(Some(n)));
    if from_outside {
        let candidates = sorted_tabbable_candidates(vp, backwards);
        focus_first(&candidates);
    }
}

#[cfg(target_arch = "wasm32")]
fn collect_announce_text(node: &web_sys::Node) -> Vec<String> {
    let mut out = Vec::new();
    let children = node.child_nodes();
    for i in 0..children.length() {
        let Some(child) = children.item(i) else {
            continue;
        };
        if child.node_type() == web_sys::Node::TEXT_NODE {
            if let Some(text) = child.text_content()
                && !text.is_empty()
            {
                out.push(text);
            }
        } else if child.node_type() == web_sys::Node::ELEMENT_NODE
            && let Ok(el) = child.dyn_into::<HtmlElement>()
        {
            let hidden = el.get_attribute("aria-hidden").is_some_and(|v| v == "true")
                || el.hidden()
                || el.computed("display") == "none";
            if hidden {
                continue;
            }
            if el
                .get_attribute("data-radix-toast-announce-exclude")
                .as_deref()
                == Some("")
            {
                if let Some(alt) = el.get_attribute("data-radix-toast-announce-alt")
                    && !alt.is_empty()
                {
                    out.push(alt);
                }
            } else {
                out.extend(collect_announce_text(&el));
            }
        }
    }
    out
}

#[cfg(not(target_arch = "wasm32"))]
fn handle_focus_proxy(_event: FocusEvent, _viewport: Option<&HtmlElement>, _backwards: bool) {}

fn apply_swipe_start(el: Option<&HtmlElement>, pointer_id: i32) {
    let Some(el) = el else { return };
    let _ = el.set_attribute("data-swipe", "start");
    let _ = js_sys::Reflect::get(el, &JsValue::from_str("setPointerCapture"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .map(|f| f.call1(el, &JsValue::from_f64(pointer_id as f64)));
}

fn release_capture(el: Option<&HtmlElement>, pointer_id: i32) {
    let Some(el) = el else { return };
    let has = js_sys::Reflect::get(el, &JsValue::from_str("hasPointerCapture"))
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .and_then(|f| f.call1(el, &JsValue::from_f64(pointer_id as f64)).ok())
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if has {
        let _ = js_sys::Reflect::get(el, &JsValue::from_str("releasePointerCapture"))
            .ok()
            .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
            .map(|f| f.call1(el, &JsValue::from_f64(pointer_id as f64)));
    }
}

fn apply_swipe_move(el: Option<&HtmlElement>, x: f64, y: f64) {
    let Some(el) = el else { return };
    let _ = el.set_attribute("data-swipe", "move");
    let _ = el
        .style()
        .set_property("--radix-toast-swipe-move-x", &format!("{x}px"));
    let _ = el
        .style()
        .set_property("--radix-toast-swipe-move-y", &format!("{y}px"));
}

fn apply_swipe_cancel(el: Option<&HtmlElement>) {
    let Some(el) = el else { return };
    let _ = el.set_attribute("data-swipe", "cancel");
    let style = el.style();
    let _ = style.remove_property("--radix-toast-swipe-move-x");
    let _ = style.remove_property("--radix-toast-swipe-move-y");
    let _ = style.remove_property("--radix-toast-swipe-end-x");
    let _ = style.remove_property("--radix-toast-swipe-end-y");
}

fn apply_swipe_end(el: Option<&HtmlElement>, x: f64, y: f64) {
    let Some(el) = el else { return };
    let _ = el.set_attribute("data-swipe", "end");
    let style = el.style();
    let _ = style.remove_property("--radix-toast-swipe-move-x");
    let _ = style.remove_property("--radix-toast-swipe-move-y");
    let _ = style.set_property("--radix-toast-swipe-end-x", &format!("{x}px"));
    let _ = style.set_property("--radix-toast-swipe-end-y", &format!("{y}px"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifetime_inherits_and_can_override_persistence_in_both_directions() {
        let default = ToastLifetime::default();
        let persistent = ToastLifetime::Persistent;
        assert_eq!(effective_duration(None, default), 5000.0);
        assert_eq!(effective_duration(Some(persistent), default), f64::INFINITY);
        assert_eq!(effective_duration(None, persistent), f64::INFINITY);
        assert_eq!(
            effective_duration(Some(ToastLifetime::from_secs(2)), persistent),
            2000.0
        );
        assert_eq!(
            effective_duration(Some(ToastLifetime::from_millis(0)), default),
            0.0
        );
        assert_eq!(
            effective_duration(Some(Duration::from_millis(2500).into()), default),
            2500.0
        );
    }

    #[test]
    fn remaining_after_pause_clamps_and_keeps_infinity() {
        assert_eq!(remaining_after_pause(5000.0, 100.0, 1300.0), 3800.0);
        assert_eq!(remaining_after_pause(500.0, 100.0, 900.0), 0.0);
        assert_eq!(
            remaining_after_pause(f64::INFINITY, 100.0, 900.0),
            f64::INFINITY
        );
    }

    #[test]
    fn clamp_swipe_delta_matches_radix_directions() {
        assert_eq!(
            clamp_swipe_delta(30.0, 12.0, ToastSwipeDirection::Right),
            (30.0, 0.0)
        );
        assert_eq!(
            clamp_swipe_delta(-30.0, 12.0, ToastSwipeDirection::Right),
            (0.0, 0.0)
        );
        assert_eq!(
            clamp_swipe_delta(-30.0, 12.0, ToastSwipeDirection::Left),
            (-30.0, 0.0)
        );
        assert_eq!(
            clamp_swipe_delta(30.0, 12.0, ToastSwipeDirection::Left),
            (0.0, 0.0)
        );
        assert_eq!(
            clamp_swipe_delta(12.0, 30.0, ToastSwipeDirection::Down),
            (0.0, 30.0)
        );
        assert_eq!(
            clamp_swipe_delta(12.0, -30.0, ToastSwipeDirection::Down),
            (0.0, 0.0)
        );
        assert_eq!(
            clamp_swipe_delta(12.0, -30.0, ToastSwipeDirection::Up),
            (0.0, -30.0)
        );
        assert_eq!(
            clamp_swipe_delta(12.0, 30.0, ToastSwipeDirection::Up),
            (0.0, 0.0)
        );
    }

    #[test]
    fn is_delta_in_direction_matches_radix_threshold() {
        assert!(is_delta_in_direction(
            51.0,
            10.0,
            ToastSwipeDirection::Right,
            50.0
        ));
        assert!(!is_delta_in_direction(
            50.0,
            10.0,
            ToastSwipeDirection::Right,
            50.0
        ));
        assert!(!is_delta_in_direction(
            51.0,
            60.0,
            ToastSwipeDirection::Right,
            50.0
        ));
        assert!(is_delta_in_direction(
            10.0,
            51.0,
            ToastSwipeDirection::Down,
            50.0
        ));
        assert!(!is_delta_in_direction(
            10.0,
            40.0,
            ToastSwipeDirection::Up,
            50.0
        ));
    }

    #[test]
    fn hotkey_label_strips_key_and_digit_prefixes() {
        assert_eq!(format_hotkey_label(&["F8"]), "F8");
        assert_eq!(format_hotkey_label(&["altKey", "KeyT"]), "alt+T");
        assert_eq!(format_hotkey_label(&["Digit1"]), "1");
    }

    #[test]
    fn move_start_buffer_matches_radix() {
        assert_eq!(move_start_buffer("touch"), 10.0);
        assert_eq!(move_start_buffer("mouse"), 2.0);
        assert_eq!(move_start_buffer("pen"), 2.0);
    }
}
