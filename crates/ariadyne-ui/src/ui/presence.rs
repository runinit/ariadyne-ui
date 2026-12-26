//! Content that arrives and leaves instead of appearing and vanishing.
//!
//! Upstream finds removed children by their React key. Here the boundary is told: keep
//! [`MotionPresence`] mounted and set `present` to false to remove what is inside. The `initial`,
//! `animate`, `exit` and `transition` overrides of `MotionSurface` are dropped; upstream's own
//! components never use them.

use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{
        Channels, Surface,
        animation::{Ease, Transition},
        choreography, use_behaviour, use_choreography,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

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
        let (enter, exit) = preset.ends();
        let timing = *timing.peek();
        let arrives = !timing.quiet && boundary.is_none_or(|boundary| *boundary.settled.peek());
        let next = Surface::new(
            &el,
            if arrives { enter } else { Channels::SHOWN },
            enter,
            exit,
        );
        next.show(&timing, delay.max(0.0));
        surface.set(Some(next));
        count(true);
    });
    let mut shown = use_hook(|| CopyValue::new(true));
    use_effect(move || {
        let (timing, present) = (timing(), present());
        let changed = shown.replace(present) != present;
        let surface = surface.peek();
        let Some(surface) = surface.as_ref().filter(|_| changed || timing.quiet) else {
            return;
        };
        if present {
            count(true);
            surface.show(&timing, delay.max(0.0));
            return;
        }
        let (duration, ease) = preset.exit();
        let duration = exit_duration.map_or(duration, |seconds| seconds.clamp(0.0, 2.0));
        let (target, transition) = if timing.quiet {
            (Channels::SHOWN, Transition::INSTANT)
        } else {
            (
                preset.ends().1,
                Transition::tween(duration, ease).after(exit_delay.clamp(0.0, 0.6)),
            )
        };
        surface.to(target, transition, move || left.call(()));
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
