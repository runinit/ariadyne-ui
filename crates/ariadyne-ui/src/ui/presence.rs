//! Content that arrives and leaves instead of appearing and vanishing.
//!
//! Upstream finds removed children by their React key. Here the boundary is told: keep
//! [`MotionPresence`] mounted and set `present` to false to remove what is inside. Callers can
//! customize any [`PresencePreset`] via typed [`MotionInitial`], [`MotionTarget`], [`MotionExit`],
//! and [`MotionTransition`] overrides on [`MotionSurface`] while preserving reduced-motion and
//! Motion Off behavior.

use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        Channels, Surface,
        animation::{Ease, Transition},
        choreography::{self, Choreography},
        use_behaviour, use_choreography,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Keep a closing surface mounted until its animation finishes. An old exit
/// must not remove a surface that has since reopened.
#[cfg(feature = "overlays")]
pub(super) fn use_overlay_presence(open: Memo<bool>, force_mount: bool) -> Option<Callback<()>> {
    let mut mounted = use_signal(|| force_mount || *open.peek());
    use_effect(move || {
        if (force_mount || open()) && !*mounted.peek() {
            mounted.set(true);
        }
    });
    let on_exit_complete = use_callback(move |()| {
        if !force_mount && !*open.peek() {
            mounted.set(false);
        }
    });
    (force_mount || open() || mounted()).then_some(on_exit_complete)
}

/// Partial channel overrides for a [`MotionSurface`] pose.
///
/// Unspecified (`None`) channels inherit the selected [`PresencePreset`] or resting state.
/// Non-finite floats are ignored; `opacity` clamps to `0.0..=1.0`, `blur` clamps to `>= 0.0`,
/// and `clip` clamps to `0.0..=100.0`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionTarget {
    /// Element opacity (`0.0..=1.0`).
    pub opacity: Option<f64>,
    /// Horizontal offset in pixels (`--presence-x`).
    pub x: Option<f64>,
    /// Vertical offset in pixels (`--presence-y`).
    pub y: Option<f64>,
    /// Uniform scale multiplier (`--presence-scale`).
    pub scale: Option<f64>,
    /// Blur radius in pixels (`--presence-blur`, `>= 0.0`).
    pub blur: Option<f64>,
    /// Bottom clip percentage (`0.0..=100.0`).
    pub clip: Option<f64>,
}

impl MotionTarget {
    /// Returns an empty override that inherits every channel from the base pose.
    pub const fn new() -> Self {
        Self {
            opacity: None,
            x: None,
            y: None,
            scale: None,
            blur: None,
            clip: None,
        }
    }

    /// Sets the opacity channel (`0.0..=1.0`).
    pub const fn opacity(mut self, value: f64) -> Self {
        self.opacity = Some(value);
        self
    }

    /// Sets the horizontal pixel offset (`--presence-x`).
    pub const fn x(mut self, value: f64) -> Self {
        self.x = Some(value);
        self
    }

    /// Sets the vertical pixel offset (`--presence-y`).
    pub const fn y(mut self, value: f64) -> Self {
        self.y = Some(value);
        self
    }

    /// Sets the scale multiplier (`--presence-scale`).
    pub const fn scale(mut self, value: f64) -> Self {
        self.scale = Some(value);
        self
    }

    /// Sets the blur radius in pixels (`--presence-blur`).
    pub const fn blur(mut self, value: f64) -> Self {
        self.blur = Some(value);
        self
    }

    /// Sets the bottom clip inset percentage (`0.0..=100.0`).
    pub const fn clip(mut self, value: f64) -> Self {
        self.clip = Some(value);
        self
    }

    pub(crate) fn resolve(self, base: Channels) -> Channels {
        Channels {
            opacity: self
                .opacity
                .filter(|v| v.is_finite())
                .map_or(base.opacity, |v| v.clamp(0.0, 1.0)),
            x: self.x.filter(|v| v.is_finite()).unwrap_or(base.x),
            y: self.y.filter(|v| v.is_finite()).unwrap_or(base.y),
            scale: self.scale.filter(|v| v.is_finite()).unwrap_or(base.scale),
            blur: self
                .blur
                .filter(|v| v.is_finite())
                .map_or(base.blur, |v| v.max(0.0)),
            clip: self
                .clip
                .filter(|v| v.is_finite())
                .map_or(base.clip, |v| v.clamp(0.0, 100.0)),
        }
    }
}

/// Initial mount pose override for [`MotionSurface`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MotionInitial {
    /// Skips the entrance animation and mounts directly at the resolved `animate` target.
    Disabled,
    /// Starts from the given partial channel overrides merged over the preset's enter pose.
    Target(MotionTarget),
}

impl From<MotionTarget> for MotionInitial {
    fn from(target: MotionTarget) -> Self {
        Self::Target(target)
    }
}

/// Timing curve for a [`MotionTransition`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MotionCurve {
    /// Spring physics matching the motion solver.
    Spring {
        /// Spring stiffness (must be finite and positive; defaults to `360.0`).
        stiffness: f64,
        /// Spring damping (must be finite and non-negative; defaults to `32.0`).
        damping: f64,
        /// Spring mass (must be finite and positive; defaults to `0.85`).
        mass: f64,
    },
    /// Cubic Bézier tween with duration in seconds.
    Tween {
        /// Duration in seconds (clamped to `0.0..=5.0`).
        duration: f64,
        /// Cubic Bézier control points `[x1, y1, x2, y2]`.
        ease: [f64; 4],
    },
}

/// Typed transition override for [`MotionSurface`] entrances and exits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionTransition {
    /// Curve used to travel between poses.
    pub curve: MotionCurve,
    /// Optional delay in seconds (clamped to `0.0..=2.0`). When `None`, uses the surface's delay.
    pub delay: Option<f64>,
}

impl MotionTransition {
    /// Creates a spring transition with the given stiffness, damping, and mass.
    pub const fn spring(stiffness: f64, damping: f64, mass: f64) -> Self {
        Self {
            curve: MotionCurve::Spring {
                stiffness,
                damping,
                mass,
            },
            delay: None,
        }
    }

    /// Creates a cubic Bézier tween with `duration` in seconds and control points `ease`.
    pub const fn tween(duration: f64, ease: [f64; 4]) -> Self {
        Self {
            curve: MotionCurve::Tween { duration, ease },
            delay: None,
        }
    }

    /// Creates an instant transition arriving immediately with zero duration.
    pub const fn instant() -> Self {
        Self {
            curve: MotionCurve::Tween {
                duration: 0.0,
                ease: choreography::ease::ENTER,
            },
            delay: Some(0.0),
        }
    }

    /// Overrides the delay before this transition begins, in seconds (`0.0..=2.0`).
    pub const fn delay(mut self, seconds: f64) -> Self {
        self.delay = Some(seconds);
        self
    }

    pub(crate) fn to_internal(self, fallback_delay: f64) -> Transition {
        let base = match self.curve {
            MotionCurve::Spring {
                stiffness,
                damping,
                mass,
            } => {
                let s = if stiffness.is_finite() && stiffness > 0.0 {
                    stiffness
                } else {
                    choreography::spring::RESPONSIVE.0
                };
                let d = if damping.is_finite() && damping >= 0.0 {
                    damping
                } else {
                    choreography::spring::RESPONSIVE.1
                };
                let m = if mass.is_finite() && mass > 0.0 {
                    mass
                } else {
                    choreography::spring::RESPONSIVE.2
                };
                Transition::spring(s, d, m)
            }
            MotionCurve::Tween { duration, ease } => {
                let dur = if duration.is_finite() {
                    duration.clamp(0.0, 5.0)
                } else {
                    0.0
                };
                let valid_ease = if ease.iter().all(|v| v.is_finite()) {
                    [
                        ease[0].clamp(0.0, 1.0),
                        ease[1],
                        ease[2].clamp(0.0, 1.0),
                        ease[3],
                    ]
                } else {
                    choreography::ease::ENTER
                };
                Transition::tween(dur, valid_ease)
            }
        };
        let raw_delay = self.delay.unwrap_or(fallback_delay);
        let clamped_delay = if raw_delay.is_finite() {
            raw_delay.clamp(0.0, 2.0)
        } else {
            0.0
        };
        base.after(clamped_delay)
    }
}

/// Exit target and optional timing override for [`MotionSurface`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionExit {
    /// Partial channel overrides merged over the preset's exit pose.
    pub target: MotionTarget,
    /// Optional transition overriding the preset's exit duration, easing, and delay.
    pub transition: Option<MotionTransition>,
}

impl MotionExit {
    /// Creates an exit override targeting the given pose overrides.
    pub const fn new(target: MotionTarget) -> Self {
        Self {
            target,
            transition: None,
        }
    }

    /// Sets a custom exit transition.
    pub const fn transition(mut self, transition: MotionTransition) -> Self {
        self.transition = Some(transition);
        self
    }
}

impl From<MotionTarget> for MotionExit {
    fn from(target: MotionTarget) -> Self {
        Self::new(target)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SurfacePlan {
    mount_from: Channels,
    animate_target: Channels,
    enter_end: Channels,
    exit_end: Channels,
    enter_transition: Transition,
    exit_target: Channels,
    exit_transition: Transition,
}

#[allow(clippy::too_many_arguments)]
fn resolve_surface_plan(
    preset: PresencePreset,
    initial: Option<MotionInitial>,
    animate: Option<MotionTarget>,
    exit: Option<MotionExit>,
    transition: Option<MotionTransition>,
    delay: f64,
    exit_delay: f64,
    exit_duration: Option<f64>,
    timing: &Choreography,
    boundary_settled: bool,
) -> SurfacePlan {
    let (preset_enter, preset_exit) = preset.ends();
    let animate_target = animate.map_or(Channels::SHOWN, |t| t.resolve(Channels::SHOWN));
    let enter_end = match initial {
        Some(MotionInitial::Target(t)) => t.resolve(preset_enter),
        Some(MotionInitial::Disabled) | None => preset_enter,
    };
    let exit_end = exit.map_or(preset_exit, |e| e.target.resolve(preset_exit));

    let arrives =
        !timing.quiet && !matches!(initial, Some(MotionInitial::Disabled)) && boundary_settled;
    let mount_from = if arrives { enter_end } else { animate_target };

    let safe_delay = if delay.is_finite() {
        delay.max(0.0)
    } else {
        0.0
    };
    let enter_transition = if timing.quiet {
        Transition::INSTANT
    } else if let Some(custom) = transition {
        custom.to_internal(safe_delay)
    } else {
        timing.transition.after(safe_delay)
    };

    let (default_exit_dur, default_exit_ease) = preset.exit();
    let safe_exit_dur = exit_duration
        .filter(|s| s.is_finite())
        .map_or(default_exit_dur, |s| s.clamp(0.0, 2.0));
    let safe_exit_delay = if exit_delay.is_finite() {
        exit_delay.clamp(0.0, 0.6)
    } else {
        0.0
    };
    let (exit_target, exit_transition) = if timing.quiet {
        (animate_target, Transition::INSTANT)
    } else if let Some(custom) = exit.and_then(|e| e.transition) {
        (exit_end, custom.to_internal(safe_exit_delay))
    } else {
        (
            exit_end,
            Transition::tween(safe_exit_dur, default_exit_ease).after(safe_exit_delay),
        )
    };

    SurfacePlan {
        mount_from,
        animate_target,
        enter_end,
        exit_end,
        enter_transition,
        exit_target,
        exit_transition,
    }
}

/// How a [`MotionSurface`] arrives and leaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PresencePreset {
    /// Only fades.
    Fade,
    /// Rises into place and leaves upwards.
    #[default]
    Rise,
    /// Comes in from the side.
    Slide,
    /// Grows a little.
    Scale,
    /// Shrinks slightly into place.
    Settle,
    /// Comes into focus gently.
    Soften,
    /// Comes into focus from further out.
    Focus,
    /// Uncovers from the top.
    Mask,
}

impl PresencePreset {
    fn as_str(self) -> &'static str {
        match self {
            Self::Fade => "fade",
            Self::Rise => "rise",
            Self::Slide => "slide",
            Self::Scale => "scale",
            Self::Settle => "settle",
            Self::Soften => "soften",
            Self::Focus => "focus",
            Self::Mask => "mask",
        }
    }

    /// Where a surface comes from and where it goes.
    fn ends(self) -> (Channels, Channels) {
        let hidden = Channels {
            opacity: 0.0,
            ..Channels::SHOWN
        };
        match self {
            Self::Fade => (hidden, hidden),
            Self::Rise => (
                Channels { y: 10.0, ..hidden },
                Channels { y: -6.0, ..hidden },
            ),
            Self::Slide => (
                Channels { x: 16.0, ..hidden },
                Channels { x: -10.0, ..hidden },
            ),
            Self::Scale => (
                Channels {
                    scale: 0.96,
                    ..hidden
                },
                Channels {
                    scale: 0.985,
                    ..hidden
                },
            ),
            Self::Settle => (
                Channels {
                    y: 6.0,
                    scale: 1.04,
                    ..hidden
                },
                Channels {
                    y: -5.0,
                    scale: 0.94,
                    ..hidden
                },
            ),
            Self::Soften => (
                Channels {
                    y: 8.0,
                    blur: 5.0,
                    ..hidden
                },
                Channels {
                    y: -10.0,
                    blur: 6.0,
                    ..hidden
                },
            ),
            Self::Focus => (
                Channels {
                    y: 10.0,
                    scale: 1.015,
                    blur: 9.0,
                    ..hidden
                },
                Channels {
                    y: -8.0,
                    blur: 7.0,
                    ..hidden
                },
            ),
            Self::Mask => (
                Channels {
                    clip: 100.0,
                    ..hidden
                },
                Channels {
                    clip: 100.0,
                    ..hidden
                },
            ),
        }
    }

    /// Soft presets leave more slowly.
    fn exit(self) -> (f64, Ease) {
        match self {
            Self::Soften | Self::Focus | Self::Settle => (0.42, choreography::ease::SETTLE),
            _ => (choreography::duration::EXIT, choreography::ease::EXIT),
        }
    }
}

/// What a boundary tells the surfaces inside it.
#[derive(Clone, Copy)]
struct Boundary {
    present: ReadSignal<bool>,
    /// The boundary has rendered before, so what mounts now should be seen arriving.
    settled: CopyValue<bool>,
    /// Surfaces that still have to leave.
    surfaces: Signal<usize>,
}

/// Keeps its children on the page until the surfaces among them have left.
#[component]
pub fn MotionPresence(
    /// Whether the children should be there.
    present: ReadSignal<bool>,
    /// Also animate children that are there from the start.
    #[props(default)]
    initial: bool,
    children: Element,
) -> Element {
    let mut boundary = use_context_provider(|| Boundary {
        present,
        settled: CopyValue::new(initial),
        surfaces: Signal::new(0),
    });
    let mut mounted = use_signal(|| *present.peek());
    use_effect(move || {
        let next = present() || (boundary.surfaces)() > 0;
        if *mounted.peek() != next {
            mounted.set(next);
        }
        boundary.settled.set(true);
    });
    rsx! {
        if present() || mounted() {
            {children}
        }
    }
}

/// An element that arrives when mounted and, inside a [`MotionPresence`], leaves before it is removed.
#[component]
pub fn MotionSurface(
    #[props(default)] preset: PresencePreset,
    /// Optional initial pose override, or [`MotionInitial::Disabled`] to skip entrance motion.
    #[props(default)]
    initial: Option<MotionInitial>,
    /// Optional resting/target pose override merged over the shown state.
    #[props(default)]
    animate: Option<MotionTarget>,
    /// Optional exit pose and timing override merged over the preset's exit state.
    #[props(default)]
    exit: Option<MotionExit>,
    /// Optional entrance transition override.
    #[props(default)]
    transition: Option<MotionTransition>,
    /// Seconds to wait before arriving.
    #[props(default)]
    delay: f64,
    /// Seconds to wait before leaving, up to 0.6.
    #[props(default)]
    exit_delay: f64,
    /// Seconds to leave, up to 2.
    exit_duration: Option<f64>,
    /// Render as another element than a `div`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let timing = use_choreography();
    let boundary = try_use_context::<Boundary>();
    let present = use_memo(move || boundary.is_none_or(|boundary| (boundary.present)()));
    let initial_sig = use_memo(use_reactive((&initial,), |(v,)| v));
    let animate_sig = use_memo(use_reactive((&animate,), |(v,)| v));
    let exit_sig = use_memo(use_reactive((&exit,), |(v,)| v));
    let transition_sig = use_memo(use_reactive((&transition,), |(v,)| v));
    let mut surface = use_hook(|| CopyValue::new(None::<Surface>));
    let mut counted = use_hook(|| CopyValue::new(false));
    let mut count = move |on: bool| {
        if let Some(mut boundary) = boundary
            && counted.try_write().is_ok_and(|mut c| {
                let changed = *c != on;
                *c = on;
                changed
            })
        {
            let _ = boundary.surfaces.try_write().map(|mut surfaces| {
                *surfaces = if on {
                    surfaces.saturating_add(1)
                } else {
                    surfaces.saturating_sub(1)
                };
            });
        }
    };
    let left = use_callback(move |()| count(false));
    use_drop(move || count(false));

    let mount = use_behaviour(move |el| {
        let timing = *timing.peek();
        let settled = boundary.is_none_or(|boundary| *boundary.settled.peek());
        let plan = resolve_surface_plan(
            preset,
            *initial_sig.peek(),
            *animate_sig.peek(),
            *exit_sig.peek(),
            *transition_sig.peek(),
            delay,
            exit_delay,
            exit_duration,
            &timing,
            settled,
        );
        let next = Surface::with_rest(
            &el,
            plan.mount_from,
            plan.animate_target,
            plan.enter_end,
            plan.exit_end,
        );
        next.show_with(
            plan.animate_target,
            &timing,
            delay.max(0.0),
            Some(plan.enter_transition),
        );
        surface.set(Some(next));
        count(true);
    });
    let mut shown = use_hook(|| CopyValue::new(true));
    let mut last_animate = use_hook(|| CopyValue::new(animate));
    let mut last_transition = use_hook(|| CopyValue::new(transition));
    use_effect(move || {
        let (timing, present, cur_initial, cur_animate, cur_exit, cur_transition) = (
            timing(),
            present(),
            initial_sig(),
            animate_sig(),
            exit_sig(),
            transition_sig(),
        );
        let changed = shown.replace(present) != present;
        let animate_changed = last_animate.replace(cur_animate) != cur_animate;
        let transition_changed = last_transition.replace(cur_transition) != cur_transition;
        let surface = surface.peek();
        let Some(surface) = surface.as_ref().filter(|_| {
            changed || timing.quiet || (present && (animate_changed || transition_changed))
        }) else {
            return;
        };
        let plan = resolve_surface_plan(
            preset,
            cur_initial,
            cur_animate,
            cur_exit,
            cur_transition,
            delay,
            exit_delay,
            exit_duration,
            &timing,
            true,
        );
        if present {
            count(true);
            surface.show_with(
                plan.animate_target,
                &timing,
                delay.max(0.0),
                Some(plan.enter_transition),
            );
            return;
        }
        surface.to(plan.exit_target, plan.exit_transition, move || {
            left.call(())
        });
    });

    let leaving = !present();
    let mut base = attributes!(div {
        class: "v-motion-surface",
        "data-motion-surface": preset.as_str(),
        "data-motion-quiet": timing().quiet.then_some("true"),
        onmounted: mount,
    });
    if r#as.is_none() {
        base.extend(attributes!(div { "data-slot": "motion-surface" }));
    }
    let mut all = vec![base, attributes];
    if leaving {
        all.push(
            attributes!(div { "data-motion-exiting": "true", inert: true, aria_hidden: "true" }),
        );
    }
    let attributes = merge(all);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { div { ..attributes, {children} } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion::{Settings, animation::Curve};

    #[cfg(feature = "overlays")]
    #[test]
    fn stale_exit_after_reopen_does_not_unmount_the_next_close() {
        let mut dom = VirtualDom::new(|| {
            let open = use_signal(|| true);
            let visible = use_memo(move || *open.read());
            let finish = use_overlay_presence(visible, false);
            provide_context((open, finish));
            rsx! {}
        });
        dom.rebuild_in_place();
        let controls = consume_context::<(Signal<bool>, Option<Callback<()>>)>;
        let (mut open, finish) = dom.in_scope(ScopeId::APP, controls);
        let finish = finish.unwrap();
        dom.in_runtime(|| {
            open.set(false);
            open.set(true);
            finish.call(());
            open.set(false);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dom.in_scope(ScopeId::APP, controls).1.is_some());
        dom.in_runtime(|| finish.call(()));
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dom.in_scope(ScopeId::APP, controls).1.is_none());
    }

    fn active_timing() -> Choreography {
        Choreography::new(&Settings::default(), false)
    }

    fn quiet_timing() -> Choreography {
        Choreography::new(&Settings::default(), true)
    }

    #[test]
    fn default_plan_matches_all_eight_presets() {
        let timing = active_timing();
        let presets = [
            PresencePreset::Fade,
            PresencePreset::Rise,
            PresencePreset::Slide,
            PresencePreset::Scale,
            PresencePreset::Settle,
            PresencePreset::Soften,
            PresencePreset::Focus,
            PresencePreset::Mask,
        ];
        for preset in presets {
            let (enter, exit) = preset.ends();
            let (exit_dur, exit_ease) = preset.exit();
            let plan = resolve_surface_plan(
                preset, None, None, None, None, 0.0, 0.0, None, &timing, true,
            );
            assert_eq!(plan.mount_from, enter);
            assert_eq!(plan.animate_target, Channels::SHOWN);
            assert_eq!(plan.enter_end, enter);
            assert_eq!(plan.exit_end, exit);
            assert_eq!(plan.exit_target, exit);
            assert_eq!(plan.enter_transition, timing.transition.after(0.0));
            assert_eq!(
                plan.exit_transition,
                Transition::tween(exit_dur, exit_ease).after(0.0)
            );
        }
    }

    #[test]
    fn initial_disabled_and_partial_targets_merge_cleanly() {
        let timing = active_timing();
        let disabled = resolve_surface_plan(
            PresencePreset::Rise,
            Some(MotionInitial::Disabled),
            Some(MotionTarget::new().opacity(0.9).scale(1.05)),
            None,
            None,
            0.0,
            0.0,
            None,
            &timing,
            true,
        );
        assert_eq!(disabled.mount_from, disabled.animate_target);
        assert_eq!(disabled.animate_target.opacity, 0.9);
        assert_eq!(disabled.animate_target.scale, 1.05);
        assert_eq!(disabled.animate_target.y, 0.0);

        let partial = resolve_surface_plan(
            PresencePreset::Soften,
            Some(MotionTarget::new().y(24.0).into()),
            Some(MotionTarget::new().blur(1.5)),
            Some(
                MotionExit::new(MotionTarget::new().x(-18.0))
                    .transition(MotionTransition::tween(0.25, choreography::ease::EXIT).delay(0.1)),
            ),
            Some(MotionTransition::spring(220.0, 24.0, 1.0)),
            0.05,
            0.0,
            None,
            &timing,
            true,
        );
        // Preserves preset opacity=0 and blur=5 when only y is overridden.
        assert_eq!(partial.mount_from.y, 24.0);
        assert_eq!(partial.mount_from.opacity, 0.0);
        assert_eq!(partial.mount_from.blur, 5.0);
        assert_eq!(partial.animate_target.blur, 1.5);
        assert_eq!(partial.exit_target.x, -18.0);
        assert_eq!(partial.exit_target.blur, 6.0);
        assert_eq!(
            partial.enter_transition,
            Transition::spring(220.0, 24.0, 1.0).after(0.05)
        );
        assert_eq!(
            partial.exit_transition,
            Transition::tween(0.25, choreography::ease::EXIT).after(0.1)
        );
    }

    #[test]
    fn sanitizes_non_finite_and_out_of_range_values() {
        let target = MotionTarget::new()
            .opacity(2.5)
            .x(f64::NAN)
            .y(f64::INFINITY)
            .scale(f64::NEG_INFINITY)
            .blur(-3.0)
            .clip(140.0)
            .resolve(Channels::SHOWN);
        assert_eq!(target.opacity, 1.0);
        assert_eq!(target.x, 0.0);
        assert_eq!(target.y, 0.0);
        assert_eq!(target.scale, 1.0);
        assert_eq!(target.blur, 0.0);
        assert_eq!(target.clip, 100.0);

        let spring = MotionTransition::spring(-10.0, -5.0, 0.0)
            .delay(9.0)
            .to_internal(0.0);
        assert_eq!(
            spring.curve,
            Curve::Spring {
                stiffness: choreography::spring::RESPONSIVE.0,
                damping: choreography::spring::RESPONSIVE.1,
                mass: choreography::spring::RESPONSIVE.2,
            }
        );
        assert_eq!(spring.delay, 2.0);

        let tween = MotionTransition::tween(f64::NAN, [f64::NAN, 0.0, 1.5, 1.0])
            .delay(f64::NAN)
            .to_internal(0.2);
        assert_eq!(
            tween.curve,
            Curve::Tween {
                duration: 0.0,
                ease: choreography::ease::ENTER,
            }
        );
        assert_eq!(tween.delay, 0.0);

        assert!(MotionTransition::instant().to_internal(0.5).is_instant());
    }

    #[test]
    fn quiet_mode_snaps_both_enter_and_exit_to_animate_target() {
        let quiet = quiet_timing();
        let plan = resolve_surface_plan(
            PresencePreset::Rise,
            Some(MotionTarget::new().y(40.0).opacity(0.0).into()),
            Some(MotionTarget::new().opacity(0.85).y(2.0)),
            Some(
                MotionExit::new(MotionTarget::new().opacity(0.0).y(-20.0))
                    .transition(MotionTransition::tween(0.8, choreography::ease::EXIT)),
            ),
            Some(MotionTransition::spring(180.0, 18.0, 1.0)),
            0.2,
            0.3,
            Some(1.0),
            &quiet,
            true,
        );
        let expected = Channels {
            opacity: 0.85,
            y: 2.0,
            ..Channels::SHOWN
        };
        assert_eq!(plan.mount_from, expected);
        assert_eq!(plan.animate_target, expected);
        assert_eq!(plan.exit_target, expected);
        assert!(plan.enter_transition.is_instant());
        assert!(plan.exit_transition.is_instant());
    }
}
