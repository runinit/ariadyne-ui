//! Portraits, identity rows and participant groups with artwork, initials fallback and independent
//! shape and accent choices.
//!
//! Upstream defines `"sm"` in both `variant` and `size`; only [`AvatarSize::Sm`] is kept.
//!
//! [`Avatar`], [`AvatarImage`] and [`AvatarFallback`] implement Radix's avatar state machine
//! directly rather than wrapping `dioxus_primitives::avatar`, which always emits `role="img"` and
//! `data-state`, injects a default `"??"` span, sets inline dimensions and an `id` on `<img>`, and
//! mounts `<img>` while still loading.

use super::{Button, ButtonType, ButtonVariant};
use crate::{
    attributes::merge,
    motion::{MorphCategory, use_morph},
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;

#[cfg(target_arch = "wasm32")]
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

/// Accent and corner treatment of an [`Avatar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarVariant {
    /// Neutral beige surface.
    #[default]
    Default,
    /// Rounded square corners.
    Square,
    /// Solid pink accent.
    Pink,
    /// Solid yellow accent.
    Yellow,
    /// Solid olive accent.
    Olive,
    /// Solid blue accent.
    Blue,
    /// High-contrast ink surface.
    Ink,
}

impl AvatarVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Square => "-square",
            Self::Pink => "-pink",
            Self::Yellow => "-yellow",
            Self::Olive => "-olive",
            Self::Blue => "-blue",
            Self::Ink => "-ink",
        }
    }
}

/// Dimensions and initials scale of an [`Avatar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarSize {
    /// Standard 40px portrait.
    #[default]
    Default,
    /// Compact 28px portrait.
    Sm,
    /// Large 110px portrait.
    Lg,
}

impl AvatarSize {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Sm => "-sm",
            Self::Lg => "-lg",
        }
    }
}

/// Independent silhouette override for an [`Avatar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AvatarShape {
    /// Circular frame.
    Circle,
    /// Soft rounded-square frame.
    Rounded,
    /// Organic pebble frame.
    Pebble,
}

impl AvatarShape {
    fn as_str(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Rounded => "rounded",
            Self::Pebble => "pebble",
        }
    }
}

/// Loading lifecycle state of an [`AvatarImage`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarImageLoadingStatus {
    /// No image check has completed yet.
    #[default]
    Idle,
    /// The browser is fetching or decoding the image.
    Loading,
    /// The image loaded with non-zero dimensions.
    Loaded,
    /// No source was given or the image failed to load.
    Error,
}

#[derive(Clone, Copy)]
struct AvatarContext {
    status: Signal<AvatarImageLoadingStatus>,
}

/// Displays a user portrait with image loading and fallback initials.
#[component]
pub fn Avatar(
    #[props(default)] variant: AvatarVariant,
    #[props(default)] size: AvatarSize,
    /// Independent shape override (`circle`, `rounded` or `pebble`).
    shape: Option<AvatarShape>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Controls);
    let status = use_signal(AvatarImageLoadingStatus::default);
    use_context_provider(|| AvatarContext { status });

    let class = ["v-avatar", variant.class(), size.class()]
        .into_iter()
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>()
        .join(" ");

    let base = attributes!(span {
        class,
        "data-slot": "avatar",
        "data-part": "root",
        "data-avatar-shape": shape.map(AvatarShape::as_str),
        onmounted: morph,
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Groups overlapping [`Avatar`] portraits in a horizontal row.
#[component]
pub fn AvatarGroup(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-avatar-stack",
        "data-slot": "avatar-group",
        "data-part": "group",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Positions an [`AvatarEdit`] badge relative to its [`Avatar`].
#[component]
pub fn AvatarWrapper(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-avatar-wrap",
        "data-slot": "avatar-wrapper",
        "data-part": "wrapper",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Stationary 44px button for editing an [`Avatar`]'s artwork.
#[component]
pub fn AvatarEdit(
    /// Disables the edit button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Invoked when activated while enabled.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(button {
        class: "v-edit",
        aria_label: "Edit avatar",
        "data-stable-hit": "",
        "data-flow": "off",
        "data-slot": "avatar-edit",
        "data-part": "edit",
    });
    rsx! {
        Button {
            r#type: ButtonType::Button,
            variant: ButtonVariant::Secondary,
            disabled,
            onclick,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

/// Hexagonal avatar tile for compact team or contributor clusters.
#[component]
pub fn AvatarHex(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Controls);
    let base = attributes!(span {
        class: "v-hex",
        "data-slot": "avatar-hex",
        "data-part": "hex",
        onmounted: morph,
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Groups overlapping [`AvatarHex`] tiles and an optional [`AvatarMore`] count.
#[component]
pub fn AvatarHexGroup(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-hexgroup",
        "data-slot": "avatar-hex-group",
        "data-part": "hex-group",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Displays the remaining participant count inside an [`AvatarHexGroup`].
#[component]
pub fn AvatarMore(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-more",
        "data-slot": "avatar-more",
        "data-part": "more",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

fn find_text_attr(attrs: &[Attribute], target: &str) -> Option<String> {
    attrs.iter().find_map(|attr| {
        if !attr.name.eq_ignore_ascii_case(target) {
            return None;
        }
        match &attr.value {
            AttributeValue::Text(value) => Some(value.clone()),
            _ => None,
        }
    })
}

/// Evaluates whether a preloaded image is loaded, errored or still pending.
#[cfg(any(target_arch = "wasm32", test))]
fn status_from_image_flags(complete: bool, natural_width: f64) -> AvatarImageLoadingStatus {
    if !complete {
        AvatarImageLoadingStatus::Loading
    } else if natural_width > 0.0 {
        AvatarImageLoadingStatus::Loaded
    } else {
        AvatarImageLoadingStatus::Error
    }
}

#[cfg(target_arch = "wasm32")]
struct ImageLoader {
    element: web_sys::Element,
    on_load: Closure<dyn FnMut()>,
    on_error: Closure<dyn FnMut()>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for ImageLoader {
    fn drop(&mut self) {
        let _ = self
            .element
            .remove_event_listener_with_callback("load", self.on_load.as_ref().unchecked_ref());
        let _ = self
            .element
            .remove_event_listener_with_callback("error", self.on_error.as_ref().unchecked_ref());
    }
}

#[cfg(target_arch = "wasm32")]
fn image_status(element: &web_sys::Element) -> AvatarImageLoadingStatus {
    let complete = js_sys::Reflect::get(element, &"complete".into())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let natural_width = js_sys::Reflect::get(element, &"naturalWidth".into())
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    status_from_image_flags(complete, natural_width)
}

/// Preloads an image and renders `<img>` only once it loads successfully.
#[component]
pub fn AvatarImage(
    /// Image source URL or data URI.
    #[props(default)]
    src: Option<String>,
    /// Alternative text for the image. Pass `""` when adjacent text names the person.
    #[props(default)]
    alt: Option<String>,
    /// Called whenever the image loading lifecycle status changes.
    on_loading_status_change: Option<EventHandler<AvatarImageLoadingStatus>>,
    #[props(extends = GlobalAttributes, extends = img)] attributes: Vec<Attribute>,
) -> Element {
    let ctx: AvatarContext = use_context();
    let mut status_signal = ctx.status;
    let mut prev_status = use_signal(AvatarImageLoadingStatus::default);

    let report_status = use_callback(move |next: AvatarImageLoadingStatus| {
        if *status_signal.peek() != next {
            status_signal.set(next);
        }
        if *prev_status.peek() != next {
            prev_status.set(next);
            if let Some(handler) = on_loading_status_change {
                handler.call(next);
            }
        }
    });

    let cross_origin = find_text_attr(&attributes, "crossorigin");
    let referrer_policy = find_text_attr(&attributes, "referrerpolicy");
    let src_for_effect = src.clone();

    #[cfg(target_arch = "wasm32")]
    let loader_slot = use_hook(|| Rc::new(RefCell::new(None::<ImageLoader>)));
    #[cfg(target_arch = "wasm32")]
    let generation = use_hook(|| Rc::new(Cell::new(0_u64)));

    #[cfg(target_arch = "wasm32")]
    {
        let loader_slot = Rc::clone(&loader_slot);
        let generation = Rc::clone(&generation);
        use_effect(use_reactive!(|(
            src_for_effect,
            cross_origin,
            referrer_policy,
        )| {
            loader_slot.borrow_mut().take();
            let current_gen = generation.get().wrapping_add(1);
            generation.set(current_gen);

            let Some(url) = src_for_effect.filter(|value| !value.is_empty()) else {
                report_status.call(AvatarImageLoadingStatus::Error);
                return;
            };

            let Some(document) = web_sys::window().and_then(|window| window.document()) else {
                return;
            };
            let Ok(element) = document.create_element("img") else {
                report_status.call(AvatarImageLoadingStatus::Error);
                return;
            };

            let gen_load = Rc::clone(&generation);
            let el_load = element.clone();
            let on_load = Closure::new(move || {
                if gen_load.get() == current_gen {
                    report_status.call(image_status(&el_load));
                }
            });
            let gen_error = Rc::clone(&generation);
            let on_error = Closure::new(move || {
                if gen_error.get() == current_gen {
                    report_status.call(AvatarImageLoadingStatus::Error);
                }
            });

            let _ =
                element.add_event_listener_with_callback("load", on_load.as_ref().unchecked_ref());
            let _ = element
                .add_event_listener_with_callback("error", on_error.as_ref().unchecked_ref());

            if let Some(policy) = referrer_policy.as_deref() {
                let _ = element.set_attribute("referrerpolicy", policy);
            }
            if let Some(origin) = cross_origin.as_deref() {
                let _ = element.set_attribute("crossorigin", origin);
            }
            let _ = element.set_attribute("src", &url);

            let immediate = image_status(&element);
            *loader_slot.borrow_mut() = Some(ImageLoader {
                element,
                on_load,
                on_error,
            });
            report_status.call(immediate);
        }));
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (src_for_effect, cross_origin, referrer_policy, report_status);
    }

    use_drop(move || {
        #[cfg(target_arch = "wasm32")]
        {
            generation.set(generation.get().wrapping_add(1));
            loader_slot.borrow_mut().take();
        }
        let _ = status_signal.try_write().map(|mut status| {
            *status = AvatarImageLoadingStatus::Idle;
        });
    });

    if (ctx.status)() != AvatarImageLoadingStatus::Loaded {
        return rsx! {};
    }

    let base = attributes!(img {
        "data-slot": "avatar-image",
        src,
        alt,
    });
    rsx! {
        img { ..merge(vec![base, attributes]) }
    }
}

/// Renders initials or substitute content while the [`AvatarImage`] has not loaded.
#[component]
pub fn AvatarFallback(
    /// Optional delay in milliseconds before showing fallback content.
    delay_ms: Option<u32>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx: AvatarContext = use_context();
    let mut can_render = use_signal(move || delay_ms.is_none());

    #[cfg(target_arch = "wasm32")]
    let timer_slot =
        use_hook(|| Rc::new(RefCell::new(None::<crate::motion::browser::timer::Timer>)));

    #[cfg(target_arch = "wasm32")]
    {
        let timer_slot = Rc::clone(&timer_slot);
        let reveal = use_callback(move |()| {
            can_render.set(true);
        });
        use_effect(use_reactive!(|delay_ms| {
            timer_slot.borrow_mut().take();
            match delay_ms {
                None => can_render.set(true),
                Some(ms) => {
                    can_render.set(false);
                    let timer = crate::motion::browser::timer::after(f64::from(ms), move || {
                        reveal.call(());
                    });
                    *timer_slot.borrow_mut() = Some(timer);
                }
            }
        }));
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = &mut can_render;
    }

    if !can_render() || (ctx.status)() == AvatarImageLoadingStatus::Loaded {
        return rsx! {};
    }

    let base = attributes!(span {
        "data-slot": "avatar-fallback",
        "data-part": "fallback",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::{AvatarImageLoadingStatus, status_from_image_flags};

    #[test]
    fn image_flags_map_to_loading_loaded_or_error() {
        assert_eq!(
            status_from_image_flags(false, 0.0),
            AvatarImageLoadingStatus::Loading
        );
        assert_eq!(
            status_from_image_flags(false, 160.0),
            AvatarImageLoadingStatus::Loading
        );
        assert_eq!(
            status_from_image_flags(true, 160.0),
            AvatarImageLoadingStatus::Loaded
        );
        assert_eq!(
            status_from_image_flags(true, 0.0),
            AvatarImageLoadingStatus::Error
        );
    }
}
