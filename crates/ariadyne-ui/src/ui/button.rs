//! Upstream says "full width" twice, as `variant="block"` and as `fullWidth`; only `full_width` is
//! kept.

use super::{MotionPresence, MotionSurface, PresencePreset, Spinner};
pub use crate::surface::ControlRadius;
use crate::surface::SurfaceStyle;
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{MorphCategory, use_flow_press, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Emphasis and meaning of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// The main action.
    #[default]
    Default,
    /// The one action that should stand out most.
    Accent,
    /// An alternative of similar weight.
    Secondary,
    /// A quiet action without a surface.
    Ghost,
    /// A quiet action with an outline.
    Outline,
    /// An action that destroys something.
    Danger,
}

/// Height and text size of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonSize {
    /// Fits next to text fields.
    #[default]
    Default,
    /// For dense rows.
    Sm,
    /// For a page's main action.
    Lg,
}

/// Silhouette of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonShape {
    /// Fully rounded ends.
    #[default]
    Pill,
    /// A choice that holds a layout of its own.
    Card,
}

/// Native HTML `type` attribute for a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonType {
    /// Regular action button (`type="button"`).
    #[default]
    Button,
    /// Form submission button (`type="submit"`).
    Submit,
    /// Form reset button (`type="reset"`).
    Reset,
}

impl ButtonType {
    /// Native HTML attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Submit => "submit",
            Self::Reset => "reset",
        }
    }
}

/// Starts an action.
#[component]
pub fn Button(
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    shape: Option<ButtonShape>,
    /// Corners, when they should differ from the shape's.
    radius: Option<ControlRadius>,
    /// Explicit corner geometry and face treatment (supports cut and asymmetric corners).
    surface: Option<SurfaceStyle>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows an indicator and ignores clicks. The button stays focusable and readable.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    #[props(default)] disabled: ReadSignal<bool>,
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Does not run while the button is disabled or loading.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Buttons);
    let press = use_flow_press();
    let is_disabled = disabled();
    let busy = loading();
    let blocked = is_disabled || busy;
    let card = shape == Some(ButtonShape::Card);
    let class = [
        "v-btn",
        match variant {
            ButtonVariant::Default => "",
            ButtonVariant::Accent => "-accent",
            ButtonVariant::Secondary => "-secondary",
            ButtonVariant::Ghost => "-ghost",
            ButtonVariant::Outline => "-outline",
            ButtonVariant::Danger => "-danger",
        },
        match size {
            ButtonSize::Default => "",
            ButtonSize::Sm => "-sm",
            ButtonSize::Lg => "-lg",
        },
        if card { "-card" } else { "" },
        if full_width { "-block" } else { "" },
    ];
    let class = class
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    let mut base = attributes!(button {
        class,
        "data-slot": "button",
        "data-part": "root",
        "data-r": card.then_some("12"),
        "data-control-shape": shape.map(|shape| if shape == ButtonShape::Card { "card" } else { "pill" }),
        "data-state": if is_disabled { "disabled" } else if busy { "busy" } else { "rest" },
        aria_busy: busy.then_some("true"),
        aria_disabled: blocked.then_some("true"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event);
        },
    });
    let effective_surface = surface.or_else(|| radius.map(SurfaceStyle::from));
    let has_cut_face = effective_surface.is_some_and(SurfaceStyle::uses_polygon_face);
    if let Some(s) = effective_surface {
        let surface_style = s.inline_style();
        if s.uses_polygon_face() {
            base.extend(attributes!(button {
                "data-surface-corners": "cut",
                "data-surface-cut": "true",
                "data-morph": "none",
                "data-stable-hit": "",
                style: surface_style,
            }));
        } else if s.corners.is_asymmetric() {
            base.extend(attributes!(button {
                "data-surface-corners": "asymmetric",
                "data-morph": "none",
                "data-stable-hit": "",
                style: surface_style,
            }));
        } else {
            if s.corners.is_uniform_square() {
                base.extend(attributes!(button {
                    "data-surface-corners": "square",
                }));
            }
            if s.disables_morph() {
                base.extend(attributes!(button {
                    "data-morph": "none",
                    "data-stable-hit": "",
                }));
            }
            base.extend(attributes!(button {
                style: surface_style,
            }));
        }
    }
    if blocked || onclick.is_some() {
        base.extend(attributes!(button {
            onclick: move |event: MouseEvent| {
                if *disabled.peek() || *loading.peek() {
                    // A slotted link would otherwise still navigate.
                    event.prevent_default();
                    event.stop_propagation();
                } else if let Some(onclick) = onclick {
                    onclick.call(event);
                }
            },
        }));
    }
    match r#as {
        None => base.extend(attributes!(button {
            r#type: r#type.as_str(),
            disabled: is_disabled
        })),
        Some(_) if is_disabled => base.extend(attributes!(button { tabindex: "-1" })),
        Some(_) => {}
    }

    let children = rsx! {
        if has_cut_face {
            span {
                class: "v-surface-face",
                "data-slot": "surface-face",
                aria_hidden: "true",
                span { class: "v-surface-face__fill" }
                span { class: "v-surface-face__stroke" }
            }
        }
        MotionPresence { present: loading,
            MotionSurface {
                preset: PresencePreset::Scale,
                r#as: move |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                class: "v-btn__loading",
                "data-slot": "button-loading",
                aria_hidden: "true",
                {loading_indicator.unwrap_or_else(|| rsx! { ButtonIndicator {} })}
            }
        }
        {children}
    };
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { button { ..attributes, {children} } },
    }
}

/// The spinner a loading [`Button`] shows. Use it inside a custom indicator.
#[component]
pub fn ButtonIndicator(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(span { "data-slot": "button-indicator", "data-part": "indicator", "data-label": "", aria_hidden: "true" });
    rsx! {
        Spinner { attributes: merge(vec![base, attributes]) }
    }
}
