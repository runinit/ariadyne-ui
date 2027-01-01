//! Replayable micro-interactions for [`super::icon::Icon`] and a state-aware disclosure chevron.
//!
//! [`AnimatedIcon`] shares the SVG markup and stroke/part painter with [`super::icon::Icon`].
//! Because Dioxus cannot spread JSX children onto `<svg>`, upstream's `children` prop is omitted.
//! Caller `attributes` (including `class` and `style`) forward to the inner SVG, matching
//! upstream.

use super::icon::{
    IconData, IconEase, IconGlyph, IconSize, IconTone, IconTreatment, icons,
    motion::{self, Frame, Painter, Part, Pose},
};
use crate::{
    attributes::merge,
    motion::{
        animation::Transition,
        browser::{
            dom::{self, ElementExt, Listener, Mutations, StyleExt},
            frame::{self, Ticker},
            lane::LiveLane,
            timer::{self, Timer},
        },
        geometry::js_round,
        use_choreography, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::RefCell, f64::consts::PI, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, FocusEvent, HtmlElement, KeyboardEvent, PointerEvent};

const BROWSER: bool = cfg!(target_arch = "wasm32");

/// Motion preset applied by [`AnimatedIcon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconMotion {
    /// Choose the icon's semantic action recipe by name.
    #[default]
    Auto,
    /// Damped rotational shake.
    Tremor,
    /// Stroke dash reveal across all geometry elements.
    Draw,
    /// Continuous 360-degree linear rotation.
    Spin,
    /// Directional translate along the icon's natural axis.
    Bounce,
    /// Brief scale dip and recovery.
    Validation,
    /// Single outward scale pulse.
    Pulse,
    /// Disable motion while keeping the icon markup.
    None,
}

impl IconMotion {
    /// The `data-preset` value rendered on the host element.
    pub fn preset_name(self) -> &'static str {
        match self {
            Self::Auto => "semantic",
            Self::Tremor => "tremor",
            Self::Draw => "draw",
            Self::Spin => "spin",
            Self::Bounce => "bounce",
            Self::Validation => "validation",
            Self::Pulse => "pulse",
            Self::None => "none",
        }
    }
}

/// Resting orientation of a [`StateChevron`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StateChevronDirection {
    /// Points down when closed and rotates 180 degrees when open.
    #[default]
    Down,
    /// Points right when closed and rotates 90 degrees when open.
    Right,
}

/// Clamp `amplitude` to `0.0..=3.0`, defaulting non-finite values to `1.0`.
pub(crate) fn clamp_amplitude(amplitude: f64) -> f64 {
    if amplitude.is_finite() {
        amplitude.clamp(0.0, 3.0)
    } else {
        1.0
    }
}

/// Clamp `duration` (in seconds) to `0.08..=10.0`, returning `None` when absent or non-finite.
pub(crate) fn clamp_duration(duration: Option<f64>) -> Option<f64> {
    duration
        .filter(|seconds| seconds.is_finite())
        .map(|seconds| seconds.clamp(0.08, 10.0))
}

/// Whether this preset + icon combination loops continuously while running.
pub(crate) fn is_looping(preset: IconMotion, icon: &IconData) -> bool {
    preset == IconMotion::Spin
        || (preset == IconMotion::Auto && matches!(icon.name(), "loader" | "loader-circle"))
}

/// Resolve the rotation angle (in degrees) of a [`StateChevron`].
pub(crate) fn state_chevron_angle(expanded: bool, direction: StateChevronDirection) -> f64 {
    if !expanded {
        0.0
    } else if direction == StateChevronDirection::Right {
        90.0
    } else {
        180.0
    }
}

/// Compute the SVG transform/draw frame for an [`AnimatedIcon`] at normalized `progress`.
pub(crate) fn preset_frame(
    preset: IconMotion,
    icon: &IconData,
    progress: f64,
    amplitude: f64,
) -> Frame {
    let p = if progress.is_finite() {
        progress.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let amount = clamp_amplitude(amplitude);
    if amount == 0.0 || preset == IconMotion::None {
        return Frame::new();
    }
    if preset == IconMotion::Auto {
        return motion::frame(icon, p, amount);
    }
    let (dx, dy) = motion::direction(icon);
    let (dx, dy) = if dx != 0.0 || dy != 0.0 {
        (dx, dy)
    } else {
        (1.0, 0.0)
    };
    let pulse = (PI * p).sin() * amount;
    let pose = match preset {
        IconMotion::Draw => Pose::draw(p),
        IconMotion::Spin => Pose::transform(format!("rotate({} 12 12)", 360.0 * p)),
        IconMotion::Tremor => Pose::transform(format!(
            "rotate({} 12 12)",
            (p * PI * 5.0).sin() * (1.0 - p) * 9.0 * amount
        )),
        IconMotion::Bounce => Pose::transform(format!(
            "translate({} {})",
            3.0 * pulse * dx,
            3.0 * pulse * dy
        )),
        IconMotion::Validation => {
            let scale = 1.0 - 0.15 * (p * PI * 2.0).sin() * (1.0 - p) * amount;
            Pose::transform(motion::about((12.0, 12.0), &format!("scale({scale})")))
        }
        IconMotion::Pulse => {
            let scale = 1.0 + 0.12 * pulse;
            Pose::transform(motion::about((12.0, 12.0), &format!("scale({scale})")))
        }
        IconMotion::Auto | IconMotion::None => return Frame::new(),
    };
    vec![(Part::Glyph, pose)]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PendingClick {
    Pointer,
    Keyboard,
}

struct InteractionGuard {
    _listeners: Vec<Listener>,
    _window_listeners: Rc<RefCell<Vec<Listener>>>,
    _mutations: Option<dom::AncestorWatch>,
    _release: Rc<RefCell<Option<Timer>>>,
}

impl Drop for InteractionGuard {
    fn drop(&mut self) {
        self._release.borrow_mut().take();
        self._window_listeners.borrow_mut().clear();
    }
}

struct AnimGuard {
    anim: Option<AnimKind>,
    painter: Rc<RefCell<Painter>>,
}

enum AnimKind {
    Once(LiveLane),
    Loop(#[expect(dead_code, reason = "stops repeating when dropped")] Ticker),
}

impl Drop for AnimGuard {
    fn drop(&mut self) {
        // Stop frame updates before restoring written SVG attributes.
        if let Some(AnimKind::Once(lane)) = self.anim.take() {
            lane.stop();
        }
        self.painter.borrow_mut().restore();
    }
}

fn attach_interactions(
    host: &HtmlElement,
    resume: bool,
    on_allowed: Callback<bool>,
    on_hovered: Callback<bool>,
    on_focused: Callback<bool>,
    on_replay: Callback<()>,
) -> InteractionGuard {
    let host_el: DomElement = host.clone().into();
    let node = host_el.within(motion::CONTROL).unwrap_or(host_el);
    let sync = {
        let node = node.clone();
        move || on_allowed.call(motion::allows_motion(&node))
    };
    let allowed = motion::allows_motion(&node);
    on_allowed.call(allowed);
    if resume && allowed {
        // Focus and hover may have changed while the interaction listeners were detached.
        on_focused.call(node.is(":focus-within"));
        on_hovered.call(
            node.is(":hover") && dom::media("(hover: hover)").is_some_and(|media| media.matches()),
        );
    }

    let pending: Rc<RefCell<Option<PendingClick>>> = Rc::default();
    let release: Rc<RefCell<Option<Timer>>> = Rc::default();
    let window_listeners: Rc<RefCell<Vec<Listener>>> = Rc::default();
    let queue_release = {
        let pending = pending.clone();
        let release = release.clone();
        let window_listeners = window_listeners.clone();
        move || {
            release.borrow_mut().take();
            window_listeners.borrow_mut().clear();
            let pending = pending.clone();
            let release_slot = release.clone();
            *release.borrow_mut() = Some(timer::after(0.0, move || {
                *pending.borrow_mut() = None;
                release_slot.borrow_mut().take();
            }));
        }
    };
    let arm_pointer_release = {
        let pending = pending.clone();
        let window_listeners = window_listeners.clone();
        let queue_release = queue_release.clone();
        move || {
            let mut list = window_listeners.borrow_mut();
            if !list.is_empty() {
                return;
            }
            if let Some(window) = dom::window() {
                list.push(dom::listen(&window, "pointerup", {
                    let pending = pending.clone();
                    let queue_release = queue_release.clone();
                    move |_: PointerEvent| {
                        if *pending.borrow() == Some(PendingClick::Pointer) {
                            queue_release();
                        }
                    }
                }));
                list.push(dom::listen(&window, "pointercancel", {
                    let pending = pending.clone();
                    let window_listeners = window_listeners.clone();
                    move |_: PointerEvent| {
                        if *pending.borrow() == Some(PendingClick::Pointer) {
                            *pending.borrow_mut() = None;
                            window_listeners.borrow_mut().clear();
                        }
                    }
                }));
                list.push(dom::listen(&window, "blur", {
                    let queue_release = queue_release.clone();
                    move |_: web_sys::Event| {
                        queue_release();
                    }
                }));
            }
        }
    };
    let start_replay = {
        let node = node.clone();
        move || {
            if motion::allows_motion(&node) {
                on_replay.call(());
            }
        }
    };

    let listeners = vec![
        dom::listen(&node, "pointerenter", {
            let node = node.clone();
            move |event: PointerEvent| {
                if event.pointer_type() != "touch" {
                    on_hovered.call(motion::allows_motion(&node));
                }
            }
        }),
        dom::listen(&node, "pointerleave", move |_: PointerEvent| {
            on_hovered.call(false);
        }),
        dom::listen(&node, "focusin", {
            let node = node.clone();
            move |_: FocusEvent| {
                on_focused.call(motion::allows_motion(&node));
            }
        }),
        dom::listen(&node, "focusout", {
            let node = node.clone();
            move |event: FocusEvent| {
                let related = event.related_target();
                if !node.contains(related.as_ref().and_then(|t| t.dyn_ref())) {
                    on_focused.call(false);
                }
            }
        }),
        dom::listen(&node, "pointerdown", {
            let pending = pending.clone();
            let release = release.clone();
            let arm_pointer_release = arm_pointer_release.clone();
            let start_replay = start_replay.clone();
            move |event: PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                release.borrow_mut().take();
                *pending.borrow_mut() = Some(PendingClick::Pointer);
                arm_pointer_release();
                start_replay();
            }
        }),
        dom::listen(&node, "keydown", {
            let pending = pending.clone();
            let release = release.clone();
            let start_replay = start_replay.clone();
            move |event: KeyboardEvent| {
                let key = event.key();
                if event.repeat() || (key != "Enter" && key != " ") {
                    return;
                }
                release.borrow_mut().take();
                *pending.borrow_mut() = Some(PendingClick::Keyboard);
                start_replay();
            }
        }),
        dom::listen(&node, "keyup", {
            let pending = pending.clone();
            let queue_release = queue_release.clone();
            move |event: KeyboardEvent| {
                let key = event.key();
                if (key == "Enter" || key == " ")
                    && *pending.borrow() == Some(PendingClick::Keyboard)
                {
                    queue_release();
                }
            }
        }),
        dom::listen(&node, "click", {
            let pending = pending.clone();
            let release = release.clone();
            let window_listeners = window_listeners.clone();
            move |_: web_sys::Event| {
                if pending.borrow().is_some() {
                    *pending.borrow_mut() = None;
                    release.borrow_mut().take();
                    window_listeners.borrow_mut().clear();
                    return;
                }
                start_replay();
            }
        }),
    ];

    let mutations = motion::watch_control(&node, sync);
    InteractionGuard {
        _listeners: listeners,
        _window_listeners: window_listeners,
        _mutations: mutations,
        _release: release,
    }
}

fn start_animation(
    host: &HtmlElement,
    preset: IconMotion,
    icon: IconData,
    amount: f64,
    seconds: Option<f64>,
    ease: IconEase,
) -> Option<AnimGuard> {
    let svg = host.query_selector("[data-slot=icon]").ok().flatten()?;
    let painter = Rc::new(RefCell::new(Painter::new(&svg, amount, move |p| {
        preset_frame(preset, &icon, p, amount)
    })));
    let looping = is_looping(preset, &icon);
    let period = seconds.unwrap_or(if looping { 1.35 } else { 0.55 });
    let anim = if looping {
        let period_ms = period * 1000.0;
        painter.borrow_mut().paint(0.0);
        let painter = painter.clone();
        let ticker = frame::repeat(move |elapsed| {
            let p = (js_round(elapsed) / period_ms).fract();
            painter.borrow_mut().paint(p);
        });
        AnimKind::Loop(ticker)
    } else {
        let lane = LiveLane::new(0.0, {
            let painter = painter.clone();
            move |progress| painter.borrow_mut().paint(progress)
        });
        lane.jump(0.0);
        let restore_painter = painter.clone();
        lane.to(1.0, Transition::tween(period, ease.curve()), move || {
            restore_painter.borrow_mut().restore();
        });
        AnimKind::Once(lane)
    };
    Some(AnimGuard {
        anim: Some(anim),
        painter,
    })
}

#[derive(Clone, PartialEq)]
struct AnimKey {
    preset: IconMotion,
    running: bool,
    icon: IconData,
    amount: f64,
    seconds: Option<f64>,
    ease: IconEase,
    active: Option<bool>,
    replay: u64,
}

/// Replayable micro-interactions for the full Cojeev icon library.
///
/// Inside an interactive control (button, link, summary, tab, checkbox, label, etc.), hover, focus
/// and press replay the motion automatically. Pass `active` to drive a processing state directly.
#[component]
pub fn AnimatedIcon(
    /// One of [`icons`].
    icon: IconData,
    /// Motion family. Defaults to [`IconMotion::Auto`] (semantic recipe by icon name).
    #[props(default)]
    preset: IconMotion,
    /// Explicitly run or suppress the animation instead of following pointer/focus interaction.
    #[props(default)]
    active: ReadSignal<Option<bool>>,
    /// Strength multiplier, clamped to `0.0..=3.0`. Zero suppresses movement.
    #[props(default = 1.0)]
    amplitude: f64,
    /// Duration in seconds, clamped to `0.08..=10.0`.
    #[props(default)]
    duration: Option<f64>,
    /// Easing curve for non-looping animations.
    #[props(default)]
    ease: IconEase,
    #[props(default)] size: IconSize,
    #[props(default)] treatment: IconTreatment,
    #[props(default)] tone: IconTone,
    stroke_width: Option<f64>,
    #[props(extends = GlobalAttributes, extends = svg)] attributes: Vec<Attribute>,
) -> Element {
    let (watch_vis, visibility) = use_motion_visibility();
    let stage = visibility();
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut allowed = use_signal(|| stage.enabled);
    let mut replay = use_signal(|| 0u64);
    let mut replay_active = use_signal(|| false);

    let seconds = clamp_duration(duration);
    let amount = clamp_amplitude(amplitude);

    let on_allowed = use_callback(move |next: bool| {
        if *allowed.peek() != next {
            allowed.set(next);
        }
        if !next {
            if *hovered.peek() {
                hovered.set(false);
            }
            if *focused.peek() {
                focused.set(false);
            }
            if *replay_active.peek() {
                replay_active.set(false);
            }
        }
    });
    let on_hovered = use_callback(move |next: bool| {
        if *hovered.peek() != next {
            hovered.set(next);
        }
    });
    let on_focused = use_callback(move |next: bool| {
        if *focused.peek() != next {
            focused.set(next);
        }
    });
    let on_replay = use_callback(move |()| {
        let next = *replay.peek() + 1;
        replay.set(next);
        replay_active.set(true);
    });
    let end_replay = use_callback(move |()| {
        if *replay_active.peek() {
            replay_active.set(false);
        }
    });

    let mut replay_timer = use_hook(|| CopyValue::new(None::<Timer>));
    use_effect(use_reactive(
        (&replay, &replay_active, &seconds),
        move |(replay_sig, active_sig, secs)| {
            let _ = replay_sig();
            let is_active = active_sig();
            replay_timer.set(None);
            if !BROWSER || !is_active {
                return;
            }
            let ms = secs.unwrap_or(0.55) * 1000.0;
            replay_timer.set(Some(timer::after(ms, move || end_replay.call(()))));
        },
    ));

    let mut interaction = use_hook(|| CopyValue::new(None::<InteractionGuard>));
    use_effect(use_reactive(&stage.enabled, move |enabled| {
        interaction.set(None);
        if !enabled {
            on_allowed.call(false);
            return;
        }
        let Some(el) = host() else { return };
        let resume = !*allowed.peek();
        interaction.set(Some(attach_interactions(
            &el, resume, on_allowed, on_hovered, on_focused, on_replay,
        )));
    }));

    let active_value = active();
    let permitted = allowed() && stage.enabled && stage.in_view && amount > 0.0;
    let running =
        permitted && active_value.unwrap_or_else(|| hovered() || focused() || replay_active());
    let replay_count = replay();

    let key = AnimKey {
        preset,
        running,
        icon,
        amount,
        seconds,
        ease,
        active: active_value,
        replay: replay_count,
    };
    let mut anim = use_hook(|| CopyValue::new(None::<AnimGuard>));
    use_effect(use_reactive(&key, move |key| {
        anim.set(None);
        let Some(el) = host() else { return };
        if !BROWSER || key.preset == IconMotion::None || !key.running {
            return;
        }
        anim.set(start_animation(
            &el,
            key.preset,
            key.icon,
            key.amount,
            key.seconds,
            key.ease,
        ));
    }));

    let mount = use_callback(move |event: MountedEvent| {
        watch_vis.call(event.clone());
        let element = event.data().downcast::<DomElement>().cloned();
        host.set(element.map(|el| el.unchecked_into()));
    });

    let animated_attr = (running && preset != IconMotion::None).then_some("true");
    let replay_attr = (replay_count > 0).then(|| replay_count.to_string());

    rsx! {
        span {
            class: "v-animated-icon",
            "data-slot": "animated-icon",
            "data-preset": preset.preset_name(),
            "data-icon-replay": replay_attr,
            "data-animated": animated_attr,
            onmounted: mount,
            span {
                IconGlyph {
                    icon,
                    size,
                    treatment,
                    tone,
                    stroke_width,
                    attributes,
                }
            }
        }
    }
}

fn set_rotation(el: &HtmlElement, deg: f64) {
    if deg == 0.0 {
        el.style_to("transform", "none");
    } else {
        el.style_to("transform", &format!("rotate({deg}deg)"));
    }
}

/// One real disclosure cue; quiet motion still updates the direction immediately.
///
/// Omit `open` to follow the nearest ancestor trigger's `aria-expanded` or `data-state` attribute.
#[component]
pub fn StateChevron(
    /// Explicit open state. Omit to observe the nearest ancestor `[aria-expanded]` or `[data-state]`.
    #[props(default)]
    open: ReadSignal<Option<bool>>,
    /// Resting orientation.
    #[props(default)]
    direction: StateChevronDirection,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let choreography = use_choreography();
    let mut host = use_signal(|| None::<HtmlElement>);
    let mut inner = use_signal(|| None::<HtmlElement>);
    let mut native_open = use_signal(|| false);

    let on_native_open = use_callback(move |next: bool| {
        if *native_open.peek() != next {
            native_open.set(next);
        }
    });

    let mut observer = use_hook(|| CopyValue::new(None::<Mutations>));
    use_effect(move || {
        observer.set(None);
        if !BROWSER || open().is_some() {
            return;
        }
        let Some(el) = host() else { return };
        let Some(trigger) = el
            .parent_element()
            .and_then(|parent| parent.within("[aria-expanded],[data-state]"))
        else {
            return;
        };
        let sync = {
            let trigger = trigger.clone();
            move || {
                let expanded = trigger.get_attribute("aria-expanded").as_deref() == Some("true")
                    || trigger.get_attribute("data-state").as_deref() == Some("open");
                on_native_open.call(expanded);
            }
        };
        sync();
        if let Some(changes) = Mutations::new(move |_| sync()) {
            changes.attributes(&trigger, &["data-state", "aria-expanded"]);
            observer.set(Some(changes));
        }
    });

    let expanded = open().unwrap_or_else(|| *native_open.read());
    let target = state_chevron_angle(expanded, direction);
    let quiet = choreography().quiet;
    let transition = choreography().transition;

    let mut lane = use_hook(|| CopyValue::new(None::<LiveLane>));
    let mut mounted_el = use_hook(|| CopyValue::new(None::<HtmlElement>));
    use_effect(use_reactive(
        (&inner, &target, &quiet, &transition),
        move |(inner_sig, target, quiet, transition)| {
            let Some(el) = inner_sig() else {
                lane.set(None);
                mounted_el.set(None);
                return;
            };
            let is_new = mounted_el.peek().as_ref() != Some(&el);
            if is_new {
                let target_el = el.clone();
                let live = LiveLane::new(target, move |deg| set_rotation(&target_el, deg));
                set_rotation(&el, target);
                mounted_el.set(Some(el));
                lane.set(Some(live));
                return;
            }
            if let Some(live) = lane.peek().as_ref() {
                if quiet {
                    live.jump(target);
                } else {
                    live.to(target, transition, || {});
                }
            }
        },
    ));

    let mount_host = use_callback(move |event: MountedEvent| {
        let element = event.data().downcast::<DomElement>().cloned();
        host.set(element.map(|el| el.unchecked_into()));
    });
    let mount_inner = use_callback(move |event: MountedEvent| {
        let element = event.data().downcast::<DomElement>().cloned();
        inner.set(element.map(|el| el.unchecked_into()));
    });

    let base = attributes!(span {
        class: "v-state-chevron",
        "data-slot": "state-chevron",
        "data-open": expanded,
        "aria-hidden": "true",
        onmounted: mount_host,
    });
    let icon = if direction == StateChevronDirection::Right {
        icons::CHEVRON_RIGHT
    } else {
        icons::CHEVRON_DOWN
    };

    rsx! {
        span { ..merge(vec![base, attributes]),
            span {
                style: if target == 0.0 {
                    "transform:none"
                } else if direction == StateChevronDirection::Right {
                    "transform:rotate(90deg)"
                } else {
                    "transform:rotate(180deg)"
                },
                onmounted: mount_inner,
                IconGlyph { icon, size: IconSize::Sm }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_names_map_auto_to_semantic() {
        assert_eq!(IconMotion::Auto.preset_name(), "semantic");
        assert_eq!(IconMotion::Tremor.preset_name(), "tremor");
        assert_eq!(IconMotion::Draw.preset_name(), "draw");
        assert_eq!(IconMotion::Spin.preset_name(), "spin");
        assert_eq!(IconMotion::Bounce.preset_name(), "bounce");
        assert_eq!(IconMotion::Validation.preset_name(), "validation");
        assert_eq!(IconMotion::Pulse.preset_name(), "pulse");
        assert_eq!(IconMotion::None.preset_name(), "none");
    }

    #[test]
    fn amplitude_and_duration_are_clamped_and_reject_non_finite() {
        assert_eq!(clamp_amplitude(f64::NAN), 1.0);
        assert_eq!(clamp_amplitude(f64::INFINITY), 1.0);
        assert_eq!(clamp_amplitude(-2.0), 0.0);
        assert_eq!(clamp_amplitude(0.5), 0.5);
        assert_eq!(clamp_amplitude(9.0), 3.0);

        assert_eq!(clamp_duration(None), None);
        assert_eq!(clamp_duration(Some(f64::NAN)), None);
        assert_eq!(clamp_duration(Some(f64::NEG_INFINITY)), None);
        assert_eq!(clamp_duration(Some(0.01)), Some(0.08));
        assert_eq!(clamp_duration(Some(1.2)), Some(1.2));
        assert_eq!(clamp_duration(Some(42.0)), Some(10.0));
    }

    #[test]
    fn looping_applies_only_to_spin_and_auto_loaders() {
        assert!(is_looping(IconMotion::Spin, &icons::HEART));
        assert!(is_looping(IconMotion::Auto, &icons::LOADER));
        assert!(is_looping(IconMotion::Auto, &icons::LOADER_CIRCLE));
        assert!(!is_looping(IconMotion::Auto, &icons::CHECK));
        assert!(!is_looping(IconMotion::Pulse, &icons::LOADER));
        assert!(!is_looping(IconMotion::None, &icons::LOADER));
    }

    #[test]
    fn state_chevron_angles_follow_direction_and_open() {
        assert_eq!(state_chevron_angle(false, StateChevronDirection::Down), 0.0);
        assert_eq!(
            state_chevron_angle(false, StateChevronDirection::Right),
            0.0
        );
        assert_eq!(
            state_chevron_angle(true, StateChevronDirection::Down),
            180.0
        );
        assert_eq!(
            state_chevron_angle(true, StateChevronDirection::Right),
            90.0
        );
    }

    #[test]
    fn preset_frames_follow_direction_and_suppress_when_still() {
        assert_eq!(
            preset_frame(IconMotion::None, &icons::CHECK, 0.5, 1.0),
            vec![]
        );
        assert_eq!(
            preset_frame(IconMotion::Pulse, &icons::HEART, 0.5, 0.0),
            vec![]
        );

        let draw = preset_frame(IconMotion::Draw, &icons::CAMERA, 0.4, 1.0);
        assert_eq!(draw, vec![(Part::Glyph, Pose::draw(0.4))]);

        let spin = preset_frame(IconMotion::Spin, &icons::HEART, 0.25, 1.0);
        assert_eq!(
            spin,
            vec![(Part::Glyph, Pose::transform("rotate(90 12 12)".into()))]
        );

        // Directional bounce uses the icon direction, falling back to (1, 0) when neutral.
        let bounce_up = preset_frame(IconMotion::Bounce, &icons::UPLOAD, 0.5, 1.0);
        assert_eq!(
            bounce_up,
            vec![(Part::Glyph, Pose::transform("translate(0 -3)".into()))]
        );
        let bounce_neutral = preset_frame(IconMotion::Bounce, &icons::HEART, 0.5, 1.0);
        assert_eq!(
            bounce_neutral,
            vec![(Part::Glyph, Pose::transform("translate(3 0)".into()))]
        );

        let pulse = preset_frame(IconMotion::Pulse, &icons::HEART, 0.5, 1.0);
        assert_eq!(
            pulse,
            vec![(
                Part::Glyph,
                Pose::transform("translate(12 12) scale(1.12) translate(-12 -12)".into())
            )]
        );
    }
}
