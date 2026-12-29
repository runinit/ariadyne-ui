use crate::{
    attributes::merge,
    motion::{
        browser::{
            dom::{ElementExt, Mutations, StyleExt},
            lane::LiveLane,
        },
        use_behaviour, use_choreography, use_motion_visibility,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::rc::Rc;

/// Arrow orientation of a [`LivingLink`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LivingLinkDirection {
    /// Diagonal external/accent arrow.
    #[default]
    UpRight,
    /// Horizontal forward arrow.
    Forward,
}

impl LivingLinkDirection {
    fn name(self) -> &'static str {
        match self {
            Self::UpRight => "up-right",
            Self::Forward => "forward",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Self::UpRight => "M5 15L15 5M6 5H15V14",
            Self::Forward => "M3 10H16M11 5L16 10L11 15",
        }
    }
}

/// Visual reveal style of a [`LivingLink`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LivingLinkTreatment {
    /// Drawn resting ink contour that extends on hover/focus.
    #[default]
    Contour,
    /// Underline sweeping from inline start.
    UnderlineStart,
    /// Underline sweeping from inline end.
    UnderlineEnd,
    /// Underline expanding from the centre.
    UnderlineCenter,
    /// Soft pigment wash rising upward.
    WashUp,
    /// Soft pigment wash sweeping across.
    WashAcross,
}

impl LivingLinkTreatment {
    fn name(self) -> &'static str {
        match self {
            Self::Contour => "contour",
            Self::UnderlineStart => "underline-start",
            Self::UnderlineEnd => "underline-end",
            Self::UnderlineCenter => "underline-center",
            Self::WashUp => "wash-up",
            Self::WashAcross => "wash-across",
        }
    }
}

/// Pigment hue used by wash treatments on [`LivingLink`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LivingLinkTone {
    /// Blue.
    #[default]
    Blue,
    /// Pink.
    Pink,
    /// Olive.
    Olive,
    /// Yellow.
    Yellow,
}

impl LivingLinkTone {
    fn name(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Pink => "pink",
            Self::Olive => "olive",
            Self::Yellow => "yellow",
        }
    }
}

fn has_aria_disabled(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|attr| {
        attr.name == "aria-disabled"
            && match &attr.value {
                dioxus::core::AttributeValue::Bool(v) => *v,
                dioxus::core::AttributeValue::Text(v) => v == "true",
                _ => false,
            }
    })
}

/// Watches an element and its ancestors for `[data-flow="off"]` or `[data-no-glide]`.
pub(crate) fn use_local_quiet() -> (crate::motion::Mount, ReadSignal<bool>) {
    let mut quiet = use_signal(|| false);
    let update = use_callback(move |next: bool| {
        if *quiet.peek() != next {
            quiet.set(next);
        }
    });
    let mount = use_behaviour(move |el| {
        let target: web_sys::Element = el.clone().into();
        let check = {
            let target = target.clone();
            move || {
                update.call(
                    target
                        .within(r#"[data-flow="off"],[data-no-glide]"#)
                        .is_some(),
                )
            }
        };
        check();
        let observer = Mutations::new(move |_| check())?;
        for ancestor in std::iter::once(target.clone()).chain(target.ancestors()) {
            observer.attributes(&ancestor, &["data-flow", "data-no-glide"]);
        }
        Some(observer)
    });
    (mount, quiet.into())
}

/// A native link with an original ink contour, underline reveal, or pigment wash.
#[component]
pub fn LivingLink(
    /// Destination URL. Omitted from the rendered anchor when `disabled`.
    #[props(into)]
    href: String,
    /// Keeps an announced, unavailable label without navigation or tab stop.
    #[props(default)]
    disabled: ReadSignal<bool>,
    #[props(default)] direction: LivingLinkDirection,
    #[props(default)] treatment: LivingLinkTreatment,
    #[props(default)] tone: LivingLinkTone,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let choreography = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let (watch_quiet, local_quiet) = use_local_quiet();
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut lane = use_signal(|| None::<Rc<LiveLane>>);

    let mount_lane = use_behaviour(move |el| {
        let target = el.clone();
        let live = Rc::new(LiveLane::new(0.0, move |value| {
            target.style_to("--link-motion", &value.clamp(0.0, 1.0).to_string());
        }));
        lane.set(Some(live.clone()));
        struct Guard(Rc<LiveLane>, Signal<Option<Rc<LiveLane>>>);
        impl Drop for Guard {
            fn drop(&mut self) {
                self.0.stop();
                let _ = self.1.try_write().map(|mut slot| *slot = None);
            }
        }
        Some(Guard(live, lane))
    });

    let aria_disabled = has_aria_disabled(&attributes);
    let blocked = disabled() || aria_disabled;
    let active = !blocked && (hovered() || focused());
    let still = choreography().quiet || local_quiet() || !stage().enabled || !stage().in_view;
    let transition = choreography().transition;

    use_effect(use_reactive(
        (&active, &still, &transition),
        move |(active, still, transition)| {
            let Some(live) = lane() else { return };
            let target = if active { 1.0 } else { 0.0 };
            if still {
                live.jump(target);
            } else {
                live.to(target, transition, || {});
            }
        },
    ));

    let mut base = attributes!(a {
        class: "v-living-link",
        href: (!blocked).then_some(href),
        role: blocked.then_some("link"),
        "data-slot": "living-link",
        "data-direction": direction.name(),
        "data-treatment": treatment.name(),
        "data-tone": tone.name(),
        "data-active": active,
        "data-quiet": still,
        aria_disabled: blocked.then_some("true"),
        tabindex: blocked.then_some("-1"),
        onmounted: move |event: MountedEvent| {
            watch_vis.call(event.clone());
            watch_quiet.call(event.clone());
            mount_lane.call(event);
        },
        onpointerenter: move |event: PointerEvent| {
            if event.data().pointer_type() != "touch" {
                hovered.set(true);
            }
        },
        onpointerleave: move |_| hovered.set(false),
        onfocus: move |_| focused.set(true),
        onblur: move |_| focused.set(false),
    });
    if blocked || onclick.is_some() {
        base.extend(attributes!(a {
            onclick: move |event: MouseEvent| {
                if *disabled.peek() || aria_disabled {
                    event.prevent_default();
                    event.stop_propagation();
                } else if let Some(onclick) = onclick {
                    onclick.call(event);
                }
            },
        }));
    }
    let arrow_path = direction.path();
    rsx! {
        a { ..merge(vec![base, attributes]),
            span { class: "v-living-link__words",
                {children}
                svg {
                    class: "v-living-link__ink",
                    view_box: "0 0 120 12",
                    preserve_aspect_ratio: "none",
                    "aria-hidden": "true",
                    path { d: "M2 8C22 3 37 11 58 7S94 9 118 4" }
                }
            }
            span { class: "v-living-link__arrow", aria_hidden: "true",
                span { class: "v-living-link__arrow-window",
                    svg { "data-arrow": "outgoing", view_box: "0 0 20 20",
                        path { d: arrow_path }
                    }
                    svg { "data-arrow": "incoming", view_box: "0 0 20 20",
                        path { d: arrow_path }
                    }
                }
            }
        }
    }
}
