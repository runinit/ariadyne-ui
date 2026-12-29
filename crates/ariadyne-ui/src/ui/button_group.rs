//! Groups related actions and optionally tracks one selected item.
//!
//! [`ButtonGroup`] coordinates single-selection state for [`ButtonGroupItem`] children through
//! `aria-pressed` and `data-state="on" | "off"`, and mounts both `use_flow_group` and
//! `use_morph(MorphCategory::Nav)` so the active surface glides smoothly between items.
//! [`ButtonGroupUtility`] and [`ButtonGroupUtilityItem`] group adjacent icon actions that do not
//! share selection state.

use super::{
    Button, ButtonShape, ButtonSize, ButtonType, ButtonVariant, ControlRadius, IconButton,
    IconButtonSize, IconButtonVariant,
};
use crate::{
    attributes::{AsChild, merge},
    motion::{FlowOptions, MorphCategory, use_flow_group, use_morph},
    surface::{SurfaceRole, SurfaceStyle, surface_attributes, use_resolved_surface},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

#[derive(Clone, Copy)]
struct ButtonGroupContext {
    surface: Memo<Option<SurfaceStyle>>,
    value: Memo<Option<String>>,
    change: Callback<String>,
}

/// Groups related buttons and tracks one selected value.
#[component]
pub fn ButtonGroup(
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    /// Controlled selected item value.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    /// Initial selected item value when uncontrolled.
    #[props(default)]
    default_value: Option<String>,
    /// Called with an item's value whenever the user activates it.
    #[props(default)]
    on_value_change: Option<Callback<String>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let surface = use_resolved_surface(surface, None, SurfaceRole::Action);
    let group_surface = use_memo(use_reactive(&surface, |surface| surface));
    let mut local = use_signal(move || default_value.clone());
    let current = use_memo(move || value().or_else(|| local.read().clone()));
    let change = use_callback(move |next: String| {
        if value.peek().is_none() {
            local.set(Some(next.clone()));
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(next);
        }
    });

    use_context_provider(|| ButtonGroupContext {
        surface: group_surface,
        value: current,
        change,
    });

    let flow = use_flow_group(FlowOptions::default());
    let morph = use_morph(MorphCategory::Nav);
    let base = attributes!(div {
        class: "v-seg",
        "data-slot": "button-group",
        "data-part": "root",
        "data-togglegroup": "",
        role: "group",
        onmounted: move |event: MountedEvent| {
            flow.call(event.clone());
            morph.call(event);
        },
    });

    rsx! {
        div { ..merge(vec![base, surface_attributes(surface, SurfaceRole::Action), attributes]), {children} }
    }
}

/// A selectable action inside a [`ButtonGroup`].
#[component]
pub fn ButtonGroupItem(
    /// Value compared against the group's selection and reported on activation.
    #[props(into)]
    value: String,
    #[props(default = ButtonVariant::Ghost)] variant: ButtonVariant,
    #[props(default = ButtonSize::Sm)] size: ButtonSize,
    shape: Option<ButtonShape>,
    /// Corners, when they should differ from the shape's.
    radius: Option<ControlRadius>,
    /// Explicit corner geometry and face treatment forwarded to [`Button`].
    surface: Option<SurfaceStyle>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows an indicator and ignores clicks. The button stays focusable and readable.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    #[props(default)] disabled: bool,
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Runs before the group's selection updates. Call `event.prevent_default()` to keep the
    /// previous selection.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let group = try_use_context::<ButtonGroupContext>();
    let pressed = group.is_some_and(|group| group.value.read().as_deref() == Some(value.as_str()));
    let group_surface = group.and_then(|group| (group.surface)());
    let local_cut =
        surface.is_some_and(SurfaceStyle::uses_polygon_face) && surface != group_surface;
    let surface = if radius.is_some() {
        surface
    } else {
        surface.or(group_surface)
    };
    let item_value = value.clone();
    let base = attributes!(button {
        "data-slot": "button-group-item",
        "data-part": "item",
        "data-local-cut": local_cut.then_some(""),
        aria_pressed: if pressed { "true" } else { "false" },
        "data-state": if pressed { "on" } else { "off" },
    });

    rsx! {
        Button {
            variant,
            size,
            shape,
            radius,
            surface,
            full_width,
            loading,
            loading_indicator,
            disabled,
            r#type,
            r#as,
            onclick: move |event: MouseEvent| {
                if let Some(onclick) = onclick {
                    onclick.call(event.clone());
                }
                if !is_default_prevented(&event)
                    && let Some(group) = group
                {
                    group.change.call(item_value.clone());
                }
            },
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}

fn is_default_prevented(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::MouseEvent>()
            .is_some_and(|e| e.default_prevented())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Groups adjacent icon actions that do not share selection state.
#[component]
pub fn ButtonGroupUtility(
    /// Uses expressive organic silhouettes instead of circular buttons.
    #[props(default)]
    shapes: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-utility",
        "data-slot": "button-group-utility",
        "data-shapes": shapes.then_some(""),
        role: "group",
    });

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// An icon-only action inside a [`ButtonGroupUtility`]. Give it an `aria-label`.
#[component]
pub fn ButtonGroupUtilityItem(
    #[props(default)] variant: IconButtonVariant,
    #[props(default)] size: IconButtonSize,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(button {
        "data-slot": "button-group-utility-item",
        r#type: "button",
    });

    rsx! {
        IconButton {
            variant,
            size,
            onclick,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}
